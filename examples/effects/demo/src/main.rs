//! A demo in three parts, with c64::demo: colour bars in the border, a scroll text on a wave, and the end. One
//! tune plays from the first second to the last, and the parts change on its clock: the bars at its moment 200
//! (4 seconds), the wave at 1,000 (20 seconds). Each part fades to black before the next one begins.
//!
//! A part has up to five steps: `prepare` while the part before still shows, `start` at the switch, `run`
//! while it shows, `fade` after its end, and the next part's `start`. demo::run calls them in that order.
//!
//! Memory: the tune lies at $A000 to $BFFF. The wave's screen and character set are in the VIC's last bank,
//! $C000 to $CFFF, so the program's stack begins below it. After the SDK's example `little_demo` (MIT or
//! Apache-2.0), without its loading from the disk.
//!
//! README.md has the drawings: the parts on the music's clock, and the bars with their fade.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here music.song.ron.
mod assets;

use c64::demo::{self, Part};
use c64::prelude::*;
use c64::vic::{Control1, Control2};

c64::main!(start, stack_top = 0xC000);

// The bars' state, shared by the raster interrupts and the main program. In the zero page, as the handlers
// run 17 times a picture and a zero-page byte is a cycle faster to read and write.
mem::zero_page! {
    /// The bar being shown: 0 to 15.
    static BAR: u8 = 0;
    /// Counts the pictures; PHASE / 4 moves the colours a bar up every 4 pictures.
    static PHASE: u8 = 0;
    /// How many steps darker: 0, and 1 to 4 while the part fades.
    static DIM: u8 = 0;
}

/// The bars' colours, from the dark blue of the night over the white of the day back again.
const GRADIENT: [Color; 16] = [
    Color::Blue, Color::Blue, Color::LightBlue, Color::Cyan, Color::White, Color::Cyan, Color::LightBlue, Color::Purple,
    Color::Red, Color::Orange, Color::Yellow, Color::White, Color::Yellow, Color::Orange, Color::Red, Color::Purple,
];

/// The colour of bar `n`, `DIM` steps darker. `& 15` keeps the index in the gradient's 16 colours.
fn bar_color(n: u8) -> Color {
    let mut c = GRADIENT[((n + (PHASE.get() >> 2)) & 15) as usize];
    for _ in 0..DIM.get() {
        c = demo::darker(c);
    }
    c
}

/// The first bar: the frame begins, the bars move on a little.
extern "C" fn first_bar() {
    PHASE.set(PHASE.get().wrapping_add(1));
    BAR.set(0);
    vic::BORDER.write(bar_color(0));
}

/// The next bar.
extern "C" fn next_bar() {
    BAR.set(BAR.get() + 1);
    vic::BORDER.write(bar_color(BAR.get()));
}

/// After the last bar: black down to the next picture.
extern "C" fn end_bars() {
    vic::BORDER.write(Color::Black);
}

/// 16 bars of 12 lines from line 56, to line 247, and black from line 248 = 56 + 12 × 16; the first one also
/// counts the frame. Made while compiling.
static BARS: [Raster; 17] = {
    let mut t = [Raster::new(56, first_bar); 17];
    let mut i = 1;
    while i < 16 {
        t[i] = Raster::new(56 + 12 * i as u16, next_bar);
        i += 1;
    }
    t[16] = Raster::new(56 + 12 * 16, end_bars);
    t
};

/// Part 1: the bars, with the screen switched off: the border fills the whole picture.
struct Bars;

impl Part for Bars {
    fn start(&mut self) {
        // The screen off: no rows of text, and the border's colour over the whole picture.
        irq::modify_control1(|c| c - Control1::DISPLAY_ON);
        DIM.set(0);
        irq::set_rasters(&BARS);
    }

    /// Four steps darker, one every 8 frames; `true` when done. demo::run calls it until then.
    fn fade(&mut self) -> bool {
        vic::wait_frames(8);
        DIM.set(DIM.get() + 1);
        DIM.get() == 4
    }
}

