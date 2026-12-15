//! FLI: a picture with colours of its own in every line. Normally the VIC reads a block's colours once
//! in 8 lines; tricked in every line, it reads them 8 times, and each block of 4 x 8 dots can have
//! other colours in each of its lines.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here sunset.picture.ron, made from a photo in
// the image editor with the mode FLI.
mod assets;

// The picture needs all of $C000 to $FFFF: 8 screens of colours and the dots. The program's stack begins
// below it.
c64::main!(start, stack_top = 0xC000);

fn start() {
    // Copies the picture to where the VIC sees it and starts the raster interrupt that tricks the VIC in
    // each of the picture's 200 lines.
    assets::sunset::PICTURE.show();
    loop {}
}
