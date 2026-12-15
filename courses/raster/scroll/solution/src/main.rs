//! A smooth scroller: only row 20 moves.
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

static TEXT: &str = "Rust on the Commodore 64: this line moves by one dot in each frame ...        ";

/// The scroller's row, and its first line: 51 + 8 * 20 = 211.
const ROW: u8 = 20;
const FIRST_LINE: u16 = 51 + ROW as u16 * 8;

/// Two lines above the row the fine scrolling becomes the scroller's, below it 0 again.
static LIST: Copper<2> = Copper::new([
    copper::scroll_x(FIRST_LINE - 2, 7),
    copper::scroll_x(FIRST_LINE + 10, 0),
]);

fn start() {
    screen::clear();
    screen::move_to(4, 4);
    screen::print("These rows should stand still.");
    let mut scroller = screen::Scroller::new(TEXT, ROW);
    LIST.start();
    loop {
        // Below the row: the change counts for the next frame.
        vic::wait_line(FIRST_LINE + 16);
        // 1 dot further; after 8 the characters move by one place.
        let fine = scroller.advance(1);
        LIST.set(0, copper::scroll_x(FIRST_LINE - 2, fine));
    }
}
