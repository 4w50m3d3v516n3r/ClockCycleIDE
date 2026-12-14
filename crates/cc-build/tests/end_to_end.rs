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

/// Sprites as the editor saves them, the code made from them, and what the VIC shows then.
#[test]
#[ignore = "needs the SDK, its compiler and VICE"]
fn hello_sprites_from_the_editor() {
    use cc_assets::sheet::{Frame, Play, Sheet, Sprite};
    use cc_vic::Color;
    let (host, job, dir) = (host(), Job::default(), tempfile::tempdir().unwrap());
    let project = host.create(dir.path(), "sprite-test", "hello", &job).unwrap();
    let frame = |n: u8| Frame { shape: [n; 63], overlay: [n + 100; 63] };
    let mut run = Sprite::new("RUN".into());
    (run.multicolor, run.overlay, run.hold, run.play, run.color) = (true, Some(Color::Yellow), 1, Play::PingPong, Color::Green);
    run.frames = vec![frame(1), frame(2), frame(3)];
    let mut ball = Sprite::new("BALL".into());
    (ball.wide, ball.color, ball.frames) = (true, Color::LightRed, vec![frame(9)]);
    let mut bang = Sprite::new("BANG".into());
    (bang.hold, bang.play, bang.frames) = (2, Play::Once, vec![frame(7), frame(8)]);
    let sheet = Sheet { multicolor0: Color::Cyan, multicolor1: Color::Purple, sprites: vec![run, ball, bang], ..Sheet::default() };
    std::fs::create_dir(project.join("assets")).unwrap();
    std::fs::write(project.join("assets/demo.sprites.ron"), sheet.write()).unwrap();
    std::fs::write(
        project.join("src/main.rs"),
        r#"#![no_std]
#![no_main]
mod assets;
use assets::demo::{BALL, BANG, RUN};
use c64::prelude::*;
c64::main!(start);
fn start() {
    let mut run = RUN.load().figure(Sprite::S0);
    let mut ball = BALL.load().figure(Sprite::S2);
    run.show_at(100, 50);
    ball.show_at(10, 100);
    for _ in 0..9 {
        print!("{}", run.frame());
        run.animate();
    }
    let mut bang = BANG.load().figure(Sprite::S3);
    let mut n = 0;
    while bang.animate() {
        n += 1;
    }
    println!(" bang {n} {}", bang.frame());
    loop {
        vic::wait_frames(1);
        ball.move_by(1, 0);
        if ball.x() > 200 {
            ball.move_to(0, 100);
        }
    }
}
"#,
    )
    .unwrap();
    let seen = Mutex::new(Vec::new());
    let b = host.build(&project, false, &job, &|e| seen.lock().unwrap().push(e)).unwrap_or_else(|e| panic!("{e}: {seen:?}"));
    let seen = seen.into_inner().unwrap();
    assert!(!seen.iter().any(|e| matches!(e, Event::Diagnostic(_))), "not even a warning: {seen:?}");

    let vice = cc_vice::find(std::env::var_os("CC_VICE").map(PathBuf::from).as_deref()).expect("a VICE");
    let v =
        Guard(Vice::start(&vice.path, Some(&host.to_local(&b.prg)), Model::Pal, &dir.path().join("vicerc"), &["-minimized", "-sounddev", "dummy"]).unwrap());
    // The shapes are under the chips, and the SDK moves the text beside them.
    let until = Instant::now() + Duration::from_secs(40);
    loop {
        std::thread::sleep(Duration::from_millis(300));
        let mut m = v.0.monitor().unwrap();
        let text: String = m.read_ram(0xC000, 0xC3E7).unwrap().iter().map(|c| if (1..=26).contains(c) { (c + 96) as char } else { *c as char }).collect();
        m.resume().unwrap();
        // Three frames to and fro; two frames once, each for two pictures.
        if text.contains("012101210 bang 2 1") {
            break;
        }
        assert!(Instant::now() < until, "this is on the screen:\n{text}");
    }
    let mut m = v.0.monitor().unwrap();
    let io = m.read(3, 0xD000, 0xD02E).unwrap();
    let shapes = m.read_ram(0xD000, 0xD000 + 9 * 64 - 1).unwrap();
    m.resume().unwrap();
    assert_eq!(io[0x15] & 0xF, 0b0111, "overlay, sprite and ball are shown");
    assert_eq!(io[0x1C] & 0xF, 0b0010, "only the sprite has many colours, not its overlay");
    assert_eq!(io[0x1D] & 0xF, 0b0100, "only the ball is wide");
    assert_eq!([io[0x25] & 15, io[0x26] & 15], [Color::Cyan as u8, Color::Purple as u8]);
    assert_eq!([io[0x27] & 15, io[0x28] & 15, io[0x29] & 15], [Color::Yellow as u8, Color::Green as u8, Color::LightRed as u8]);
    assert_eq!((io[0], io[1], io[2], io[3]), (124, 100, 124, 100), "the overlay is where the sprite is");
    assert_eq!(shapes.chunks(64).map(|s| s[0]).collect::<Vec<_>>(), [101, 102, 103, 1, 2, 3, 9, 7, 8]);
    // VICE speaks with one at a time.
    drop(m);
    std::thread::sleep(Duration::from_millis(400));
    let mut m = v.0.monitor().unwrap();
    let later = m.read(3, 0xD000, 0xD02E).unwrap();
    m.resume().unwrap();
    drop(m);
    assert_ne!(later[4], io[4], "the ball moves");

    // The memory plan knows what is there.
    let program = cc_dwarf::Program::load(&std::fs::read(host.to_local(&b.elf)).unwrap(), "").unwrap();
    let uses = cc_plan::Uses::of(&program);
    assert_eq!(uses, cc_plan::Uses { shapes: true, characters: true, picture: false });
    let plan = cc_plan::plan(&b.memory, uses);
    assert_eq!((plan.shapes, plan.problems.as_slice()), (9, &[][..]));
    assert!(plan.areas.iter().any(|a| (a.from, a.to) == (0xD000, 0xD000 + 9 * 64)), "{:#?}", plan.areas);

    // Another shape for the ball, while the program runs.
    let mut other = sheet.clone();
    other.sprites[1].frames[0] = frame(77);
    std::fs::write(project.join("assets/demo.sprites.ron"), other.write()).unwrap();
    let new = cc_assets::generate::shapes(&project);
    let mut m = v.0.monitor().unwrap();
    for x in b.memory.symbols.iter().filter(|x| cc_plan::is_shapes(&x.name)) {
        let (_, shapes) = new.iter().find(|(n, _)| x.name.ends_with(n)).unwrap_or_else(|| panic!("{x:?}"));
        let now = m.read_ram(x.address as u16, (x.address + x.size - 1) as u16).unwrap();
        let changes = cc_assets::live::patch(x.address as u16, &now, shapes, 0xD000, &m.read_ram(0xD000, 0xDFFF).unwrap()).unwrap();
        assert_eq!(
            changes.iter().map(|c| c.0).collect::<Vec<_>>(),
            if x.name.ends_with("BALL_SHAPES") { vec![x.address as u16, 0xD000 + 6 * 64] } else { vec![] }
        );
    }
    m.resume().unwrap();
    drop(m);

    // A mistake in the file is shown there.
    let file = project.join("assets/demo.sprites.ron");
    std::fs::write(&file, sheet.write().replace("color: Green", "color: Grün")).unwrap();
    let seen = Mutex::new(Vec::new());
    assert!(host.build(&project, false, &job, &|e| seen.lock().unwrap().push(e)).is_err());
    let seen = seen.into_inner().unwrap();
    let Some(Event::Diagnostic(d)) = seen.first() else { panic!("{seen:?}") };
    let place = d.place.as_ref().unwrap();
    assert_eq!(host.to_local(&place.file), file);
    assert!(place.line > 5 && d.level == Level::Error, "{d:?}");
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
