//! A small build's link with the arguments in a file. rustc gives the linker its arguments as `@file` when they are
//! too many for one command line, on Windows nearly always. The SDK's `shrink::between` looks for `-o` among the
//! arguments themselves and finds none. Unpacking them isn't enough: the linker is a `.bat` file, and `cmd` takes
//! 8191 characters at most. So this does what the SDK's linker step does (`cargo-c64/src/shrink.rs`, `link`), with
//! the SDK's own `shrink`, and gives the linker its arguments in a file again.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::R;
use crate::os::LINKER;

/// As the tool host's linker step: `true` if it was done here, because there was a file of arguments.
pub fn link(args: &[String]) -> R<bool> {
    if !args.iter().any(|a| a.starts_with('@')) {
        return Ok(false);
    }
    let mut all = Vec::new();
    for a in args {
        match a.strip_prefix('@') {
            Some(file) => {
                let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
                all.extend(text.lines().filter(|l| !l.is_empty()).map(unescape));
            }
            None => all.push(a.clone()),
        }
    }
    let out = all.iter().position(|a| a == "-o").and_then(|i| all.get(i + 1)).cloned().ok_or("cc-toolhost, as the linker: no -o")?;
    let objects: Vec<usize> = (0..all.len()).filter(|&i| all[i].ends_with(".rcgu.o")).collect();
    let asm = PathBuf::from(format!("{out}.s"));
    // The compiler makes one piece of the whole program (lto). Anything else is linked as it is.
    if let (&[i], Ok(text)) = (&objects[..], std::fs::read_to_string(&asm)) {
        let (s, o) = (format!("{out}.small.s"), format!("{out}.small.o"));
        let Some((small, _)) = cargo_c64::shrink::shrink(&text) else {
            write(Path::new(&s), &text)?;
            return Err(cc_lang::t!("making the program smaller went wrong. It builds without small = true in project.toml. This file shows where: {s}"));
        };
        write(Path::new(&s), &small)?;
        run(Command::new(LINKER).args(["-c", &s, "-o", &o]))?;
        all[i] = o;
    } else {
        eprintln!("{}", cc_lang::t!("{} isn't in one piece ({} files): it isn't made smaller", asm.display(), objects.len()));
    }
    let file = format!("{out}.arguments");
    write(Path::new(&file), &all.iter().map(|a| escape(a) + "\n").collect::<String>())?;
    run(Command::new(LINKER).arg(format!("@{file}")))?;
    Ok(true)
}

fn write(p: &Path, text: &str) -> R<()> {
    std::fs::write(p, text).map_err(|e| cc_lang::t!("cannot write {}: {e}", p.display()))
}

fn run(c: &mut Command) -> R<()> {
    let s = c.status().map_err(|e| cc_lang::t!("cannot start {}: {}", c.get_program().to_string_lossy(), e))?;
    if s.success() { Ok(()) } else { Err(format!("{} {s}", c.get_program().to_string_lossy())) }
}

/// As rustc writes an argument for a linker like GCC's: `\` and spaces after a `\`.
fn escape(a: &str) -> String {
    a.chars().flat_map(|c| if matches!(c, '\\' | ' ') { vec!['\\', c] } else { vec![c] }).collect()
}

fn unescape(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        out.push(if c == '\\' { chars.next().unwrap_or('\\') } else { c });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_there_and_back() {
        for a in [r"C:\Users\x y\game.rcgu.o", "-Wl,--as-needed", "plain"] {
            assert_eq!(unescape(&escape(a)), a);
        }
        assert_eq!(unescape(r"C:\\Users\\x\ y\\a.o"), r"C:\Users\x y\a.o");
    }

    #[test]
    fn without_a_file_it_is_the_sdks() {
        assert!(!link(&["-o".into(), "x".into()]).unwrap());
    }
}
