+++
id = "first-sprite"
title = "Your first sprite"
sdk = "0.1"
requires = ["first-program"]
minutes = 20
+++

A sprite is a small picture, 24 dots wide and 21 high, that the VIC draws over everything else, at any
dot of the screen. There are eight of them, numbered 0 to 7. Games use them for everything that moves:
the player, the enemies, the shots.

## From the sprite editor to the program

Draw sprites in the IDE's sprite editor: they are saved in a file in `assets/`, here `game.sprites.ron`
with a bird, a ball and a bang. The IDE writes `src/assets.rs` from it, with a name for each, so the
program says:

```rust
mod assets;

use assets::game::{BALL, BIRD};
```

`BIRD.load()` puts the bird's shapes into memory, and `.figure(Sprite::S1)` makes sprite 1 show them.
`show_at(x, y)` puts the figure there and makes it visible:

```rust
    let mut bird = BIRD.load().figure(Sprite::S1);
    bird.show_at(40, 30);
```

## Two ways to count

The SDK counts like the screen: 0, 0 is the top left corner of the 320 × 200 dots where text can be.
The VIC counts from further out, where the border begins: for it the screen starts at X 24 and Y 50. So
`show_at(40, 30)` writes 64 into sprite 1's X register, $D002, and 80 into its Y register, $D003.

```quiz
ask = "value"
question = "A figure of sprite 0 is shown with show_at(10, 0). What does the VIC's X register for sprite 0, $D000, hold?"
code = "figure.show_at(10, 0)"
answer = 34
why = "The screen begins at X 24 for the VIC: 10 + 24 = 34."
```

## Your turn

The bird is sprite 1. Add the **ball as sprite 0**, at **100, 80** on the screen. The bird stays where it is.

```exercise
hints = [
    "BALL.load().figure(Sprite::S0) makes the figure; don't forget BALL in the line use assets::game::{...}.",
    "show_at(100, 80) puts it there. The checker reads the VIC's registers: X 124 and Y 130.",
]
```
