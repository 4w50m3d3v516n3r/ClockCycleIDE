//! Real SID files, which aren't in the repository: `CC_SID_FILES` names folders or files, separated by `;`.
//! Each plays 10 seconds of each of its songs without stopping the processor, and writes to the SID.

use cc_sid::c64::Player;
use cc_sid::file::SidFile;
use cc_sid::{Model, Video};
use std::path::{Path, PathBuf};

fn files(p: &Path, out: &mut Vec<PathBuf>) {
    if p.is_dir() {
        let mut entries: Vec<_> = std::fs::read_dir(p).unwrap().flatten().map(|e| e.path()).collect();
        entries.sort();
        for e in entries {
            files(&e, out);
        }
    } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("sid")) {
        out.push(p.to_path_buf());
    }
}

#[test]
#[ignore = "needs SID files: CC_SID_FILES"]
fn real_tunes_play() {
    let mut all = vec![];
    for p in std::env::var("CC_SID_FILES").expect("CC_SID_FILES").split(';') {
        files(Path::new(p), &mut all);
    }
    assert!(!all.is_empty());
    let mut failed = vec![];
    for path in &all {
        let f = match SidFile::read(&std::fs::read(path).unwrap()) {
            Ok(f) => f,
            Err(e) => {
                failed.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        let video = f.video().unwrap_or(Video::Pal);
        let mut p = match Player::new(&f, f.start, f.model().unwrap_or(Model::Mos6581), video, 44100) {
            Ok(p) => p,
            Err(e) => {
                failed.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        let (mut calls, mut cycles, mut peak, mut gates) = (0u32, 0u64, 0u32, [false; 3]);
        let mut out = vec![];
        for _ in 0..500 {
            let fr = p.frame(&mut out);
            calls += fr.calls;
            cycles += fr.cycles as u64;
            peak = peak.max(fr.cycles);
            for v in 0..3 {
                gates[v] |= p.machine.registers[v * 7 + 4] & 1 != 0;
            }
            out.clear();
        }
        let line = format!(
            "{} ({}{}, {}): {:.1} calls a frame, {} cycles on average, {} at most, voices with a gate {:?}",
            path.file_name().unwrap().to_string_lossy(),
            if f.rsid { "RSID" } else { "PSID" },
            if f.play == 0 { " by interrupt" } else { "" },
            f.name,
            calls as f32 / 500.0,
            cycles / 500,
            peak,
            gates
        );
        println!("{line}");
        // What its player does, in its first minute.
        match cc_sid::analyse::analyse_sid(&f, f.start as u8 - 1, 60) {
            Ok(a) => {
                let found: Vec<String> = a.found.iter().map(|x| format!("{:?} {:?} of {:?}", x.kind, x.voices, x.of)).collect();
                println!("    speed {}, notes {:?}, filter {:03b}: {}", a.speed, a.notes, a.filter_types, found.join("; "));
            }
            Err(e) => failed.push(format!("{}: the analysis: {e}", path.display())),
        }
        if let Some(b) = &p.broken {
            failed.push(format!("{}: {b}", path.display()));
        } else if !gates.iter().any(|g| *g) {
            failed.push(format!("{}: no voice was ever switched on", path.display()));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
