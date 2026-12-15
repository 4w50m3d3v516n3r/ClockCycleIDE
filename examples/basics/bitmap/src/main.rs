//! A picture from the image editor: a sunset in multicolor, 160 x 200 dots, as a Koala Painter file in
//! the program.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here title.picture.ron.
mod assets;

c64::main!(start);

fn start() {
    // Dots to $E000, colours to $C000 and the colour RAM, and the VIC into bitmap mode.
    assets::title::PICTURE.show();
    loop {}
}
