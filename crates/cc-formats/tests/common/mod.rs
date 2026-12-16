//! For the tests that play other trackers' songs with their own players and with ours: the SID's registers frame
//! by frame, and how much the same they sound.
#![allow(dead_code)]

use cc_assets::song::Song;
use cc_sid::{Machine, Model, Video};

/// The SID's registers after each frame.
pub type Frames = Vec<[u8; 64]>;

/// Our player with the song, for so many frames, each with as many calls as its speed.
pub fn ours(song: &Song, frames: usize) -> Frames {
    let c = song.compile(None).unwrap();
    let mut m = Machine::new(Model::Mos6581, Video::Pal, 44100);
    m.load(cc_assets::song::ADDRESS, &c.bytes);
    m.call(c.init(), 0, 0, 0, 0, 1_000_000).unwrap();
    (0..frames)
        .map(|_| {
            for _ in 0..c.speed {
                m.call(c.play(), 0, 0, 0, 0, 19_656 / c.speed as u32).expect("play returns");
            }
            m.writes.clear();
            m.registers
        })
        .collect()
}

/// A program at `load` with its init and the routine that runs `calls` times in each frame.
pub fn program(load: u16, bytes: &[u8], init: u16, play: u16, calls: u8, frames: usize) -> Frames {
    let mut m = Machine::new(Model::Mos6581, Video::Pal, 44100);
    m.load(load, bytes);
    m.call(init, 0, 0, 0, 0, 1_000_000).unwrap();
    (0..frames)
        .map(|_| {
            for _ in 0..calls {
                m.call(play, 0, 0, 0, 0, 19_656 / calls as u32).expect("play returns");
            }
            m.writes.clear();
            m.registers
        })
        .collect()
}

/// The semitone of a frequency, if the voice sounds: gate on and a waveform.
pub fn heard(r: &[u8; 64], v: usize) -> Option<i32> {
    let control = r[v * 7 + 4];
    let f = u16::from_le_bytes([r[v * 7], r[v * 7 + 1]]) as f64;
    (control & 1 != 0 && control & 0xF0 != 0 && control & 8 == 0 && f > 0.0).then(|| (12.0 * (f / 278.4).log2()).round() as i32)
}

/// The first frame in which a voice sounds.
pub fn first(a: &Frames) -> usize {
    a.iter().position(|r| (0..3).any(|v| heard(r, v).is_some())).unwrap_or(0)
}

/// For each voice: of the frames in which their player sounds, how many sound the same in ours, one frame earlier
/// or later allowed. The two are put side by side from their first sound on.
pub fn same(a: &Frames, b: &Frames) -> [f64; 3] {
    let (fa, fb) = (first(a), first(b));
    let a = &a[fa..];
    let b = &b[fb..];
    let n = a.len().min(b.len());
    std::array::from_fn(|v| {
        let (mut count, mut hits) = (0, 0);
        for (f, frame) in a.iter().enumerate().take(n - 1).skip(1) {
            if let Some(x) = heard(frame, v) {
                count += 1;
                if [f - 1, f, f + 1].iter().any(|&g| heard(&b[g], v) == Some(x)) {
                    hits += 1;
                }
            }
        }
        if count == 0 { 1.0 } else { hits as f64 / count as f64 }
    })
}

/// The frames of a voice where the two differ, side by side: control, frequency, pulse and envelope.
pub fn show(a: &Frames, b: &Frames, v: usize, most: usize) {
    let (fa, fb) = (first(a), first(b));
    println!("first sound: theirs frame {fa}, ours {fb}");
    let (a, b) = (&a[fa..], &b[fb..]);
    let n = a.len().min(b.len());
    let differs = |f: usize| heard(&a[f], v).is_some_and(|x| ![f.saturating_sub(1), f, (f + 1).min(n - 1)].iter().any(|&g| heard(&b[g], v) == Some(x)));
    let reg = |r: &[u8; 64]| {
        format!(
            "{:02X} {:04X} {:03X} {:02X}{:02X}",
            r[v * 7 + 4],
            u16::from_le_bytes([r[v * 7], r[v * 7 + 1]]),
            u16::from_le_bytes([r[v * 7 + 2], r[v * 7 + 3]]) & 0xFFF,
            r[v * 7 + 5],
            r[v * 7 + 6]
        )
    };
    for f in (0..n).filter(|&f| (f.saturating_sub(2)..(f + 3).min(n)).any(differs)).take(most) {
        println!("{f:4}  {}  {:?}   |  {}  {:?}", reg(&a[f]), heard(&a[f], v), reg(&b[f]), heard(&b[f], v));
    }
}
