//! A picture as a C64 program that shows itself: `c64/cc64-viewer/viewer.s`, with the picture's bytes behind it.

use cc_assets::picture::{Mode, Picture};

const SOURCE: &str = include_str!("../../../c64/cc64-viewer/viewer.s");
const START: u16 = 0x0801;
const COLORS: usize = 0x3C00;
const SCREENS: usize = 0x4000;
const BITMAP: usize = 0x6000;
/// The lines of the picture that get a bad line of their own (52 to 247).
const FLI_LINES: std::ops::RangeInclusive<usize> = 52..=247;

/// The waits of the FLI interrupt, in cycles: up to the look at `$D012` at the end of line 45, and from line 46 to
/// the write of line 51's screen. Each is `5 * loops - 1 + 2 * nops + 3 * bit` cycles.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub sync: (u16, u16, u16),
    pub first: (u16, u16, u16),
}

/// Measured in VICE's x64sc (`tests/viewer.rs` with `CC_VIEWER_CALIBRATE`): 46 cycles take the last cycle away in each
/// frame, 45 and 47 only in some. After 46, line 51's wait shows the picture with 307 and 308 cycles; 306 spoils
/// every line, 309 the first line's bug.
pub const TIMING: Timing = Timing { sync: (9, 1, 0), first: (61, 2, 0) };

/// What the VIC reads: the colour RAM, the screens (PETSCII: the codes), the bitmap.
pub struct Data<'a> {
    pub colors: &'a [u8],
    pub screens: &'a [Vec<u8>],
    pub bitmap: &'a [u8],
}

pub fn program(p: &Picture, d: &Data) -> Result<Vec<u8>, String> {
    program_timed(p, d, TIMING)
}

#[doc(hidden)]
pub fn program_timed(p: &Picture, d: &Data, t: Timing) -> Result<Vec<u8>, String> {
    let mode = match p.mode {
        Mode::Hires => 0,
        Mode::Multicolor => 1,
        Mode::Petscii => 2,
        Mode::Fli => 3,
        Mode::Afli => 4,
    };
    let line_bg = |y: usize| p.backgrounds.get(y).copied().unwrap_or(0) as u16;
    let mut source = format!("{SOURCE}\n");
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
    let background = if p.mode == Mode::Fli { line_bg(0) } else { p.background as u16 };
    let constants = [
        ("mode", mode),
        ("border", p.border as u16),
        ("background", background),
        ("chars", if p.lower { 0x17 } else { 0x15 }),
        ("bg197", line_bg(197)),
        ("bg198", line_bg(198)),
        ("bg199", line_bg(199)),
        ("SYNC_LOOPS", t.sync.0),
        ("SYNC_NOPS", t.sync.1),
        ("SYNC_BIT", t.sync.2),
        ("FIRST_LOOPS", t.first.0),
        ("FIRST_NOPS", t.first.1),
        ("FIRST_BIT", t.first.2),
    ];
    let code = cc_6502::asm::assemble(&source, START, &constants).map_err(|e| format!("the viewer: {e}"))?;
    let at = |a: usize| a - START as usize;
    if START as usize + code.bytes.len() > COLORS {
        return Err("the viewer is too long".into());
    }
    let mut out = code.bytes;
    let mut put = |address: usize, bytes: &[u8]| {
        out.resize(at(address), 0);
        out.extend(bytes);
    };
    put(COLORS, d.colors);
    for (i, s) in d.screens.iter().enumerate() {
        put(SCREENS + i * 0x400, s);
    }
    if !d.bitmap.is_empty() {
        put(BITMAP, d.bitmap);
    }
    Ok([&START.to_le_bytes()[..], &out].concat())
}
