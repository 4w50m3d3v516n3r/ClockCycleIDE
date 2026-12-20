//! FLI: a picture with colours of its own in every line. Normally the VIC reads a block's colours once
//! in 8 lines; tricked in every line, it reads them 8 times, and each block of 4 x 8 dots can have
//! other colours in each of its lines.
//!
//! README.md has the drawings: a field of this picture with its 8 screens, and the trick line by line.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here sunset.picture.ron, made from a photo in
// the image editor with the mode FLI. It becomes an FLI Graph file of 17,474 bytes in the program: a
// background for each line, the colour RAM, 8 screens and the dots.
mod assets;

// The picture needs all of $C000 to $FFFF: 8 screens of colours and the dots. The program's stack begins
// below it.
c64::main!(start, stack_top = 0xC000);

fn start() {
    // Copies the picture to where the VIC sees it and starts the raster interrupt that tricks the VIC in
    // each of the picture's 200 lines. The copy takes about 22 pictures, with the screen off; then the
    // interrupt takes lines 43 to 250 of every picture, two thirds of the processor's time.
    assets::sunset::PICTURE.show();
    // Nothing else to do: the interrupt does all of it. A program with more to do could do it here.
    loop {}
}
