+++
id = "first-program"
title = "Your first program"
sdk = "0.1"
minutes = 15
+++

A C64 program in Rust is a function that the C64 calls when it starts. Games and demos never let it end:
when it returns, the program is over and BASIC comes back with its `READY.` The SDK gives you `c64::main!` to name that function,
and modules for each part of the machine: `vic` for the video chip, `screen` for text, `sid` for sound.

## The whole program

This is all of it. **Open it as a project**, below, makes a project of it and starts it in VICE.

```rust program
#![no_std]
#![no_main]

use c64::prelude::*;

c64::main!(start);

fn start() {
    vic::BORDER.write(Color::LightBlue);
    vic::BACKGROUND0.write(Color::Blue);
    screen::clear();
    println!("Hello, C64!");
    loop {}
}
```

- `#![no_std]` and `#![no_main]`: there is no operating system under the program, so no standard library
  and no usual `main`.
- `c64::main!(start)` makes `start` the function that runs first.
- `loop {}` waits forever. Without it, `start` would return, BASIC would come back, and its `READY.`
  would appear under your text.

## Colours

The VIC knows 16 colours, numbered 0 to 15. The SDK names them: `Color::Black` is 0, `Color::White` 1,
`Color::Red` 2, and so on up to `Color::LightGray`, 15.

| Register | In the SDK | What it colours |
|---|---|---|
| $D020 | `vic::BORDER` | the frame around the screen |
| $D021 | `vic::BACKGROUND0` | the paper behind the text |

A register is a byte in the chip that the program writes like memory: `vic::BORDER.write(Color::Red)`
writes 2 to $D020, and the border is red from that moment on.

## Which part?

```quiz
ask = "choice"
question = "What does vic::BACKGROUND0.write(Color::Black) make black?"
choices = ["The frame around the screen", "The paper behind the text", "The letters"]
answer = 1
why = "BACKGROUND0 is $D021, the colour behind the text. The frame is the border, $D020; the letters have colours of their own, in the colour RAM."
```

## Where the text goes

`screen::clear()` empties the screen and puts the cursor at its top left corner. `println!` writes
there, as on a PC's terminal, and goes to the next row. `screen::move_to(column, row)` puts the cursor
somewhere else: the screen has 40 columns and 25 rows, both counted from 0.

```rust
    screen::move_to(0, 2);
```

## Your turn

Change the program so that

1. the border is red,
2. the background is black, and
3. `I can code` stands at the beginning of row 2, the third one.

Then choose **Build > Check Exercise**. The checker builds your program, runs it in a C64 that you don't
see, and looks at its memory one second after your program has started.

```exercise
hints = [
    "The border is vic::BORDER, the background vic::BACKGROUND0. Color::Red and Color::Black are their colours.",
    "screen::move_to(0, 2) before println! puts the text at the beginning of row 2.",
]
```
