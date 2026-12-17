//! A picture as a C64 program that shows itself: `c64/cc64-viewer/viewer.s`, with the picture's bytes behind it.

use cc_assets::picture::{Mode, Picture};

const SOURCE: &str = include_str!("../../../c64/cc64-viewer/viewer.s");
const START: u16 = 0x0801;
const COLORS: usize = 0x3C00;
const SCREENS: usize = 0x4000;
const BITMAP: usize = 0x6000;
const SECOND: usize = 0x8000;
/// The lines of the picture that get a bad line of their own (52 to 247).
const FLI_LINES: std::ops::RangeInclusive<usize> = 52..=247;

/// The waits of the FLI interrupt, in cycles: up to the look at `$D012` at the end of line 45, and from line 46 to
/// the jump to line 51's code. Each is `5 * loops - 1 + 2 * nops + 3 * bit` cycles.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub sync: (u16, u16, u16),
    pub first: (u16, u16, u16),
}

/// The C64s whose lines differ in length: PAL (63 cycles), NTSC (65, the 6567R8) and the first NTSC C64s (64, the
/// 6567R56A). The viewer finds out which one runs it.
#[derive(Clone, Copy, Debug)]
pub struct Timings {
    pub pal: Timing,
    pub ntsc: Timing,
    pub old: Timing,
}

/// Measured in VICE's x64sc (`tests/viewer.rs` with `CC_VIEWER_CALIBRATE=pal`, `ntsc`, `old`). PAL: 46 cycles take
/// the last cycle away in each frame, 45 and 47 only in some. After 46, line 51's wait shows the picture with 304 and
/// 305 cycles; 303 spoils every line, 306 the first line's bug. A line of the old NTSC is a cycle longer: 47, and
/// 309 or 310 (46 and 48 fail in some frames); NTSC's is two longer: 48, and 314 or 315. Each takes the last wait
/// that shows the picture: five lines from 46 to 51 make 5 and 10 cycles more.
pub const TIMINGS: Timings = Timings {
    pal: Timing { sync: (9, 1, 0), first: (60, 3, 0) },
    ntsc: Timing { sync: (9, 2, 0), first: (62, 3, 0) },
    old: Timing { sync: (8, 4, 0), first: (61, 3, 0) },
};

/// A line's code: its bytes, and where the `bit $ea` begins that NTSC makes longer.
const LINE_SIZE: u16 = 18;
const LINE_BIT: u16 = 11;

/// What the VIC reads: the colour RAM, the screens (PETSCII: the codes), the bitmap.
pub struct Data<'a> {
    pub colors: &'a [u8],
    pub screens: &'a [Vec<u8>],
    pub bitmap: &'a [u8],
}

pub fn program(p: &Picture, d: &Data) -> Result<Vec<u8>, String> {
    program_timed(p, d, TIMINGS)
}

/// The part of the viewer between `; sync begin` and `; sync end` once more for another machine: its labels and
/// waits get `suffix`.
fn sync_for(source: &str, suffix: &str) -> String {
    let begin = source.find("; sync begin").expect("viewer.s: ; sync begin");
    let end = source.find("; sync end").expect("viewer.s: ; sync end");
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        let w = std::mem::take(word);
        let lower = w == "sync" || w.starts_with("sync_");
        let upper = ["SYNC_", "FIRST_"].iter().any(|p| ["LOOPS", "NOPS", "BIT"].iter().any(|k| w == format!("{p}{k}")));
        if lower {
            *out += &format!("sync_{suffix}{}", &w[4..]);
        } else if upper {
            *out += &format!("{w}_{}", suffix.to_uppercase());
        } else {
            *out += &w;
        }
    };
    for c in source[begin..end].chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

