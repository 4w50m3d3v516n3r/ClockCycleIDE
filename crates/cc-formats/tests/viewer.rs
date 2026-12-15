//! The pictures' programs in VICE: what the C64 shows must be the picture, in each frame. With `CC_VICE`, the folder of
//! VICE 3.10, else the VICE in the PATH; without a VICE the test says so and passes.
//!
//! `CC_VIEWER_CALIBRATE=1` tries the waits of the FLI interrupt around the chosen ones and says which show the picture.

use std::path::{Path, PathBuf};
use std::time::Duration;

use cc_assets::picture::{Mode, Picture};
use cc_formats::bitmap::{Format, write};
use cc_formats::viewer::{Data, TIMING, Timing, program_timed};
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

/// The inner 320 x 200 dots of a few frames, a little apart.
fn frames(vice: &Path, prg: &[u8], n: usize) -> Vec<Vec<u8>> {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("picture.prg");
    std::fs::write(&file, prg).unwrap();
    if let Some(shots) = std::env::var_os("CC_VIEWER_SHOTS") {
        std::fs::write(Path::new(&shots).join("last.prg"), prg).unwrap();
    }
    let v = Emulator(Vice::start(vice, Some(&file), Model::Pal, &dir.path().join("vicerc"), &["-minimized", "-sounddev", "dummy"]).unwrap());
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

    if std::env::var_os("CC_VIEWER_CALIBRATE").is_some() {
        let p = random(Mode::Fli, &mut dice);
        let (colors, screens, bitmap) = data_of(&p);
        let want = expected(&p);
        let (sync, first) = (cycles(TIMING.sync), cycles(TIMING.first));
        for s in sync - 1..=sync + 1 {
            for f in first - 2..=first + 1 {
                let t = Timing { sync: wait(s), first: wait(f) };
                let prg = program_timed(&p, &Data { colors: &colors, screens: &screens, bitmap: &bitmap }, t).unwrap();
                let shown = frames(&vice, &prg, 8);
                let wrong: Vec<_> = shown.iter().map(|f| wrong_lines(f, &want)).collect();
                println!(
                    "sync {s} first {f}: {}",
                    wrong.iter().map(|w| format!("{} lines wrong {:?}", w.len(), &w[..w.len().min(4)])).collect::<Vec<_>>().join(" | ")
                );
            }
        }
        return;
    }

    for (mode, format) in [(Mode::Multicolor, Format::Viewer), (Mode::Hires, Format::Viewer), (Mode::Fli, Format::Viewer), (Mode::Afli, Format::Viewer)] {
        let p = random(mode, &mut dice);
        let prg = write(&p, format, &COLODORE, None).unwrap().remove(0).1;
        let want = expected(&p);
        for (i, f) in frames(&vice, &prg, 4).iter().enumerate() {
            let wrong = wrong_lines(f, &want);
            if let Some(shots) = std::env::var_os("CC_VIEWER_SHOTS").filter(|_| !wrong.is_empty()) {
                for (name, dots) in [("got", f), ("want", &want)] {
                    let rgb: Vec<u8> = dots.iter().flat_map(|c| COLODORE[*c as usize & 15]).collect();
                    let file = std::fs::File::create(Path::new(&shots).join(format!("{mode:?}-{name}.png"))).unwrap();
                    let mut e = png::Encoder::new(file, 320, 200);
                    e.set_color(png::ColorType::Rgb);
                    e.write_header().unwrap().write_image_data(&rgb).unwrap();
                }
            }
            assert!(wrong.is_empty(), "{mode:?}, frame {i}: {} lines differ, the first {:?}", wrong.len(), &wrong[..wrong.len().min(8)]);
        }
    }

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
