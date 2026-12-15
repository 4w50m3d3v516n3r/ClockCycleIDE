//! A map from the map editor: first one screen of it, then the whole map scrolls by, smoothly, to the
//! right and back.
#![no_std]
#![no_main]

// The IDE writes src/assets.rs from the files in assets/: here world.tiles.ron.
mod assets;

use assets::world::MEADOW;

c64::main!(start);

fn start() {
    // The top left corner of the map in the top left corner of the screen.
    let mut view = MEADOW.show(0, 0);
    // Two seconds still: scroll_to waits for the next picture, 50 of them in a second.
    for _ in 0..100 {
        view.scroll_to(0, 0);
    }
    // Then to the right and back, one dot per picture. The map is 1600 dots wide, the screen 320.
    let end = MEADOW.width() - 320;
    let (mut x, mut forward) = (0u16, true);
    loop {
        if forward {
            x += 1;
            forward = x < end;
        } else {
            x -= 1;
            forward = x == 0;
        }
        view.scroll_to(x, 0);
    }
}
