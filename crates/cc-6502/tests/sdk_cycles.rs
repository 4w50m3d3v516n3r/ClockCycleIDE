//! The SDK's assembly writes the cycles of many lines in their comments (`; 3`, `; 2/3`). Each one must be
//! what the editor's margin shows. `CC_6502_SDK` is the SDK's `c64-rs` folder (its ROM sources' comments
//! are not counts); the SDK is only read.

use std::path::Path;

use cc_6502::timing;

fn files(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n != "target" && n != ".git") {
                files(&p, found);
            }
        } else if p.extension().is_some_and(|x| x == "s") {
            found.push(p);
        }
    }
}

/// The comment's count: `; 3`, `; 2/3`, `; 4+`, alone or two spaces before more words (`; 0 to 9` is no count).
fn written(line: &str) -> Option<&str> {
    let c = line.split_once("; ")?.1.trim_end();
    let (first, rest) = c.split_once(' ').unwrap_or((c, ""));
    let plain = first.chars().all(|ch| ch.is_ascii_digit() || ch == '/' || ch == '+');
    let alone = rest.is_empty() || rest.starts_with(' ');
    (plain && alone && first.starts_with(|ch: char| ch.is_ascii_digit()) && first.len() <= 5).then_some(first)
}

/// The lines of jump tables, whose comments number their entries: `jmp open15 ; 0`, `jmp close15 ; 1`, ...
fn tables(lines: &[&str]) -> Vec<bool> {
    let jump = |l: &str| l.trim_start().to_ascii_lowercase().starts_with("jmp");
    let mut marked = vec![false; lines.len()];
    let mut i = 0;
    while i < lines.len() {
        let run = lines[i..].iter().take_while(|l| jump(l)).count();
        let numbered = (0..run).all(|k| written(lines[i + k]) == Some(&k.to_string()));
        if run >= 2 && numbered {
            marked[i..i + run].fill(true);
        }
        i += run.max(1);
    }
    marked
}

/// Comments in the SDK that count otherwise, and why.
const KNOWN: [(&str, &str); 1] = [
    // CPX of the zero page takes 3 cycles; its comment says 2, as for an immediate value.
    ("cpx     LEN             ; 2", "c64-crunch"),
];

#[test]
#[ignore = "needs the SDK: CC_6502_SDK"]
fn as_the_sdk_counts() {
    let sdk = std::env::var("CC_6502_SDK").expect("CC_6502_SDK: the SDK's folder");
    let mut found = Vec::new();
    files(Path::new(&sdk), &mut found);
    let (mut checked, mut wrong) = (0, Vec::new());
    for f in found {
        let text = std::fs::read_to_string(&f).unwrap();
        // The assembler finds an `.include` beside the file (the SDK's build scripts give it that folder).
        let beside = |name: &str| std::fs::read_to_string(f.parent().unwrap().join(name)).ok();
        let lines: Vec<&str> = text.lines().collect();
        let table = tables(&lines);
        for ((line, c), table) in lines.iter().zip(timing::of_lines_with(&text, &beside)).zip(table) {
            let (Some(w), Some(c), false) = (written(line), c, table) else { continue };
            let is_call = line.trim_start().to_ascii_lowercase().starts_with("jsr")
                || line.split_once(':').is_some_and(|(_, r)| r.trim_start().to_ascii_lowercase().starts_with("jsr"));
            // Above 7 and no call: it counts something else (`beq 1f ; 256` times).
            if !is_call && w.parse::<u32>().is_ok_and(|n| n > 7) {
                continue;
            }
            checked += 1;
            let fits = w == c.to_string()
                || w == c.least.to_string()
                // A branch's comment may count the way the author means: taken or not.
                || (c.kind == timing::Kind::Branch
                    && [(c.least + 1).to_string(), format!("{}/{}", c.least + 1, c.least)].contains(&w.to_string()))
                // A page crossed, written as `4/5`.
                || (c.kind == timing::Kind::PageCross && w == format!("{}/{}", c.least, c.least + 1))
                // A call's comment may count all of it, with the subroutine.
                || (is_call && w.parse::<u32>().is_ok_and(|n| n >= c.least as u32))
                // Or the call and then the subroutine's: `6+25`, or `6+` when that varies.
                || (is_call
                    && w.split_once('+').is_some_and(|(call, sub)| call == c.least.to_string() && sub.chars().all(|ch| ch.is_ascii_digit())))
                || KNOWN.iter().any(|(l, folder)| line.contains(l) && f.to_string_lossy().contains(folder));
            if !fits {
                wrong.push(format!("{}: {}  → {c}", f.display(), line.trim()));
            }
        }
    }
    println!("{checked} lines checked");
    assert!(checked > 100, "only {checked} lines with counts");
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
}