#[doc(hidden)]
pub fn program_timed(p: &Picture, d: &Data, t: Timings) -> Result<Vec<u8>, String> {
    let mode = match p.mode {
        Mode::Hires => 0,
        Mode::Multicolor => 1,
        Mode::Petscii => 2,
        Mode::Fli => 3,
        Mode::Afli => 4,
        Mode::Characters => 5,
        Mode::MulticolorCharacters => 6,
        Mode::Ecm => 7,
        Mode::Ifli => 8,
    };
    // $D011 and $D016: a bitmap or text, extended colours, multicolour.
    let control1 = match p.mode {
        Mode::Characters | Mode::MulticolorCharacters => 0x1B,
        Mode::Ecm => 0x5B,
        _ => 0x3B,
    };
    let control2 = if p.mode.wide() == 2 { 0xD8 } else { 0xC8 };
    let extra = |i: usize| p.shared.get(i).copied().unwrap_or(0) as u16;
    let line_bg = |y: usize| p.backgrounds.get(y).copied().unwrap_or(0) as u16;
    // The sync for NTSC and the old NTSC behind PAL's, on the same page.
    let at = SOURCE.find("; sync end").expect("viewer.s: ; sync end");
    let mut source = format!("{}{}{}{}\n", &SOURCE[..at], sync_for(SOURCE, "ntsc"), sync_for(SOURCE, "old"), &SOURCE[at..]);
    if p.mode.fli().is_some() {
        for l in FLI_LINES {
            source += &format!(
                "        lda #${:02X}\n        sta $d021\n        lda #${:02X}\n        sta $d018\n        nop\n        bit $ea\n        lda #${:02X}\n        sta $d011\n",
                line_bg(l - 51),
                ((l - 51) & 7) << 4 | 8,
                0x38 | (l & 7)
            );
        }
    }
    source += "        jmp lines_done\n";
    let background = if p.mode.line_backgrounds() { line_bg(0) } else { p.background as u16 };
    let lines = (*FLI_LINES.end() - *FLI_LINES.start() + 1) as u16;
    let constants = [
        ("mode", mode),
        ("border", p.border as u16),
        ("background", background),
        ("chars", if p.lower { 0x17 } else { 0x15 }),
        ("control1", control1),
        ("control2", control2),
        ("extra1", extra(0)),
        ("extra2", extra(1)),
        ("extra3", extra(2)),
        ("bg197", line_bg(197)),
        ("bg198", line_bg(198)),
        ("bg199", line_bg(199)),
        ("LINES", lines),
        ("LINE_SIZE", LINE_SIZE),
        ("LINE_BIT", LINE_BIT),
        ("SYNC_LOOPS", t.pal.sync.0),
        ("SYNC_NOPS", t.pal.sync.1),
        ("SYNC_BIT", t.pal.sync.2),
        ("FIRST_LOOPS", t.pal.first.0),
        ("FIRST_NOPS", t.pal.first.1),
        ("FIRST_BIT", t.pal.first.2),
        ("SYNC_LOOPS_NTSC", t.ntsc.sync.0),
        ("SYNC_NOPS_NTSC", t.ntsc.sync.1),
        ("SYNC_BIT_NTSC", t.ntsc.sync.2),
        ("FIRST_LOOPS_NTSC", t.ntsc.first.0),
        ("FIRST_NOPS_NTSC", t.ntsc.first.1),
        ("FIRST_BIT_NTSC", t.ntsc.first.2),
        ("SYNC_LOOPS_OLD", t.old.sync.0),
        ("SYNC_NOPS_OLD", t.old.sync.1),
        ("SYNC_BIT_OLD", t.old.sync.2),
        ("FIRST_LOOPS_OLD", t.old.first.0),
        ("FIRST_NOPS_OLD", t.old.first.1),
        ("FIRST_BIT_OLD", t.old.first.2),
    ];
    let code = cc_6502::asm::assemble(&source, START, &constants).map_err(|e| cc_lang::t!("the viewer: {e}"))?;
    // A branch over the end of a page takes a cycle more: the interrupts and all syncs are on one page.
    let label = |n: &str| code.labels.get(n).copied().unwrap_or_default();
    if label("irq1") >> 8 != (label("first_line") - 1) >> 8 {
        return Err(cc_lang::t!("the viewer's interrupts don't fit on their page"));
    }
    // Each line's code must be as long as the patch for NTSC thinks.
    if p.mode.fli().is_some() {
        let line = &code.bytes[(label("lines") - START) as usize..][..LINE_SIZE as usize * 2];
        if line[LINE_BIT as usize] != 0x24 || line[(LINE_SIZE + LINE_BIT) as usize] != 0x24 {
            return Err(cc_lang::t!("the viewer's lines aren't as long as it thinks"));
        }
    }
    let at = |a: usize| a - START as usize;
    if START as usize + code.bytes.len() > COLORS {
        return Err(cc_lang::t!("the viewer is too long"));
    }
    let mut out = code.bytes;
    let mut put = |address: usize, bytes: &[u8]| {
        out.resize(at(address), 0);
        out.extend(bytes);
    };
    // IFLI: the second picture's screens at $8000 and its bitmap at $A000. In the order of their places.
    let mut parts: Vec<(usize, &[u8])> = vec![(COLORS, d.colors)];
    for (i, s) in d.screens.iter().enumerate() {
        parts.push((if i < 8 { SCREENS + i * 0x400 } else { SECOND + (i - 8) * 0x400 }, s));
    }
    for (i, b) in d.bitmap.chunks(8000).enumerate() {
        parts.push((if i == 0 { BITMAP } else { SECOND + 0x2000 }, b));
    }
    parts.sort_by_key(|p| p.0);
    for (address, bytes) in parts {
        put(address, bytes);
    }
    Ok([&START.to_le_bytes()[..], &out].concat())
}
