//! Every example as a user gets it: a new project, the example's files, the SDK's compiler, and VICE
//! from switching on to a fixed moment. What VICE shows then must be `picture.png`, dot for dot.
//!
//! Needs what a user needs, so it runs only on request: `scripts/check.ps1 -All`.
//! `CC_VICE`: VICE 3.10, if it isn't in the PATH. `CC_SDK`: the SDK's folder `c64-rs`.
//! `CC_EXAMPLES=name,name`: only these. `CC_EXAMPLES_BLESS=1`: what VICE shows becomes `picture.png`.
//! `CC_EXAMPLES_SHOTS=folder`: what VICE showed, for each example. `CC_EXAMPLES_KEEP=folder`: the
//! projects go there and stay.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use cc_build::{Host, Job, Place};
use cc_examples::Example;
use cc_project::settings::{Output, Settings};

/// The CPU's clock in a PAL C64.
const PAL_HZ: f64 = 985_248.0;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

fn host() -> Host {
    let place = if cfg!(windows) { Place::Wsl(std::env::var("CC_DISTRO").unwrap_or("Ubuntu-24.04".into())) } else { Place::Native };
    let sdk = std::env::var_os("CC_SDK").map(PathBuf::from).unwrap_or(root().parent().unwrap().join("c64power/c64-rs"));
    Host { place, program: root().join("app/src-tauri/resources/cc-toolhost"), sdk }
}

/// Width, height and the RGB bytes of a PNG.
fn pixels(png_bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut d = png::Decoder::new(std::io::Cursor::new(png_bytes));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    buf.truncate(info.buffer_size());
    let rgb = match info.color_type {
        png::ColorType::Rgb => buf,
        png::ColorType::Rgba => buf.as_chunks::<4>().0.iter().flat_map(|p| [p[0], p[1], p[2]]).collect(),
        c => panic!("a picture in {c:?}"),
    };
    (info.width, info.height, rgb)
}

/// Builds the example in a new project; the program, and its disk if it has one.
fn build(host: &Host, e: &Example, parent: &Path) -> Result<(PathBuf, Option<PathBuf>), String> {
    let job = Job::default();
    let project = host.create(parent, &e.name, "hello", &job).map_err(|x| format!("new project: {x}"))?;
    e.write_into(&project).map_err(|x| x.to_string())?;
    let output: &[Output] = if e.disk { &[Output::Prg, Output::D64] } else { &[Output::Prg] };
    Settings::create(&project, output, e.small).map_err(|x| x.to_string())?;
    cc_assets::generate::update(&project).map_err(|x| format!("assets: {x:?}"))?;
    let log = std::sync::Mutex::new(String::new());
    let b = host
        .build(&project, e.disk, &job, &|ev| {
            if let cc_proto::Event::Diagnostic(d) = ev {
                *log.lock().unwrap() += &format!("{d:?}\n");
            }
        })
        .map_err(|x| format!("build: {x}\n{}", log.lock().unwrap()))?;
    let disk = if e.disk { Some(host.to_local(b.d64.as_ref().ok_or("no disk")?)) } else { None };
    Ok((host.to_local(&b.prg), disk))
}

/// Starts VICE with the program, from switching on, for `seconds`; the picture it shows then.
fn run(vice: &Path, (prg, disk): &(PathBuf, Option<PathBuf>), e: &Example, dir: &Path) -> Result<Vec<u8>, String> {
    let shot = dir.join(format!("{}.png", e.name));
    let cycles = (e.test.seconds * PAL_HZ) as u64;
    let mut c = Command::new(vice);
    // VICE reports all its settings when it ends: nothing for the test's output.
    c.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    // Silent, into a file: with the device "dummy" VICE doesn't compute the SID, and a program
    // that reads voice 3 (the music example) gets 0.
    c.args(["-default", "-seed", "1", "-warp", "-minimized", "-sounddev", "wav", "-soundarg"])
        .arg(dir.join(format!("{}.wav", e.name)))
        .arg("-config")
        .arg(dir.join("vicerc"))
        .args(["-limitcycles", &cycles.to_string()])
        .arg("-exitscreenshot")
        .arg(&shot);
    if !e.test.keys.is_empty() {
        c.arg("-keybuf").arg(&e.test.keys);
    }
    // The program goes straight into memory: through the drive, 30 KB take a minute and a half. Its
    // disk is in the drive, for what the program loads and saves.
    if let Some(d) = disk {
        c.arg("-8").arg(d);
    }
    c.args(["-autostartprgmode", "1", "-autostart"]).arg(prg);
    let mut child = c.spawn().map_err(|x| format!("VICE: {x}"))?;
    let until = Instant::now() + Duration::from_secs(180);
    loop {
        if child.try_wait().map_err(|x| x.to_string())?.is_some() {
            break;
        }
        if Instant::now() > until {
            let _ = child.kill();
            let _ = child.wait();
            return Err("VICE didn't end in 3 minutes".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    std::fs::read(&shot).map_err(|x| format!("VICE left no picture: {x}"))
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
        let shown = build(&host, e, dir).and_then(|files| run(&vice.path, &files, e, dir));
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
        let (w, h, got) = pixels(&shown);
        let colors: std::collections::HashSet<&[u8]> = got.as_chunks::<3>().0.iter().map(|c| c.as_slice()).collect();
        if colors.len() < 2 {
            wrong.push(format!("{}: the picture has only one colour", e.name));
            continue;
        }
        let stored = root().join(format!("examples/{}/{}/picture.png", if e.group == cc_examples::Group::Basics { "basics" } else { "effects" }, e.name));
        if bless {
            std::fs::write(&stored, &shown).unwrap();
            eprintln!("{}: picture.png written ({:.0} s)", e.name, started.elapsed().as_secs_f64());
            continue;
        }
        let Some(want) = e.picture() else {
            wrong.push(format!("{}: no picture.png", e.name));
            continue;
        };
        let (ww, wh, want) = pixels(want);
        if (w, h) != (ww, wh) {
            wrong.push(format!("{}: {w} x {h} dots, picture.png has {ww} x {wh}", e.name));
            continue;
        }
        let differ: Vec<usize> = (0..got.len() / 3).filter(|i| got[i * 3..i * 3 + 3] != want[i * 3..i * 3 + 3]).collect();
        if let Some(first) = differ.first() {
            wrong.push(format!("{}: {} dots differ from picture.png, the first at {}, {}", e.name, differ.len(), *first as u32 % w, *first as u32 / w));
        } else {
            eprintln!("{}: as picture.png ({:.0} s)", e.name, started.elapsed().as_secs_f64());
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