/// The wave's screen and the character set it draws into, in the VIC's bank 3, and between them the font:
/// the C64's letters with small ones, of which the message needs codes 32 to 90. A font begins at a multiple
/// of 256; it can't be in the program, whose memory the SDK's copies refuse to write.
const SCREEN: u16 = 0xC000;
const FONT: u16 = 0xC400;
const SET: u16 = 0xC800;

/// The scroll text, in capitals: the font's codes 65 to 90 are capitals, as in ASCII.
const MESSAGE: &[u8] = b"    A DEMO IN THREE PARTS: BARS, THIS WAVE AND THE END. ONE TUNE FOR ALL, AND THE PARTS \
    CHANGE ON ITS BEAT...        ";

/// The message with its first 40 letters once more at the end: 40 letters from any place, no copying.
static LOOPED: [u8; MESSAGE.len() + 40] = {
    let mut looped = [0u8; MESSAGE.len() + 40];
    let mut i = 0;
    while i < looped.len() {
        looped[i] = MESSAGE[i % MESSAGE.len()];
        i += 1;
    }
    looped
};

/// The band's colours: 5 columns each. They stand still; the letters run through them.
const RAINBOW: [Color; 8] = [Color::Red, Color::Orange, Color::Yellow, Color::LightGreen, Color::Cyan, Color::LightBlue, Color::Purple, Color::LightRed];
/// The heights: 0 to 40 lines, the band's 6 rows. 256 steps around 20, 20 up and down; made while compiling.
static WAVE: [u8; 256] = fx::sine(20, 20);

/// One raster entry below the picture: the frames count while the wave shows.
extern "C" fn nothing() {}
static QUIET: [Raster; 1] = [Raster::new(251, nothing)];

/// Part 2: the scroll text on a wave (see the example DYCP).
struct Wave {
    /// The SDK's DYCP, made in `prepare`: `None` until then.
    dycp: Option<fx::Dycp>,
    /// Each column's height in this picture, 0 to 40.
    heights: [u8; 40],
    /// The message's letter in column 0.
    first: usize,
    /// The fine scrolling, 0 to 7: after 8 the text moves on by a letter.
    fine: u8,
    /// The wave's angle, 3 steps further each picture.
    phase: u8,
    /// How many steps darker the rainbow is: 0, and 1 to 4 while the part fades.
    dim: u8,
}

impl Wave {
    /// The rainbow, `dim` steps darker, in the band's rows 8 to 13.
    fn paint(&self) {
        for column in 0..40u16 {
            let mut c = RAINBOW[(column / 5) as usize];
            for _ in 0..self.dim {
                c = demo::darker(c);
            }
            for row in 8..14u8 {
                color_ram::write(screen::cell(column as u8, row), c);
            }
        }
    }
}

impl Part for Wave {
    /// While the bars show (the screen is off): the font, the band, the rest of the screen empty.
    fn prepare(&mut self, _: Option<&mut Loader>) {
        // 2 KB: codes 128 to 255 land in the band's set, which is cleared after them.
        mem::copy_char_rom(mem::CharSet::LowerUpper, FONT);
        mem::fill(SET, 2048, 0);
        // The band: 6 rows high, its letters from the font.
        let mut dycp = fx::Dycp::new(SET, 6, FONT);
        // Character 255, which the band never uses (it has 0 to 239), on the rest of the screen: empty.
        mem::fill(SCREEN, 1000, 255);
        // The band's codes on the screen, from row 8: rows 8 to 13, lines 115 to 162.
        dycp.show(SCREEN, 8);
        self.dycp = Some(dycp);
        self.paint();
    }

    fn start(&mut self) {
        vic::BORDER.write(Color::Black);
        vic::BACKGROUND0.write(Color::Black);
        VideoLayout::text(SCREEN, SET).apply();
        // 38 columns, fine scrolling 0: the border hides the column where letters come in.
        vic::CONTROL2.write(Control2::empty());
        // The screen on again, 25 rows, the vertical scrolling 3: the C64's usual one. Set all of it, whatever Bars left.
        irq::modify_control1(|_| Control1::DISPLAY_ON | Control1::ROWS25 | Control1::from_bits_truncate(3));
        irq::set_rasters(&QUIET);
    }

