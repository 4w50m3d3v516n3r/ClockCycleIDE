+++
id = "frames"
title = "Fifty times a second"
sdk = "0.1"
requires = ["screen-memory"]
minutes = 20
+++

The VIC draws a new picture 50 times a second on a European C64 (PAL), 60 times on an American one.
Games and demos keep time with these pictures, the *frames*: a game's main loop does one step for each
frame, so everything moves at the same speed on every C64.

## Waiting for the next frame

`vic::wait_frames(n)` waits until the VIC has begun `n` new pictures. This program changes the border's
colour in every frame. Open it as a project and watch: the border flickers through all 16 colours, more than three times a
second.

```rust program
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

fn start() {
    let mut color = 0u8;
    loop {
        vic::wait_frames(1);
        color = (color + 1) % 16;
        vic::BORDER.write(Color::from_nibble(color));
    }
}
```

`Color::from_nibble(n)` gives the colour with the number `n`, 0 to 15. `% 16` makes 16 into 0 again.

## Spot the bug

This loop should give the border another colour every second, but it shows one colour and never another.

```quiz
ask = "line"
question = "Which line has the bug?"
code = """
let mut color = 0u8;
loop {
    vic::wait_frames(50);
    let color = color + 1;
    vic::BORDER.write(Color::from_nibble(color % 16));
}"""
answer = 4
why = "`let color = ...` makes a new variable inside the loop, which is gone at the loop's end: the outer color stays 0, so the new one is always 1. Without `let`, `color = color + 1;` changes the outer one."
```

## Your turn

The program changes the border's colour in every frame. Make it change **once a second**, and only
then. The background stays black.

```exercise
hints = [
    "A second has 50 frames.",
    "vic::wait_frames(50) waits for a second; nothing else in the loop needs to change.",
]
```
