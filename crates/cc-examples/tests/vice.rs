//! Every example as a user gets it: a new project, the example's files, the SDK's compiler, and VICE
//! from switching on to a fixed moment. What VICE shows then must be `picture.png`, dot for dot.
//!
//! Needs what a user needs, so it runs only on request: `scripts/check.ps1 -All`.
//! `CC_VICE`: VICE 3.10, if it isn't in the PATH. `CC_SDK`: the SDK's folder `c64-rs`.
//! `CC_EXAMPLES=name,name`: only these. `CC_EXAMPLES_BLESS=1`: what VICE shows becomes `picture.png`.
//! `CC_EXAMPLES_SHOTS=folder`: what VICE showed, for each example. `CC_EXAMPLES_KEEP=folder`: the
//! projects go there and stay.

use std::path::{Path, PathBuf};
use std::time::Instant;

use cc_build::{Host, Job, Place};
use cc_examples::Example;
use cc_examples::vice::{build, compare, run};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

fn host() -> Host {
    let place = if cfg!(windows) { Place::Wsl(std::env::var("CC_DISTRO").unwrap_or("Ubuntu-24.04".into())) } else { Place::Native };
    let sdk = std::env::var_os("CC_SDK").map(PathBuf::from).unwrap_or(root().parent().unwrap().join("c64power/c64-rs"));
    Host { place, program: root().join("app/src-tauri/resources/cc-toolhost"), sdk }
}

#[test]
#[ignore = "needs the SDK, its compiler and VICE"]
fn every_example_runs_in_vice() {
    let only: Vec<String> = std::env::var("CC_EXAMPLES").map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    let bless = std::env::var_os("CC_EXAMPLES_BLESS").is_some();
    let shots = std::env::var_os("CC_EXAMPLES_SHOTS").map(PathBuf::from);
    let vice = cc_vice::find(std::env::var_os("CC_VICE").map(PathBuf::from).as_deref()).expect("a VICE");
    assert!(vice.is_new_enough(), "{vice:?}");
    let (host, temp) = (host(), tempfile::tempdir().unwrap());
    let keep = std::env::var_os("CC_EXAMPLES_KEEP").map(PathBuf::from);
    let dir = keep.as_deref().unwrap_or(temp.path());
    let mut wrong = Vec::new();
    let examples: Vec<Example> = cc_examples::all().unwrap().into_iter().filter(|e| only.is_empty() || only.contains(&e.name)).collect();
    assert!(!examples.is_empty(), "no example called {only:?}");
    for e in &examples {
        let started = Instant::now();
        let shown = build(&host, e, dir, &Job::default()).and_then(|files| run(&vice.path, &files, e, dir));
        let shown = match shown {
            Ok(s) => s,
            Err(x) => {
                wrong.push(format!("{}: {x}", e.name));
                continue;
            }
        };
        if let Some(s) = &shots {
            std::fs::create_dir_all(s).unwrap();
            std::fs::write(s.join(format!("{}.png", e.name)), &shown).unwrap();
        }
        let stored = root().join(format!("examples/{}/{}/picture.png", if e.group == cc_examples::Group::Basics { "basics" } else { "effects" }, e.name));
        if bless {
            std::fs::write(&stored, &shown).unwrap();
            eprintln!("{}: picture.png written ({:.0} s)", e.name, started.elapsed().as_secs_f64());
            continue;
        }
        match compare(e, &shown) {
            Ok(()) => eprintln!("{}: as picture.png ({:.0} s)", e.name, started.elapsed().as_secs_f64()),
            Err(x) => wrong.push(format!("{}: {x}", e.name)),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
