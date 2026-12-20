# Sprite multiplexer

24 balls in two rings, on the VIC's 8 sprites: the classic trick of action games.

![What it shows](picture.png)

**What you learn here:** how one of the VIC's sprites can be drawn several times in a picture, how the SDK's
multiplexer shares 8 sprites among up to 32 balls, why balls flicker when too many meet, and how a circle
comes from a table of 64 numbers and two shifts.

## How it works

The VIC draws a sprite on the 21 lines below its Y. Then it is done with it, and if somebody changes the
sprite's Y to a place further down, and its X, colour and shape, the VIC draws it once more there. A
**multiplexer** does that all the time: it sorts the balls from top to bottom, gives the first 8 to the 8
sprites, and each next ball to the sprite that has just finished the ball 8 places above it, with
interrupts at the right lines.

![The balls of one picture, each with the VIC's sprite that draws it, and the lines each sprite draws](pictures/lanes.svg)

That works as long as no more than 8 balls share a line, and as long as a sprite is free early enough:
writing the next ball into it takes two or three lines. `show()` plans each picture that way and leaves out
a ball that would come too late; it is gone for that picture. Where too many meet, the lowest ones
flicker. In these two rings at most 6 balls share a line, and every write comes in time: all 24 are there
in every picture. Try 32 balls below to see the other case.

## Timing

```text
line   8 ─── the multiplexer: the first 8 balls into the 8 sprites (from line 14)
         ─── interrupts down the screen: each time a sprite is done, the next ball takes it
             (with 8 sprites in a line the processor keeps about 44 of its 63 cycles)
line 256 ─── the multiplexer's last line
         ─── main program: new places, and show() sorts them for the next picture
```

## The circles

![The table of 64 sines, the two rings on the screen, and their sizes from shifts](pictures/circle.svg)

The circle comes from a table of sines, and its radius from shifts: `(cos * 5) >> 2` is cos × 1.25.
The 6502 has no division; a `/ 4` on a signed number becomes a loop of hundreds of cycles.

## The program, piece by piece

```rust
static TABLE: [Raster; 1] = [fx::multiplexer(256)];
```

The multiplexer's entry in the raster table. Its interrupt comes at line 8 and writes the first 8 balls; then
it asks for more interrupts of its own, down to line 256, the lower border.

```rust
static SINE: [i8; 64] = {
    let quarter: [i8; 17] = [0, 6, 12, 18, 24, 30, 35, 40, 45, 49, 53, 56, 59, 61, 62, 63, 64];
    let mut t = [0; 64];
    let mut i = 0;
    while i < 16 {
        t[i] = quarter[i];
        t[16 + i] = quarter[16 - i];
        t[32 + i] = -quarter[i];
        t[48 + i] = -quarter[16 - i];
        i += 1;
    }
    t
};
```

- 64 steps make a circle; the sine of step `a` is `SINE[a]`, -64 to 64.
- `quarter` goes from 0 up to 64, a quarter circle. The loop puts it in four places: rising, falling
  (mirrored), and the same two below 0.
- Computed while the program is compiled, so the C64 only reads it.

```rust
fn sin(a: usize) -> i16 {
    SINE[a % 64] as i16
}

fn cos(a: usize) -> i16 {
    SINE[(a + 16) % 64] as i16
}
```

`% 64` lets the angle go round and round; the cosine is the sine a quarter, 16 steps, further.

```rust
let shapes = BALL.load().shapes();
let mut sprites = fx::Multiplexer::new();
for n in 0..BALLS {
    sprites.set_shape(n, shapes, 0);
    sprites.set_color(n, COLORS[n as usize % 8]);
}
```

- The shapes first: loading them can move the text screen, and the multiplexer must know where it is (it
  writes the shape numbers at the screen's end).
- `Multiplexer::new()`: 32 sprites of its own, all hidden. Ours get the ball's shape 0 and a colour.

```rust
let mut time = 0usize;
loop {
    vic::wait_frames(1);
    time = (time + 1) % 64;
    for n in 0..BALLS as usize {
        let (angle, shift) = if n < 16 { (time + n * 4, 2) } else { (128 - time % 64 + n * 8, 3) };
        let x = 148 + ((cos(angle) * 5) >> shift);
        let y = 90 + ((sin(angle) * 4) >> shift);
        sprites.move_to(n as u8, x, y);
    }
    sprites.show();
}
```

- `time` counts 0 to 63 and again: the rings use it only as a step of the circle. (Counting on forever would
  go wrong: on the C64 a `usize` has 16 bits, and after 22 minutes `time + 1` would stop the program.)
- The outer 16 balls are 4 steps apart, 64 in all: one circle, turning with `time`. The inner 8 are 8 apart and
  turn the other way, `- time`; `128` keeps the number above 0, as a `usize` must be.
- `>> 2` divides by 4: 80 dots across and 64 lines down. `>> 3` divides by 8: the inner ring is half as big.
- `(148, 90)`: the rings' middle. A ball's middle is 12 dots right and 10 down from its place, so the balls
  circle around (160, 100), the middle of the screen.
- `move_to` only notes the place; `show()` sorts all of them and plans the next picture.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| a sprite's new place before the VIC needs it | the SDK's assembly (`c64-fx`, `asm/mux.s`) | the VIC finishes a sprite at a line; a few lines late and it is drawn twice or not at all |
| sorting 24 balls | the SDK, in `show()` | once per picture |
| where the balls go | Rust | once per picture |

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `fx::multiplexer(end)` | the entry of the raster table that writes the sprites, down to line `end` |
| `fx::Multiplexer::new()` | 32 sprites of its own, all hidden |
| `set_shape(n, shapes, frame)`, `set_color(n, color)` | a sprite's shape and colour |
| `move_to(n, x, y)` | a sprite's place, from the screen's upper left corner |
| `show()` | sorts, plans the next picture, returns how many it shows |
| `BALL.load().shapes()` | the shape from `assets/balls.sprites.ron` |
| `irq::start_stable_timer`, `irq::set_rasters` | the raster table with exact timing |
| `vic::wait_frames(1)` | waits for the next picture |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$D000`–`$D010` | the 8 sprites' places, written again and again during the picture |
| `$D027`–`$D02E` | their colours |
| screen + `$3F8` | their shape numbers, the last 8 bytes of the screen's 1 KB (wherever loading the shapes put it) |

## Try this

- **32 balls**: `BALLS = 32`, and the inner ring 16 balls 4 steps apart (`n * 4`). Now up to 9 balls share a
  line, and some flicker. Print what `show()` returns.
- **Both rings the same way**: `time + n * 8` for the inner one.
- **Another shape** for each ball from the sprite editor: add frames to `balls.sprites.ron` and give
  `set_shape` another frame.
- **A flatter ring**: `(sin(angle) * 2) >> shift`: more balls share lines. When does the first one flicker?
