//! GoatTracker's own songs, played by GoatTracker's player and by ours after the import: how much the same they are.
//! Needs GoatTracker 2 (`CC_GOATTRACKER`: its folder, with `examples` and `win32/gt2reloc.exe`). Its songs aren't in
//! the repository.

mod common;

use cc_formats::goattracker::{export, import};
use cc_sid::c64::Player;
use cc_sid::file::SidFile;
use cc_sid::{Model, Video};
use common::{Frames, first, heard, same};
use std::path::{Path, PathBuf};
use std::process::Command;

const FRAMES: usize = 50 * 40;

fn theirs(gt: &Path, song: &Path, out: &Path) -> Frames {
    // gt2reloc crashes on long paths: it works in `out` with bare names.
    let name = song.file_name().unwrap();
    if song.parent() != Some(out) {
        std::fs::copy(song, out.join(name)).unwrap();
    }
    let sid = out.join(song.with_extension("sid").file_name().unwrap());
    let status = Command::new(gt.join("win32").join("gt2reloc.exe")).current_dir(out).arg(name).arg(sid.file_name().unwrap()).output().expect("gt2reloc runs");
    assert!(status.status.success() && sid.exists(), "{}: {}", song.display(), String::from_utf8_lossy(&status.stdout));
    let f = SidFile::read(&std::fs::read(&sid).unwrap()).unwrap();
    let mut p = Player::new(&f, 1, Model::Mos6581, Video::Pal, 44100).unwrap();
    let mut out = vec![];
    (0..FRAMES)
        .map(|_| {
            p.frame(&mut out);
            out.clear();
            p.machine.registers
        })
        .collect()
}

#[test]
#[ignore = "needs GoatTracker 2: CC_GOATTRACKER"]
fn goattracker_examples() {
    let gt = PathBuf::from(std::env::var("CC_GOATTRACKER").expect("CC_GOATTRACKER"));
    let out = std::env::temp_dir().join(format!("cc-goattracker-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    let mut songs: Vec<PathBuf> =
        std::fs::read_dir(gt.join("examples")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "sng")).collect();
    songs.sort();
    let mut all = vec![];
    let mut backs = vec![];
    for s in &songs {
        let imported = import(&std::fs::read(s).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", s.display()));
        let a = theirs(&gt, s, &out);
        let b = common::ours(&imported.song, FRAMES);
        let v = same(&a, &b);
        // CC_GT_SHOW=dojo:3 shows the first frames of a voice side by side.
        if let Ok(show) = std::env::var("CC_GT_SHOW")
            && let Some((name, voice)) = show.split_once(':')
            && s.file_stem().unwrap().to_string_lossy() == name
        {
            let v = voice.parse::<usize>().unwrap() - 1;
            std::fs::write(std::env::temp_dir().join(format!("{name}.song.ron")), imported.song.write()).unwrap();
            let (fa, fb) = (first(&a), first(&b));
            println!("first sound: GoatTracker's player frame {fa}, ours {fb}");
            let (a, b) = (&a[fa..], &b[fb..]);
            let n = FRAMES - fa.max(fb);
            let differs = |f: usize| heard(&a[f], v).is_some_and(|x| ![f.saturating_sub(1), f, (f + 1).min(n - 1)].iter().any(|&g| heard(&b[g], v) == Some(x)));
            for f in (0..n).filter(|&f| (f.saturating_sub(2)..(f + 3).min(n)).any(differs)).take(120) {
                let reg = |r: &[u8; 32]| {
                    format!(
                        "{:02X} {:04X} {:03X} {:02X}{:02X}",
                        r[v * 7 + 4],
                        u16::from_le_bytes([r[v * 7], r[v * 7 + 1]]),
                        u16::from_le_bytes([r[v * 7 + 2], r[v * 7 + 3]]) & 0xFFF,
                        r[v * 7 + 5],
                        r[v * 7 + 6]
                    )
                };
                println!("{f:4}  {}  {:?}   |  {}  {:?}", reg(&a[f]), heard(&a[f], v), reg(&b[f]), heard(&b[f], v));
            }
        }
        let mean = v.iter().sum::<f64>() / 3.0;
        // And back: our song as GoatTracker's, played by its player, against ours.
        let (bytes, back_report) = export(&imported.song).unwrap_or_else(|e| panic!("{}: {e}", s.display()));
        let back = out.join(format!("back-{}", s.file_name().unwrap().to_string_lossy()));
        std::fs::write(&back, bytes).unwrap();
        let c = theirs(&gt, &back, &out);
        let w = same(&c, &b);
        let back_mean = w.iter().sum::<f64>() / 3.0;
        println!(
            "{:<20} {:>5.1}% {:>5.1}% {:>5.1}%  back {:>5.1}%  {}{}",
            s.file_name().unwrap().to_string_lossy(),
            v[0] * 100.0,
            v[1] * 100.0,
            v[2] * 100.0,
            back_mean * 100.0,
            imported.report.join("; "),
            if back_report.is_empty() { String::new() } else { format!(" | back: {}", back_report.join("; ")) }
        );
        all.push(mean);
        backs.push(back_mean);
    }
    std::fs::remove_dir_all(&out).ok();
    let mean = all.iter().sum::<f64>() / all.len() as f64;
    let back = backs.iter().sum::<f64>() / backs.len() as f64;
    println!("together: {:.1}%, back {:.1}%", mean * 100.0, back * 100.0);
    assert!(mean > 0.98 && back > 0.95, "{mean} {back}");
}
