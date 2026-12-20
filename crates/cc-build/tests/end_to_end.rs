//! The whole way: a new project, the real compiler, a real VICE. Needs what a user needs, so
//! it runs only on request: `scripts/check.ps1 -All`.
//!
//! `CC_SDK`: the SDK's folder `c64-rs`. `CC_VICE`: VICE 3.10, if it isn't in the PATH.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cc_build::{Error, Host, Job};
use cc_proto::{Event, Level};
use cc_vice::{Model, Vice};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap().to_path_buf()
}

fn host() -> Host {
    let sdk = std::env::var_os("CC_SDK").map(PathBuf::from).unwrap_or(root().parent().unwrap().join("c64power/c64-rs"));
    Host { program: cc_build::tool_host_in(&root().join("app/src-tauri/resources")), sdk }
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
    let more = ["-minimized", "-sounddev", "dummy"];
    assert!(v.fits(&vice.path, Model::Pal, &more) && !v.fits(&vice.path, Model::Ntsc, &more));
    assert!(!v.fits(&vice.path, Model::Pal, &["-sidextra", "1"]), "other options: another VICE");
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
    let frame = |n: u8| Frame { shape: [n; 63], overlay: [n + 100; 63], hold: None };
    let mut run = Sprite::new("RUN".into());
    (run.multicolor, run.overlay, run.hold, run.play, run.color) = (true, Some(Color::Yellow), 1, Play::PingPong, Color::Green);
    run.frames = vec![frame(1), frame(2), frame(3)];
    // The middle one stays three pictures.
    run.frames[1].hold = Some(3);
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
        // Three frames to and fro, the middle one three times as long; two frames once, each for two pictures.
        if text.contains("011121110 bang 2 1") {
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
    assert_eq!(uses, cc_plan::Uses { shapes: true, characters: true, picture: false, maps: false, fli: false });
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

/// A map as the editor saves it scrolls in VICE, with a sprite on it.
#[test]
#[ignore = "needs the SDK, its compiler and VICE"]
fn a_level_from_the_editor_scrolls() {
    use cc_assets::sheet::{Sheet, Sprite};
    use cc_assets::world::{Character, Field, FieldKind, Kind, Map, Object, Tile, World};
    use cc_vic::Color;
    let (host, job, dir) = (host(), Job::default(), tempfile::tempdir().unwrap());
    let project = host.create(dir.path(), "level-test", "hello", &job).unwrap();
    let mut world = World { tile_width: 4, tile_height: 4, background: Color::Blue, multicolor0: Color::Orange, multicolor1: Color::Gray, ..World::default() };
    world.characters = vec![
        Character::default(),
        Character { dots: [0xFF, 0x81, 0x81, 0x81, 0x81, 0x81, 0x81, 0xFF], multicolor: false, flags: 1 },
        Character { dots: [0b0001_1011; 8], multicolor: true, flags: 0 },
        Character { dots: [0x18; 8], multicolor: false, flags: 0 },
    ];
    let tile = |name: &str, c: [u8; 4], colors: Vec<Color>| Tile {
        name: name.into(),
        characters: [[c[0], c[1], c[0], c[1]], [c[2], c[3], c[2], c[3]], [c[0], c[1], c[0], c[1]], [c[2], c[3], c[2], c[3]]].concat(),
        colors,
    };
    world.tiles = vec![
        tile("EMPTY", [0; 4], vec![Color::Black; 4]),
        tile("WALL", [1, 3, 3, 1], vec![Color::Brown, Color::Yellow, Color::Brown, Color::Yellow]),
        tile("GRASS", [2; 4], vec![Color::Green; 4]),
    ];
    world.kinds = vec![Kind { name: "COIN".into(), fields: vec![Field { name: "value".into(), kind: FieldKind::U8 }] }];
    let mut cave = Map::new("CAVE".into(), 30, 7);
    for c in 0..30 {
        (cave.cells[c], cave.cells[6 * 30 + c], cave.cells[5 * 30 + c]) = (1, 1, 2);
        if c % 3 == 0 {
            cave.cells[3 * 30 + c] = 1;
        }
    }
    cave.objects = vec![Object { kind: "COIN".into(), x: 100, y: 40, values: vec![7] }, Object { kind: "COIN".into(), x: 300, y: 40, values: vec![9] }];
    world.maps = vec![cave];
    let blocks = world.blocks().unwrap();
    std::fs::create_dir(project.join("assets")).unwrap();
    std::fs::write(project.join("assets/level.tiles.ron"), world.write()).unwrap();
    let sheet = Sheet { sprites: vec![Sprite::new("SHIP".into())], ..Sheet::default() };
    std::fs::write(project.join("assets/game.sprites.ron"), sheet.write()).unwrap();
    std::fs::write(
        project.join("src/main.rs"),
        r#"#![no_std]
#![no_main]
mod assets;
use assets::level::{CAVE, CAVE_COIN, flags};
use c64::prelude::*;
c64::main!(start);
fn start() {
    let mut ship = assets::game::SHIP.load().figure(Sprite::S0);
    ship.show();
    let mut view = CAVE.show(0, 0);
    // Places on the map: a wall, and the empty one below it.
    mem::ram_write(0x0401, CAVE.flags_at(0, 3 * 32) & flags::SOLID);
    mem::ram_write(0x0402, CAVE.flags_at(8, 3 * 32 + 16));
    mem::ram_write(0x0403, CAVE_COIN.len() as u8 + CAVE_COIN[1].value);
    let mut x = 0;
    while x < 600 {
        x += 2;
        view.scroll_to(x, 8);
        view.place(&mut ship, 700, 60);
    }
    mem::ram_write(0x0400, 1);
    loop {
        view.scroll_to(x, 8);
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
    let until = Instant::now() + Duration::from_secs(60);
    let found = loop {
        std::thread::sleep(Duration::from_millis(300));
        let mut m = v.0.monitor().unwrap();
        let found = m.read_ram(0x0400, 0x0403).unwrap();
        m.resume().unwrap();
        if found[0] == 1 {
            break found;
        }
        assert!(Instant::now() < until, "it doesn't come to its end: {found:?}");
    };
    assert_eq!(found[1..], [1, 0, 2 + 9], "flags and objects");
    // VICE speaks with one at a time.
    std::thread::sleep(Duration::from_millis(400));
    let mut m = v.0.monitor().unwrap();
    let io = m.read(3, 0xD000, 0xD02E).unwrap();
    let colors = m.read(3, 0xD800, 0xDBE7).unwrap();
    let screen = 0xC000 + (io[0x18] as u16 >> 4) * 0x400;
    let chars = m.read_ram(screen, screen + 999).unwrap();
    let pointers = [m.read_ram(0xC3F8, 0xC3F8).unwrap()[0], m.read_ram(0xC7F8, 0xC7F8).unwrap()[0]];
    let dots = m.read_ram(0xD808, 0xD80F).unwrap();
    m.resume().unwrap();
    drop(m);
    assert!(screen == 0xC000 || screen == 0xC400, "{screen:04X}");
    assert_eq!(io[0x16] & 0x10, 0x10, "multicolor text");
    assert_eq!([io[0x21] & 15, io[0x22] & 15, io[0x23] & 15], [Color::Blue as u8, Color::Orange as u8, Color::Gray as u8]);
    assert_eq!(dots, [0xFF, 0x81, 0x81, 0x81, 0x81, 0x81, 0x81, 0xFF], "the characters");
    // The top left corner is at 600, 8: character 75 of row 1. The view has 38 columns and 24 rows.
    let at = |column: usize, row: usize| {
        let (block, color) = blocks.blocks[blocks.maps[0][row / 2][column / 2] as usize];
        (block[row % 2 * 2 + column % 2], color)
    };
    for row in 0..24 {
        for column in 0..38 {
            let (c, color) = at(75 + column, 1 + row);
            assert_eq!(chars[row * 40 + column], c, "character in column {column}, row {row}");
            assert_eq!(colors[row * 40 + column] & 15, color, "colour in column {column}, row {row}");
        }
    }
    assert_eq!(pointers[0], pointers[1], "both screens show the sprite's shape");
    assert_eq!(pointers[0], ((0xD000 - 0xC000) / 64) as u8, "the first shape");
    // The ship at 700, 60 of the map: 100 dots from the left edge of what we see, 52 from the top. The first
    // dot we see is at X 31, in line 55.
    assert_eq!(io[0x15] & 1, 1, "the ship is shown");
    assert_eq!((io[0] as u16 | ((io[0x10] as u16 & 1) << 8), io[1]), (700 - 600 + 31, 60 - 8 + 54), "the ship's place");

    // The memory plan knows both screens.
    let program = cc_dwarf::Program::load(&std::fs::read(host.to_local(&b.elf)).unwrap(), "").unwrap();
    let uses = cc_plan::Uses::of(&program);
    assert_eq!(uses, cc_plan::Uses { shapes: true, characters: true, picture: false, maps: true, fli: false });
    let plan = cc_plan::plan(&b.memory, uses);
    let graphics: Vec<_> = plan.areas.iter().filter(|a| a.kind == cc_plan::Kind::Graphics).map(|a| (a.from, a.to)).collect();
    assert_eq!(graphics, [(0xC000, 0xC3E8), (0xC400, 0xC7E8), (0xD000, 0xD040), (0xD800, 0xE000)]);
    assert!(plan.problems.is_empty(), "{:?}", plan.problems);
}

/// A photo, converted and drawn on as in the image editor, shown by the program; a PETSCII picture, and the photo in
/// characters of its own (ECM).
#[test]
#[ignore = "needs the SDK, its compiler and VICE"]
fn a_photo_from_the_editor_is_shown() {
    use cc_assets::picture::{Mirror, Mode, Picture, PictureEdit};
    use cc_vic::Color;
    use cc_vic::convert::{Converted, Dither, Photo, Settings, Target, convert};
    let (host, job, dir) = (host(), Job::default(), tempfile::tempdir().unwrap());
    let project = host.create(dir.path(), "picture-test", "hello", &job).unwrap();

    // A photo of our own: a sky, a sun and hills.
    let (w, h) = (400, 300);
    let rgb: Vec<u8> = (0..w * h)
        .flat_map(|i| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let sun = (x - 280).pow(2) + (y - 90).pow(2) < 50 * 50;
            let hill = y > 200 + ((x as f32 / 40.0).sin() * 20.0) as i32;
            if sun {
                [255, 220, 60]
            } else if hill {
                [40, 140 - (y / 4) as u8, 50]
            } else {
                [60 + (y / 3) as u8, 90 + (y / 4) as u8, 200]
            }
        })
        .collect();
    let s = Settings { target: Target::Multicolor, dither: Dither::FloydSteinberg, ..Settings::default() };
    let Some(Converted::Bitmap { background, dots, .. }) = convert(&Photo { width: w, height: h, rgb: &rgb }, &s, &cc_vic::COLODORE, None, &|| false) else {
        panic!("converted")
    };
    let mut title = Picture {
        mode: Mode::Multicolor,
        background: Color::from_nibble(background),
        border: Color::Red,
        lower: false,
        dots,
        colors: vec![],
        backgrounds: vec![],
        shared: vec![],
        layers: vec![],
    };
    // Cleaned up: a white line over everything.
    let line = PictureEdit::Draw {
        tool: cc_paint::Tool::Line,
        points: vec![(0, 10), (159, 10)],
        color: Some(1),
        code: None,
        mirror: Mirror::default(),
        stencil: vec![],
        pen: Default::default(),
    };
    title.edit(&line).unwrap();
    assert!(title.clashes().is_empty());
    let koala = title.c64_file().unwrap();

    let mut logo = Picture::new(Mode::Petscii);
    logo.edit(&PictureEdit::Draw {
        tool: cc_paint::Tool::Box,
        points: vec![(2, 2), (9, 4)],
        color: Some(7),
        code: Some(0xA0),
        mirror: Mirror::default(),
        stencil: vec![],
        pen: Default::default(),
    })
    .unwrap();
    // The same photo in characters of its own, on four backgrounds.
    let s = Settings { target: Target::Ecm, dither: Dither::Bayer4, ..Settings::default() };
    let Some(Converted::Chars { colors, dots, .. }) = convert(&Photo { width: w, height: h, rgb: &rgb }, &s, &cc_vic::COLODORE, None, &|| false) else {
        panic!("converted")
    };
    let mut ecm = Picture::new(Mode::Ecm);
    (ecm.background, ecm.shared, ecm.dots) = (Color::from_nibble(colors[0]), colors[1..].to_vec(), dots);
    let ecm_bytes = ecm.char_bytes().unwrap();
    std::fs::create_dir(project.join("assets")).unwrap();
    std::fs::write(project.join("assets/title.picture.ron"), title.write()).unwrap();
    std::fs::write(project.join("assets/logo.picture.ron"), logo.write()).unwrap();
    std::fs::write(project.join("assets/ecm.picture.ron"), ecm.write()).unwrap();
    std::fs::write(
        project.join("src/main.rs"),
        r#"#![no_std]
#![no_main]
mod assets;
use c64::prelude::*;
c64::main!(start);
fn start() {
    assets::logo::PICTURE.show();
    mem::ram_write(0x033C, 1);
    while mem::ram_read(0x033D) == 0 {}
    assets::title::PICTURE.show();
    mem::ram_write(0x033C, 2);
    while mem::ram_read(0x033E) == 0 {}
    assets::ecm::PICTURE.show();
    mem::ram_write(0x033C, 3);
    loop {}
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
    let wait = |step: u8| {
        let until = Instant::now() + Duration::from_secs(60);
        loop {
            std::thread::sleep(Duration::from_millis(300));
            let mut m = v.0.monitor().unwrap();
            let now = m.read_ram(0x033C, 0x033C).unwrap()[0];
            m.resume().unwrap();
            drop(m);
            if now == step {
                // VICE speaks with one at a time.
                std::thread::sleep(Duration::from_millis(400));
                return;
            }
            assert!(Instant::now() < until, "it doesn't come to step {step}: {now}");
        }
    };

    // PETSCII on the text screen, with capitals and graphics.
    wait(1);
    let mut m = v.0.monitor().unwrap();
    let io = m.read(3, 0xD000, 0xD02E).unwrap();
    let chars = m.read_ram(0x0400, 0x07E7).unwrap();
    let colors = m.read(3, 0xD800, 0xDBE7).unwrap();
    m.write(cc_vice::monitor::bank::RAM, 0x033D, &[1]).unwrap();
    m.resume().unwrap();
    drop(m);
    assert_eq!(chars, logo.dots);
    assert_eq!(colors.iter().map(|c| c & 15).collect::<Vec<_>>(), logo.colors);
    assert_eq!((io[0x18] & 0x0E, io[0x20] & 15, io[0x21] & 15), (0x04, Color::LightBlue as u8, Color::Blue as u8));

    // The photo: the Koala file's parts where the SDK puts them.
    wait(2);
    let mut m = v.0.monitor().unwrap();
    let io = m.read(3, 0xD000, 0xD02E).unwrap();
    let bitmap = m.read_ram(0xE000, 0xE000 + 7999).unwrap();
    let screen = m.read_ram(0xC000, 0xC000 + 999).unwrap();
    let colors = m.read(3, 0xD800, 0xDBE7).unwrap();
    m.write(cc_vice::monitor::bank::RAM, 0x033E, &[1]).unwrap();
    m.resume().unwrap();
    drop(m);
    assert_eq!((io[0x11] & 0x20, io[0x16] & 0x10), (0x20, 0x10), "multicolor bitmap");
    assert_eq!((io[0x20] & 15, io[0x21] & 15), (Color::Red as u8, background));
    assert!(bitmap == koala[2..8002], "the dots");
    assert_eq!(screen, koala[8002..9002], "the screen's colors");
    assert_eq!(colors.iter().map(|c| c & 15).collect::<Vec<_>>(), koala[9002..10002], "the color RAM");

    // ECM: the set under the chips at $D800, the codes on the screen at $C000, four backgrounds.
    wait(3);
    let mut m = v.0.monitor().unwrap();
    let io = m.read(3, 0xD000, 0xD02E).unwrap();
    let set = m.read_ram(0xD800, 0xD800 + ecm_bytes.set.len() as u16 - 1).unwrap();
    let screen = m.read_ram(0xC000, 0xC000 + 999).unwrap();
    let colors = m.read(3, 0xD800, 0xDBE7).unwrap();
    m.resume().unwrap();
    drop(m);
    assert_eq!((io[0x11] & 0x60, io[0x16] & 0x10), (0x40, 0), "extended colour text");
    let backgrounds: Vec<u8> = io[0x21..0x25].iter().map(|c| c & 15).collect();
    assert_eq!(backgrounds, ecm.char_colors());
    assert_eq!(set, ecm_bytes.set, "the set");
    assert_eq!(screen, ecm_bytes.screen, "the codes");
    assert_eq!(colors.iter().map(|c| c & 15).collect::<Vec<_>>(), ecm_bytes.colors, "the color RAM");
    let program = cc_dwarf::Program::load(&std::fs::read(host.to_local(&b.elf)).unwrap(), "").unwrap();
    assert!(cc_plan::Uses::of(&program).picture, "the memory plan knows of the picture");
}

/// A song from the tracker plays with the SDK's SidTune, and a sound effect borrows a voice.
#[test]
#[ignore = "needs the SDK, its compiler and VICE"]
fn music_from_the_tracker_plays() {
    use cc_assets::song::{Song, frequency, parse_note};
    let (host, job, dir) = (host(), Job::default(), tempfile::tempdir().unwrap());
    let project = host.create(dir.path(), "music-test", "hello", &job).unwrap();
    let song = Song::new();
    let c = song.compile(None).unwrap();
    std::fs::create_dir(project.join("assets")).unwrap();
    std::fs::write(project.join("assets/music.song.ron"), song.write()).unwrap();
    std::fs::write(
        project.join("src/main.rs"),
        r#"#![no_std]
#![no_main]
mod assets;
use c64::prelude::*;
c64::main!(start);
fn start() {
    assets::music::TITLE.play();
    mem::ram_write(0x033C, 1);
    while mem::ram_read(0x033D) == 0 {}
    assets::music::COIN.play();
    mem::ram_write(0x033C, 2);
    loop {}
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
    let ram = |first: u16, last: u16| {
        let mut m = v.0.monitor().unwrap();
        let r = m.read_ram(first, last).unwrap();
        m.resume().unwrap();
        drop(m);
        // VICE speaks with one at a time.
        std::thread::sleep(Duration::from_millis(300));
        r
    };
    let until = Instant::now() + Duration::from_secs(60);
    while ram(0x033C, 0x033C)[0] != 1 {
        assert!(Instant::now() < until, "the music doesn't begin");
    }
    // The player is at $A000, as the IDE made it: its code up to the jump that changes.
    let code = c.label("cm_jump") + 1 - 0xA000;
    assert_eq!(ram(0xA000, 0xA000 + code - 1), c.bytes[..code as usize], "the player");
    // It plays: the voices move through their patterns, and voice 1 has a note of the melody.
    let label = |n: &str| c.label(n);
    // The new song's voices all repeat after 96 frames: samples at different gaps can't all fall on the same place.
    let first = ram(label("v_plo"), label("v_phi") + 2);
    let mut later = vec![];
    for wait in [500, 900] {
        std::thread::sleep(Duration::from_millis(wait));
        later.push(ram(label("v_plo"), label("v_phi") + 2));
    }
    assert!(later.iter().any(|l| *l != first), "the patterns go on: {first:?} {later:?}");
    let f = ram(label("v_flo"), label("v_fhi") + 2);
    let melody: Vec<u16> =
        ["E-4", "G-4", "A-4", "B-4", "D-5", "D-4", "F-4", "G-4", "A-4", "C-5"].iter().map(|n| frequency(parse_note(n).unwrap(), song.video)).collect();
    let voice1 = u16::from_le_bytes([f[0], f[3]]);
    assert!(melody.iter().any(|m| m.abs_diff(voice1) < 300), "voice 1 is at {voice1}, which isn't near a note of the melody");

    // The coin: the request is taken, the effect plays on voice 3 and ends.
    let mut m = v.0.monitor().unwrap();
    m.write(cc_vice::monitor::bank::RAM, 0x033D, &[1]).unwrap();
    m.resume().unwrap();
    drop(m);
    let until = Instant::now() + Duration::from_secs(10);
    while ram(0x033C, 0x033C)[0] != 2 {
        assert!(Instant::now() < until, "the effect isn't asked for");
    }
    // It lasts 15 frames, too short to watch: where its pointer stopped tells. At the end of its steps.
    std::thread::sleep(Duration::from_millis(1000));
    let (request, active) = (label("req_fx"), label("fx_active"));
    let pointer = ram(label("fx_plo"), label("fx_phi"));
    let end = label("fx_0") + 4 * song.effects[0].steps.len() as u16;
    assert_eq!(u16::from_le_bytes([pointer[0], pointer[1]]), end, "the effect played to its end");
    assert_eq!(ram(active, active), [0], "and the tune has its voice back");
    assert_eq!(ram(request, request), [0]);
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
