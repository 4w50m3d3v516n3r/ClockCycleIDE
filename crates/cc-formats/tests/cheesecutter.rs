//! CheeseCutter's songs played by their own player and, imported, by ours. With `CC_CHEESECUTTER`, a folder of `.ct`
//! files (CheeseCutter's `tunes`); they aren't in the repository.

mod common;

use std::path::PathBuf;

use cc_formats::cheesecutter::{Ct, INIT, LOAD, PLAY, import};

const FRAMES: usize = 50 * 60;

#[test]
#[ignore = "needs CheeseCutter's songs: CC_CHEESECUTTER"]
fn cheesecutter_songs() {
    let dir = PathBuf::from(std::env::var("CC_CHEESECUTTER").expect("CC_CHEESECUTTER"));
    let mut all: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "ct")).collect();
    all.sort();
    let (mut results, mut refused) = (vec![], 0);
    for s in &all {
        let bytes = std::fs::read(s).unwrap();
        let name = s.file_stem().unwrap().to_string_lossy().to_string();
        let ct = Ct::read(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        if ct.multiplier > 1 {
            println!("{name:<36} plays {} times a frame: not compared", ct.multiplier);
            continue;
        }
        let imported = match import(&bytes) {
            Ok(i) => i,
            Err(e) => {
                println!("{name:<36} not imported: {e}");
                refused += 1;
                continue;
            }
        };
        let a = common::program(LOAD, &ct.program(), INIT, PLAY, FRAMES);
        let b = common::ours(&imported.song, FRAMES);
        let v = common::same(&a, &b);
        // CC_CT_SHOW=name:voice shows the frames of a voice that differ.
        if let Ok(show) = std::env::var("CC_CT_SHOW")
            && let Some((n, voice)) = show.rsplit_once(':')
            && name == n
        {
            std::fs::write(std::env::temp_dir().join(format!("{n}.song.ron")), imported.song.write()).unwrap();
            common::show(&a, &b, voice.parse::<usize>().unwrap() - 1, 150);
        }
        println!("{name:<36} {:>5.1}% {:>5.1}% {:>5.1}%  {}", v[0] * 100.0, v[1] * 100.0, v[2] * 100.0, imported.report.join("; "));
        results.push(v.iter().sum::<f64>() / 3.0);
    }
    let mean = results.iter().sum::<f64>() / results.len().max(1) as f64;
    println!("together: {:.1}% of {} songs imported, {refused} refused", mean * 100.0, results.len());
    assert!(mean > 0.9, "{mean}");
    assert!(refused * 5 < all.len(), "{refused} refused");
}