    /// The part draws in `run`: so End is prepared only after this part's fade.
    fn runs(&self) -> bool {
        true
    }

    /// One picture: the next letters and heights while the band shows, the drawing after it.
    fn run(&mut self) -> bool {
        // 40 letters from `first` on; LOOPED has the beginning once more at its end.
        let text: &[u8; 40] = LOOPED[self.first..self.first + 40].try_into().unwrap();
        // heights[k] = WAVE[phase - fine + 8k]: `- fine` keeps the wave on the screen while the band moves.
        fx::sample(&WAVE, self.phase.wrapping_sub(self.fine), 8, &mut self.heights);
        // The band is rows 8 to 13, lines 115 to 162: draw below it. Done by line 54 of the next picture.
        vic::wait_line(163);
        if let Some(d) = &mut self.dycp {
            d.draw(text, &self.heights);
        }
        // The band 7 - fine dots to the right: one dot further left in each picture.
        vic::set_scroll_x(7 - self.fine);
        self.fine += 1;
        if self.fine == 8 {
            self.fine = 0;
            self.first = if self.first + 1 == MESSAGE.len() { 0 } else { self.first + 1 };
        }
        // The wave moves 3 steps a picture; a u8 goes round at 256, as the table does.
        self.phase = self.phase.wrapping_add(3);
        // Never over by itself: the music's moment 1000 ends it.
        false
    }

    /// The rainbow four steps darker while the letters go on, one step every 8 pictures.
    fn fade(&mut self) -> bool {
        for _ in 0..8 {
            self.run();
        }
        self.dim += 1;
        self.paint();
        self.dim == 4
    }
}

/// Part 3: the end. Its text goes to the screen at $0400 while the wave shows: the VIC looks elsewhere.
struct End;

/// `text` from `column` of `row` on the screen at $0400, as screen codes of the set with small letters: there
/// a to z are codes 1 to 26 (ASCII 97 to 122, less 96), and capitals, digits and signs keep their ASCII codes.
fn put(row: u16, column: u16, text: &str) {
    for (i, b) in text.bytes().enumerate() {
        let code = if b.is_ascii_lowercase() { b - 96 } else { b };
        mem::ram_write(0x0400 + 40 * row + column + i as u16, code);
    }
}

impl Part for End {
    /// While the wave fades: the VIC shows the screen at $C000, so this one can be written.
    fn prepare(&mut self, _: Option<&mut Loader>) {
        mem::fill(0x0400, 1000, b' ');
        put(10, 13, "That was it.");
        put(12, 9, "Parts, joins and music");
        put(13, 13, "with c64::demo");
    }

    fn start(&mut self) {
        mem::fill(color_ram::BASE, 1000, Color::Cyan as u8);
        vic::BORDER.write(Color::Black);
        vic::BACKGROUND0.write(Color::Black);
        // The layout every program starts with: the screen at $0400, the characters with small letters.
        VideoLayout::START.apply();
        vic::CONTROL2.write(Control2::COLS40);
        irq::modify_control1(|_| Control1::DISPLAY_ON | Control1::ROWS25 | Control1::from_bits_truncate(3));
    }
}

fn start() {
    vic::BORDER.write(Color::Black);
    assets::music::TITLE.play();
    // The KERNAL's 60 Hz tick (keyboard, clock) would take time from the wave's drawing.
    irq::set_kernal_tick(false);
    // demo::run borrows the parts: the wave, which has state, is a variable of its own.
    let mut wave = Wave { dycp: None, heights: [0; 40], first: 0, fine: 0, phase: 0, dim: 0 };
    // The parts in order, each until its moment of the music; the last one for ever. No loader: nothing is
    // loaded from the disk.
    demo::run(
        &mut [
            demo::Step::new(&mut Bars, Until::Music(200)),
            demo::Step::new(&mut wave, Until::Music(1000)),
            demo::Step::new(&mut End, Until::Done),
        ],
        None,
    );
}
