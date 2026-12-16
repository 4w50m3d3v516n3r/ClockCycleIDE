//! The pictures' programs in VICE: what the C64 shows must be the picture, in each frame. With `CC_VICE`, the folder of
//! VICE 3.10, else the VICE in the PATH; without a VICE the test says so and passes.
//!
//! `CC_VIEWER_CALIBRATE=1` tries the waits of the FLI interrupt around the chosen ones and says which show the picture.

use std::path::{Path, PathBuf};
use std::time::Duration;

use cc_assets::picture::{Mode, Picture};
use cc_formats::bitmap::{Format, write};
use cc_formats::viewer::{Data, TIMINGS, Timing, program_timed};
use cc_vic::{COLODORE, Color, bitmap, fli};
use cc_vice::{Model, Vice, monitor::Monitor};

struct Emulator(Vice);

impl Drop for Emulator {
    fn drop(&mut self) {
        self.0.stop();
    }
}

/// Numbers that look random, the same in each run.
struct Dice(u64);

impl Dice {
    fn byte(&mut self) -> u8 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 24) as u8
    }

    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.byte()).collect()
    }
}

/// A picture of random bytes: every line has colours of its own, as the C64 can show them.
fn random(mode: Mode, dice: &mut Dice) -> Picture {
    let mut p = Picture::new(mode);
    p.border = Color::Cyan;
    if let Some(kind) = mode.chars() {
        // A whole set, and screen codes and colours by chance. Each field's own colour is none of the backgrounds
        // and shared colours (one of the first eight but blue), or its dots could be drawn with other shapes, more
        // than the set has. Multicolour: only fields in multicolour.
        p.background = Color::Blue;
        p.shared = [10, 13, 14][..kind.shared()].to_vec();
        let multicolor = kind == cc_vic::chars::Kind::Multicolor;
        let own = |c: &u8| if c & 7 == 6 { 2 } else { c & 7 } | if multicolor { 8 } else { 0 };
        let e =
            cc_vic::chars::Encoded { set: dice.bytes(2048), screen: dice.bytes(bitmap::CELLS), colors: dice.bytes(bitmap::CELLS).iter().map(own).collect() };
        p.dots = cc_vic::chars::decode(kind, &p.char_colors(), &e);
        return p;
    }
    match mode.fli() {
        Some(kind) => {
            let b = fli::Bytes {
                bitmap: dice.bytes(bitmap::DOTS_BYTES),
                screens: (0..8).map(|_| dice.bytes(bitmap::CELLS)).collect(),
                colors: if kind == fli::Kind::Fli { dice.bytes(bitmap::CELLS).iter().map(|c| c & 15).collect() } else { vec![0; bitmap::CELLS] },
                backgrounds: if kind == fli::Kind::Fli { dice.bytes(bitmap::HEIGHT).iter().map(|c| c & 15).collect() } else { vec![0; bitmap::HEIGHT] },
            };
            if kind == fli::Kind::Fli {
                p.backgrounds = b.backgrounds.clone();
            }
            p.dots = fli::decode(kind, &b);
        }
        None => {
            let m = mode.bitmap().unwrap();
            p.background = Color::Blue;
            let b = bitmap::Bytes {
                bitmap: dice.bytes(bitmap::DOTS_BYTES),
                screen: dice.bytes(bitmap::CELLS),
                colors: dice.bytes(bitmap::CELLS).iter().map(|c| c & 15).collect(),
            };
            p.dots = bitmap::decode(m, p.background as u8, &b);
        }
    }
    p
}

/// The VICE to start, if there is one.
fn found() -> Option<PathBuf> {
    cc_vice::find(std::env::var_os("CC_VICE").map(PathBuf::from).as_deref()).map(|f| f.path)
}

/// The C64s whose lines differ in length.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Machine {
    Pal,
    Ntsc,
    Old,
}

/// The inner 320 x 200 dots of a few frames, a little apart.
fn frames(vice: &Path, prg: &[u8], n: usize, machine: Machine) -> Vec<Vec<u8>> {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("picture.prg");
    std::fs::write(&file, prg).unwrap();
    if let Some(shots) = std::env::var_os("CC_VIEWER_SHOTS") {
        std::fs::write(Path::new(&shots).join("last.prg"), prg).unwrap();
    }
    let (model, old) = match machine {
        Machine::Pal => (Model::Pal, &[][..]),
        Machine::Ntsc => (Model::Ntsc, &[][..]),
        Machine::Old => (Model::Ntsc, &["-ntscold"][..]),
    };
    let v = Emulator(Vice::start(vice, Some(&file), model, &dir.path().join("vicerc"), &[&["-minimized", "-sounddev", "dummy"][..], old].concat()).unwrap());
    // RUN, the copies, the first frames; the monitor stops the C64 only after that.
    std::thread::sleep(Duration::from_secs(8));
    let mut m: Monitor = v.0.monitor().unwrap();
    let pc = m.registers().unwrap().iter().find(|r| r.0 == 3).map(|r| r.1).unwrap_or(0);
    assert!((0x0801..0x3C00).contains(&pc), "the viewer doesn't run: the processor is at ${pc:04X}");
    let mut all = vec![];
    for _ in 0..n {
        m.resume().unwrap();
        std::thread::sleep(Duration::from_millis(230));
        let s = m.screen().unwrap();
        let (x, y, w, h) = s.inner;
        assert_eq!((w, h), (320, 200));
        all.push((0..200).flat_map(|r| s.dots[(y as usize + r) * s.width as usize + x as usize..][..320].to_vec()).collect());
    }
    m.resume().unwrap();
    drop(m);
    all
}

