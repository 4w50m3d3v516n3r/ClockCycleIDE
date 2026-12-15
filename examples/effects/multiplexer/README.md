# Sprite multiplexer

24 balls in two rings, on the VIC's 8 sprites: the classic trick of action games.

![What it shows](picture.png)

## How it works

The VIC draws a sprite on the 21 lines below its Y. Then it is done with it, and if somebody changes the
sprite's Y to a place further down, and its X, colour and shape, the VIC draws it once more there. A
**multiplexer** does that all the time: it sorts the balls from top to bottom, gives the first 8 to the 8
sprites, and each next ball to the sprite that has just finished the ball 8 places above it, with
interrupts at the right lines.

That works as long as no more than 8 balls share a line, and as long as a sprite is free early enough:
writing the next ball into it takes two or three lines. `show()` plans each picture that way and leaves out
a ball that would come too late; it is gone for that picture. Where too many meet, the lowest ones
flicker. In the picture, look at the ring's left and right side, where the balls lie above each other.

## Timing

```text
line   8 ─── the multiplexer: the first 8 balls into the 8 sprites
         ─── interrupts down the screen: each time a sprite is done, the next ball takes it
             (with 8 sprites in a line the processor keeps about 44 of its 63 cycles)
line 256 ─── the multiplexer's last line
         ─── main program: new places, and show() sorts them for the next picture
```

## The code

```rust
static TABLE: [Raster; 1] = [fx::multiplexer(256)];

let shapes = BALL.load().shapes();        // first: it can move the screen
let mut sprites = fx::Multiplexer::new();
sprites.set_shape(n, shapes, 0);
sprites.set_color(n, COLORS[n as usize % 8]);

sprites.move_to(n as u8, x, y);           // for each of the 24
sprites.show();                           // sorted, for the next picture
```

The circle comes from a table of sines, and its radius from shifts: `(cos * 5) >> 2` is cos × 1.25.
The 6502 has no division; a `/ 4` on a signed number becomes a loop of hundreds of cycles.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| a sprite's new place before the VIC needs it | the SDK's assembly (`c64-fx`, `asm/mux.s`) | the VIC finishes a sprite at a line; a few lines late and it is drawn twice or not at all |
| sorting 24 balls | the SDK, in `show()` | once per picture |
| where the balls go | Rust | once per picture |

## Try this

- 32 balls: `fx::MULTIPLEXED` is the most.
- Let both rings turn the same way: do they flicker less?
- Give each ball another shape from the sprite editor.
