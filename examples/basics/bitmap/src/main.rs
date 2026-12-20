//! A picture from the image editor: a sunset in multicolor, 160 x 200 dots, as a Koala Painter file in
//! the program.
//!
//! In bitmap mode the VIC draws 8000 bytes of dots instead of characters. In multicolor two bits make
//! a dot, and a block of 4 x 8 dots can have four of the 16 colours. README.md has the drawings.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here title.picture.ron.
// Open assets/title.picture.ron to paint in the image editor; the next build has the change.
mod assets;

c64::main!(start);

fn start() {
    // `PICTURE` is the picture as the image editor saved it, in the Koala Painter format: 8000 bytes of
    // dots, 1000 bytes of colours for the screen, 1000 for the colour RAM, and the background.
    //
    // `show()` sets the border to the picture's (black), copies the dots to $E000 (under the KERNAL),
    // the screen's colours to $C000 and the third colour of each block to the colour RAM at $D800,
    // sets the background ($D021), and switches the VIC to multicolor bitmap mode.
    assets::title::PICTURE.show();
    // Nothing more to do: the VIC draws the picture by itself, 50 times a second.
    loop {}
}