/// The colour numbers that the picture should show.
fn expected(p: &Picture) -> Vec<u8> {
    let (w, wide) = (p.mode.width(), p.mode.wide());
    (0..200).flat_map(|y| (0..320).map(move |x| (x, y))).map(|(x, y)| p.dots[y * w + x / wide]).collect()
}

/// The lines that differ, and how many dots in each.
fn wrong_lines(got: &[u8], want: &[u8]) -> Vec<(usize, usize)> {
    (0..200)
        .filter_map(|y| {
            let n = (0..320).filter(|x| got[y * 320 + x] != want[y * 320 + x]).count();
            (n > 0).then_some((y, n))
        })
        .collect()
}

fn data_of(p: &Picture) -> (Vec<u8>, Vec<Vec<u8>>, Vec<u8>) {
    let kind = p.mode.fli().unwrap();
    let b = fli::encode(kind, &p.backgrounds, &p.dots).unwrap();
    (b.colors, b.screens, b.bitmap)
}

/// A wait of `cycles` as (loops, nops, bit): 5 * loops - 1 + 2 * nops + 3 * bit.
fn wait(cycles: u16) -> (u16, u16, u16) {
    (0..2)
        .flat_map(|bit| (0..5).map(move |nops| (bit, nops)))
        .find_map(|(bit, nops)| {
            let rest = (cycles + 1).checked_sub(2 * nops + 3 * bit)?;
            (rest % 5 == 0 && rest > 0).then_some((rest / 5, nops, bit))
        })
        .unwrap()
}

fn cycles(t: (u16, u16, u16)) -> u16 {
    5 * t.0 - 1 + 2 * t.1 + 3 * t.2
}

