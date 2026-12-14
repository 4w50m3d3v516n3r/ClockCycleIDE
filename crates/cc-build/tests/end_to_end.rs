//! The whole way: a new project, the real compiler, a real VICE. Needs what a user needs, so
//! it runs only on request: `scripts/check.ps1 -All`.
//!
//! `CC_SDK`: the SDK's folder `c64-rs`. `CC_VICE`: VICE 3.10, if it isn't in the PATH.
//! `CC_DISTRO`: the Linux in WSL, default Ubuntu-24.04.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cc_build::{Error, Host, Job, Place};
use cc_proto::{Event, Level};
use cc_vice::{Model, Vice};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

fn host() -> Host {
    let place = if cfg!(windows) { Place::Wsl(std::env::var("CC_DISTRO").unwrap_or("Ubuntu-24.04".into())) } else { Place::Native };
    let sdk = std::env::var_os("CC_SDK").map(PathBuf::from).unwrap_or(root().parent().unwrap().join("c64power/c64-rs"));
    Host { place, program: root().join("app/src-tauri/resources/cc-toolhost"), sdk }
}

/// Ends VICE also when the test fails.
struct Guard(Vice);

impl Drop for Guard {
    fn drop(&mut self) {
        self.0.stop();
    }
}

/// The text screen, for letters and digits in the set with small letters.
fn screen(v: &Vice) -> String {
    let mut m = v.monitor().unwrap();
    let ram = m.read_ram(0x0400, 0x07E7).unwrap();
    m.resume().unwrap();
    ram.iter()
        .map(|c| match c & 0x7F {
            c @ 1..=26 => (c + 96) as char,
            c => c as char,
        })
        .collect()
}

fn wait_for(v: &Vice, good: impl Fn(&str) -> bool) {
    let until = Instant::now() + Duration::from_secs(40);
    loop {
        std::thread::sleep(Duration::from_millis(300));
        let s = screen(v);
        if good(&s) {
            return;
        }
        assert!(Instant::now() < until, "this is on the screen:\n{s}");
    }
}

#[test]
#[ignore = "needs the SDK, its compiler and VICE"]
fn hello_c64_builds_and_runs() {
    let (host, job, dir) = (host(), Job::default(), tempfile::tempdir().unwrap());
    let c = host.check(&job).unwrap();
    assert!(c.compiler && c.sdk_problem.is_none(), "{:?}", c.sdk_problem);
    assert!(c.templates.iter().any(|t| t.name == "hello" && t.picture.starts_with("iVBOR")));

    let project = host.create(dir.path(), "hello-test", "hello", &job).unwrap();
    assert_eq!(project, dir.path().join("hello-test"));
    let seen = Mutex::new(Vec::new());
    let b = host.build(&project, true, &job, &|e| seen.lock().unwrap().push(e)).unwrap();
    let seen = seen.into_inner().unwrap();
    assert!(!seen.iter().any(|e| matches!(e, Event::Diagnostic(_))), "{seen:?}");
    assert!(seen.iter().any(|e| matches!(e, Event::Log { text } if text.contains("Compiling hello-test"))), "{seen:?}");
    assert!(b.memory.start == 0x801 && b.memory.end < b.memory.limit && b.memory.symbols.len() > 20);

    let (prg, d64) = (host.to_local(&b.prg), host.to_local(b.d64.as_ref().unwrap()));
    assert_eq!(std::fs::read(&prg).unwrap()[..2], [1, 8]);
    let vice = cc_vice::find(std::env::var_os("CC_VICE").map(PathBuf::from).as_deref()).expect("a VICE");
    assert!(vice.is_new_enough(), "{vice:?}");
    let mut v = Guard(Vice::start(&vice.path, Some(&prg), Model::Pal, &dir.path().join("vicerc"), &["-minimized", "-sounddev", "dummy"]).unwrap());
    let v = &mut v.0;
    assert_eq!(v.monitor().unwrap().version().unwrap(), vice.version);
    wait_for(v, |s| s.contains("What is your name"));
    let mut m = v.monitor().unwrap();
    m.type_keys(b"BOB\r").unwrap();
    m.resume().unwrap();
    drop(m);
    wait_for(v, |s| s.contains("Nice to meet you, bob!"));
    // Again in the same window, this time from the disk: the old text goes.
    assert!(v.fits(&vice.path, Model::Pal) && !v.fits(&vice.path, Model::Ntsc));
    v.restart(&d64).unwrap();
    wait_for(v, |s| s.contains("What is your name") && !s.contains("bob"));
    v.stop();
    assert!(!v.is_running());
}

/// The SDK changes: this shows when one of its templates doesn't fit to the IDE any more.
#[test]
#[ignore = "needs the SDK and its compiler"]
fn every_template_builds() {
    let (host, job, dir) = (host(), Job::default(), tempfile::tempdir().unwrap());
    let templates = host.check(&job).unwrap().templates;
    assert!(templates.len() >= 4);
    for t in templates {
        let project = host.create(dir.path(), &format!("new-{}", t.name), &t.name, &job).unwrap();
        let b = host.build(&project, true, &job, &|_| {}).unwrap_or_else(|e| panic!("{}: {e}", t.name));
        assert!(b.memory.problem.is_none() && b.d64.is_some(), "{}", t.name);
    }
}

#[test]
#[ignore = "needs the SDK and its compiler"]
fn errors_are_shown_where_they_are() {
    let (host, job, dir) = (host(), Job::default(), tempfile::tempdir().unwrap());
    let project = host.create(dir.path(), "wrong-test", "hello", &job).unwrap();
    let main = project.join("src/main.rs");
    let build = |text: &str| {
        std::fs::write(&main, format!("#![no_std]\n#![no_main]\nuse c64::prelude::*;\nc64::main!(start);\n{text}")).unwrap();
        let seen = Mutex::new(Vec::new());
        let r = host.build(&project, false, &job, &|e| {
            if let Event::Diagnostic(d) = e {
                seen.lock().unwrap().push(d)
            }
        });
        (r, seen.into_inner().unwrap())
    };
    let (r, seen) = build("fn start() {\n    let x: u8 = \"no\";\n}\n");
    assert!(matches!(r, Err(Error::Failed(m)) if m.contains("there is an error in it")));
    let d = seen.iter().find(|d| d.level == Level::Error).unwrap();
    let place = d.place.as_ref().unwrap();
    assert_eq!((host.to_local(&place.file), place.line, place.column), (main.clone(), 6, 17));
    assert_eq!(d.code.as_deref(), Some("E0308"));

    // Too big for the C64: the linker's message in plain words.
    let (r, seen) = build(
        "static A: [u8; 30000] = [1; 30000];\nstatic B: [u8; 30000] = [2; 30000];\n\
         fn start() {\n    println!(\"{}\", A[core::hint::black_box(5)] + B[core::hint::black_box(6)]);\n}\n",
    );
    assert!(matches!(&r, Err(Error::Failed(m)) if m.contains("too big")), "{r:?} {seen:?}");
}

#[test]
#[ignore = "needs the SDK and its compiler"]
fn a_build_can_be_cancelled() {
    let (host, dir) = (host(), tempfile::tempdir().unwrap());
    let project = host.create(dir.path(), "cancel-test", "hello", &Job::default()).unwrap();
    let job = Job::default();
    let began = Instant::now();
    let r = std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(Duration::from_millis(1500));
            job.cancel();
        });
        host.build(&project, false, &job, &|_| {})
    });
    assert!(matches!(r, Err(Error::Cancelled)), "{r:?}");
    assert!(began.elapsed() < Duration::from_secs(6));
}
