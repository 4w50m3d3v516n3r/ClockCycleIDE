//! SID Factory II's own songs for driver 11, played by its driver and by ours after the import: how much the same
//! they are. Needs SID Factory II's songs (`CC_SIDFACTORY`: a folder that has them, also in folders inside). They
//! aren't in the repository.

mod common;

use cc_formats::sidfactory::{Sf2, import};
use std::path::{Path, PathBuf};

const FRAMES: usize = 50 * 40;

fn songs(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            songs(&p, out);
        } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("sf2")) {
            out.push(p);
        }
    }
}

#[test]
#[ignore = "needs SID Factory II's songs: CC_SIDFACTORY"]
fn sidfactory_songs() {
    let dir = PathBuf::from(std::env::var("CC_SIDFACTORY").expect("CC_SIDFACTORY"));
    let mut all = vec![];
    songs(&dir, &mut all);
    all.sort();
    let (mut results, mut refused) = (vec![], 0);
    for s in &all {
        let bytes = std::fs::read(s).unwrap();
        let sf = Sf2::read(&bytes).unwrap_or_else(|e| panic!("{}: {e}", s.display()));
        let name = s.file_stem().unwrap().to_string_lossy().to_string();
        if sf.version.0 != 11 {
            println!("{name:<44} driver {}.{:02}: plays only as it is", sf.version.0, sf.version.1);
            continue;
        }
        let imported = match import(&bytes) {
            Ok(i) => i,
            Err(e) => {
                println!("{name:<44} not imported: {e}");
                refused += 1;
                continue;
            }
        };
        let a = common::program(sf.load, sf.program(), sf.init, sf.update, 1, FRAMES);
        let b = common::ours(&imported.song, FRAMES);
        let v = common::same(&a, &b);
        // CC_SF2_SHOW=name:voice shows the frames of a voice that differ.
        if let Ok(show) = std::env::var("CC_SF2_SHOW")
            && let Some((n, voice)) = show.rsplit_once(':')
            && name == n
        {
            std::fs::write(std::env::temp_dir().join(format!("{n}.song.ron")), imported.song.write()).unwrap();
            common::show(&a, &b, voice.parse::<usize>().unwrap() - 1, 150);
        }
        let mean = v.iter().sum::<f64>() / 3.0;
        println!("{name:<44} {:>5.1}% {:>5.1}% {:>5.1}%  {}", v[0] * 100.0, v[1] * 100.0, v[2] * 100.0, imported.report.join("; "));
        results.push(mean);
    }
    // Songs too big for ours are refused with a reason; those that are imported must sound like they did.
    let mean = results.iter().sum::<f64>() / results.len().max(1) as f64;
    println!("together: {:.1}% of {} songs imported, {refused} refused", mean * 100.0, results.len());
    // 92.7 % of 48 while the songs with more than 254 wave steps were refused; with them, 89.6 % of 53: they also run
    // out of instruments.
    assert!(mean > 0.88, "{mean}");
    assert!(refused * 5 < all.len(), "{refused} refused");
}
