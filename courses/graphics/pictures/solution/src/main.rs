//! A whole picture: the sunset from the image editor.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here title.picture.ron.
mod assets;

c64::main!(start);

fn start() {
    // Dots and colours to where the VIC finds them, and the VIC into the picture's mode.
    assets::title::PICTURE.show();
    loop {}
}