#[test]
fn pictures_show_themselves() {
    let Some(vice) = found() else {
        println!("no VICE: nothing to see");
        return;
    };
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15);

    // `CC_VIEWER_CALIBRATE=pal`, `ntsc` or `old`, and `=sync,first` for other cycles to begin with.
    if let Some(c) = std::env::var_os("CC_VIEWER_CALIBRATE") {
        let c = c.to_string_lossy().into_owned();
        let (name, around) = c.split_once('=').unwrap_or((&c, ""));
        let machine = match name {
            "ntsc" => Machine::Ntsc,
            "old" => Machine::Old,
            _ => Machine::Pal,
        };
        let chosen = match machine {
            Machine::Pal => TIMINGS.pal,
            Machine::Ntsc => TIMINGS.ntsc,
            Machine::Old => TIMINGS.old,
        };
        let p = random(Mode::Fli, &mut dice);
        let (colors, screens, bitmap) = data_of(&p);
        let want = expected(&p);
        let (sync, first) =
            around.split_once(',').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap_or((cycles(chosen.sync), cycles(chosen.first)));
        for s in sync - 1..=sync + 1 {
            for f in first - 2..=first + 1 {
                let mut t = TIMINGS;
                let one = Timing { sync: wait(s), first: wait(f) };
                match machine {
                    Machine::Pal => t.pal = one,
                    Machine::Ntsc => t.ntsc = one,
                    Machine::Old => t.old = one,
                }
                let prg = program_timed(&p, &Data { colors: &colors, screens: &screens, bitmap: &bitmap }, t).unwrap();
                let shown = frames(&vice, &prg, 8, machine);
                let wrong: Vec<_> = shown.iter().map(|f| wrong_lines(f, &want)).collect();
                println!(
                    "sync {s} first {f}: {}",
                    wrong.iter().map(|w| format!("{} lines wrong {:?}", w.len(), &w[..w.len().min(4)])).collect::<Vec<_>>().join(" | ")
                );
            }
        }
        return;
    }

    let machines = [
        (Mode::Multicolor, Machine::Pal),
        (Mode::Hires, Machine::Pal),
        (Mode::Characters, Machine::Pal),
        (Mode::MulticolorCharacters, Machine::Pal),
        (Mode::Ecm, Machine::Pal),
        (Mode::Fli, Machine::Pal),
        (Mode::Afli, Machine::Pal),
    ]
    .into_iter()
    .chain([Machine::Ntsc, Machine::Old].into_iter().flat_map(|m| [(Mode::Fli, m), (Mode::Afli, m)]));
    for (mode, machine) in machines {
        let p = random(mode, &mut dice);
        let prg = write(&p, Format::Viewer, &COLODORE, None).unwrap().remove(0).1;
        let want = expected(&p);
        for (i, f) in frames(&vice, &prg, 4, machine).iter().enumerate() {
            let wrong = wrong_lines(f, &want);
            if let Some(shots) = std::env::var_os("CC_VIEWER_SHOTS").filter(|_| !wrong.is_empty()) {
                for (name, dots) in [("got", f), ("want", &want)] {
                    let rgb: Vec<u8> = dots.iter().flat_map(|c| COLODORE[*c as usize & 15]).collect();
                    let file = std::fs::File::create(Path::new(&shots).join(format!("{mode:?}-{machine:?}-{name}.png"))).unwrap();
                    let mut e = png::Encoder::new(file, 320, 200);
                    e.set_color(png::ColorType::Rgb);
                    e.write_header().unwrap().write_image_data(&rgb).unwrap();
                }
            }
            assert!(wrong.is_empty(), "{mode:?} on {machine:?}, frame {i}: {} lines differ, the first {:?}", wrong.len(), &wrong[..wrong.len().min(8)]);
        }
    }

    // IFLI: each frame shows one of its two pictures, the second a hires dot further right; both come in turn.
    let mut p = Picture::new(Mode::Ifli);
    p.border = Color::Cyan;
    let b = fli::Bytes {
        bitmap: dice.bytes(2 * bitmap::DOTS_BYTES),
        screens: (0..16).map(|_| dice.bytes(bitmap::CELLS)).collect(),
        colors: dice.bytes(bitmap::CELLS).iter().map(|c| c & 15).collect(),
        backgrounds: dice.bytes(bitmap::HEIGHT).iter().map(|c| c & 15).collect(),
    };
    p.backgrounds = b.backgrounds.clone();
    p.dots = fli::decode(fli::Kind::Fli, &b);
    let prg = write(&p, Format::Viewer, &COLODORE, None).unwrap().remove(0).1;
    let first: Vec<u8> = (0..200).flat_map(|y| (0..320).map(move |x| (x, y))).map(|(x, y)| p.dots[y * 160 + x / 2]).collect();
    let second: Vec<u8> = (0..200)
        .flat_map(|y| (0..320).map(move |x| (x, y)))
        .map(|(x, y)| if x == 0 { p.backgrounds[y] } else { p.dots[32000 + y * 160 + (x - 1) / 2] })
        .collect();
    let mut seen = [false; 2];
    for (i, f) in frames(&vice, &prg, 8, Machine::Pal).iter().enumerate() {
        let (a, b) = (wrong_lines(f, &first), wrong_lines(f, &second));
        if let Some(shots) = std::env::var_os("CC_VIEWER_SHOTS").filter(|_| !a.is_empty() && !b.is_empty()) {
            for (name, dots) in [("got", f), ("first", &first), ("second", &second)] {
                let rgb: Vec<u8> = dots.iter().flat_map(|c| COLODORE[*c as usize & 15]).collect();
                let file = std::fs::File::create(Path::new(&shots).join(format!("Ifli-{i}-{name}.png"))).unwrap();
                let mut e = png::Encoder::new(file, 320, 200);
                e.set_color(png::ColorType::Rgb);
                e.write_header().unwrap().write_image_data(&rgb).unwrap();
            }
        }
        assert!(a.is_empty() || b.is_empty(), "IFLI, frame {i}: neither picture; lines that differ {:?} and {:?}", &a[..a.len().min(6)], &b[..b.len().min(6)]);
        seen[if a.is_empty() { 0 } else { 1 }] = true;
    }
    assert_eq!(seen, [true, true], "IFLI shows both pictures in turn");

    // PETSCII: the codes and colours where the C64 shows text.
    let mut p = Picture::new(Mode::Petscii);
    p.dots = dice.bytes(bitmap::CELLS);
    p.colors = dice.bytes(bitmap::CELLS).iter().map(|c| c & 15).collect();
    let prg = write(&p, Format::Viewer, &COLODORE, None).unwrap().remove(0).1;
    let (codes, colors) = text(&vice, &prg);
    assert_eq!(codes, p.dots);
    assert_eq!(colors, p.colors);
}

/// The text screen and its colours, once the program runs.
fn text(vice: &Path, prg: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("picture.prg");
    std::fs::write(&file, prg).unwrap();
    let v = Emulator(Vice::start(vice, Some(&file), Model::Pal, &dir.path().join("vicerc"), &["-minimized", "-sounddev", "dummy"]).unwrap());
    std::thread::sleep(Duration::from_secs(8));
    let mut m = v.0.monitor().unwrap();
    let codes = m.read_ram(0x0400, 0x07E7).unwrap();
    let colors = m.read(cc_vice::monitor::bank::IO, 0xD800, 0xDBE7).unwrap().iter().map(|c| c & 15).collect();
    m.resume().unwrap();
    (codes, colors)
}
