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
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here music.song.ron.
mod assets;

use c64::demo::{self, Part};
use c64::prelude::*;
use c64::vic::{Control1, Control2};

c64::main!(start, stack_top = 0xC000);

mem::zero_page! {
    static BAR: u8 = 0;
    static PHASE: u8 = 0;
    static DIM: u8 = 0;
}

/// The bars' colours, from the dark blue of the night over the white of the day back again.
const GRADIENT: [Color; 16] = [
    Color::Blue, Color::Blue, Color::LightBlue, Color::Cyan, Color::White, Color::Cyan, Color::LightBlue, Color::Purple,
    Color::Red, Color::Orange, Color::Yellow, Color::White, Color::Yellow, Color::Orange, Color::Red, Color::Purple,
];

/// The colour of bar `n`, `DIM` steps darker.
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

/// 16 bars of 12 lines from line 56; the first one also counts the frame.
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
        irq::modify_control1(|c| c - Control1::DISPLAY_ON);
        DIM.set(0);
        irq::set_rasters(&BARS);
    }

    /// Four steps darker, one every 8 frames.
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

const RAINBOW: [Color; 8] = [Color::Red, Color::Orange, Color::Yellow, Color::LightGreen, Color::Cyan, Color::LightBlue, Color::Purple, Color::LightRed];
static WAVE: [u8; 256] = fx::sine(20, 20);

/// One raster entry below the picture: the frames count while the wave shows.
extern "C" fn nothing() {}
static QUIET: [Raster; 1] = [Raster::new(251, nothing)];

/// Part 2: the scroll text on a wave (see the example DYCP).
struct Wave {
    dycp: Option<fx::Dycp>,
    heights: [u8; 40],
    first: usize,
    fine: u8,
    phase: u8,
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
        let mut dycp = fx::Dycp::new(SET, 6, FONT);
        // Character 255, which the band never uses (it has 0 to 239), on the rest of the screen: empty.
        mem::fill(SCREEN, 1000, 255);
        dycp.show(SCREEN, 8);
        self.dycp = Some(dycp);
        self.paint();
    }

    fn start(&mut self) {
        vic::BORDER.write(Color::Black);
        vic::BACKGROUND0.write(Color::Black);
        VideoLayout::text(SCREEN, SET).apply();
        vic::CONTROL2.write(Control2::empty());
        irq::modify_control1(|_| Control1::DISPLAY_ON | Control1::ROWS25 | Control1::from_bits_truncate(3));
        irq::set_rasters(&QUIET);
    }

    fn runs(&self) -> bool {
        true
    }

    /// One picture: the next letters and heights while the band shows, the drawing after it.
    fn run(&mut self) -> bool {
        let text: &[u8; 40] = LOOPED[self.first..self.first + 40].try_into().unwrap();
        fx::sample(&WAVE, self.phase.wrapping_sub(self.fine), 8, &mut self.heights);
        vic::wait_line(163);
        if let Some(d) = &mut self.dycp {
            d.draw(text, &self.heights);
        }
        vic::set_scroll_x(7 - self.fine);
        self.fine += 1;
        if self.fine == 8 {
            self.fine = 0;
            self.first = if self.first + 1 == MESSAGE.len() { 0 } else { self.first + 1 };
        }
        self.phase = self.phase.wrapping_add(3);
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

/// `text` from `column` of `row` on the screen at $0400, as screen codes of the set with small letters.
fn put(row: u16, column: u16, text: &str) {
    for (i, b) in text.bytes().enumerate() {
        let code = if b.is_ascii_lowercase() { b - 96 } else { b };
        mem::ram_write(0x0400 + 40 * row + column + i as u16, code);
    }
}

impl Part for End {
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
    let mut wave = Wave { dycp: None, heights: [0; 40], first: 0, fine: 0, phase: 0, dim: 0 };
    demo::run(
        &mut [
            demo::Step::new(&mut Bars, Until::Music(200)),
            demo::Step::new(&mut wave, Until::Music(1000)),
            demo::Step::new(&mut End, Until::Done),
        ],
        None,
    );
}
