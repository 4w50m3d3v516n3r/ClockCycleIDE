# Open borders

Sprites where the C64 can't show any: eight balls fly through the border above and below the text,
from the left edge of the picture to the right one.

![What it shows](picture.png)

**What you learn here:** that the border is a switch inside the VIC, not a wall; how a register changed
at the right line keeps it off above and below; how one changed in the right cycle of each line keeps it
off at the sides; why a sprite can be seen twice in one picture; and what the stable timer is for.

## How it works

The border is no wall but a switch inside the VIC. At line 251 it compares: is the screen 25 rows high
(then the border begins here)? If the screen is 24 rows high at that moment, the VIC compared at line
247 already, missed it there too, and never switches the border on: it stays off for the rest of the
picture and above the text of the next one. The trick: switch to 24 rows between line 247 and 251, and
back to 25 rows later. That opens the border **above and below**.

The **sides** work the same, line by line: the VIC switches the side border on at the right edge of the
text, X 344 with 40 columns, X 335 with 38. Switched to 38 columns in the cycle between the two, it misses
both. So in each line of the lower border the program switches to 38 columns and back, in the same cycle
each time.

![The two switches: lines 245 to 253 with 25 and 24 rows, and the end of a line with 40 and 38 columns](pictures/tricks.svg)

In the open border the VIC draws sprites and the background colour; in text mode also the bank's last
byte, `$3FFF`, as a pattern of black dots, which nobody sees on a black background. A sprite's Y has 8
bits, but a European picture has 312 lines: a ball at Y 12 is drawn at line 13, in the upper border, and
again at line 269, in the lower one. Every ball is there twice.

![The whole picture: the open border in black, what is left of the side borders in blue, the balls above and below](pictures/opened.svg)

## Timing

```text
line 241 ─── the interrupt; it gets ready
line 248 ─── at its end: 24 rows, so the VIC misses line 251
line 251 ┬── no border: from here sprites and the background colour
         │   each line: 38 columns in one exact cycle, 40 again → the sides stay open
line  47 ┴── (of the next picture) the side borders close; the text begins at 51
line 100 ─── the main program: the balls' places
```

## The program, piece by piece

```rust
static TABLE: [Raster; 1] = [fx::open_borders(fx::MOST_SIDE_LINES)];
```

One entry does all of it: above and below, and the sides for `MOST_SIDE_LINES` (109) lines, from line 251
to line 47 of the next picture. `fx::open_borders(0)` opens only above and below.

```rust
static BOB: [u8; 64] = {
    let mut t = [0; 64];
    let quarter: [u8; 16] = [0, 1, 2, 3, 5, 6, 7, 8, 8, 9, 10, 10, 11, 11, 12, 12];
    let mut i = 0;
    while i < 16 {
        t[i] = 12 + quarter[i];
        t[31 - i] = 12 + quarter[i];
        t[32 + i] = 12 - quarter[i];
        t[63 - i] = 12 - quarter[i];
        i += 1;
    }
    t
};
```

- The balls' Y in 64 pictures: 12 up to 24, back, down to 0 and back, as a sine.
- `quarter` is a quarter of the sine; the four lines in the loop put it in its four places: rising,
  falling (mirrored), and the same below 12.
- A `static` with `{ … }` is computed while the program is compiled. Such code may use `while`, not `for`.

```rust
let balls = BALL.load();
for (sprite, color) in SPRITES.iter().zip(COLORS) {
    let mut ball = balls.figure(*sprite);
    ball.actor().set_color(color);
    ball.show_at(0, 0);
}
```

- `BALL.load()`: the shape from `assets/balls.sprites.ron` into the VIC's memory, once.
- `balls.figure(sprite)`: one of the 8 sprites with that shape; `set_color` gives it its colour.
- `show_at(0, 0)` switches it on. The real places come in the loop, straight into the VIC's registers: a
  figure's place stops at the edge of the screen, and these balls must go beyond it.

```rust
irq::start_stable_timer();
irq::set_rasters(&TABLE);
```

- `start_stable_timer`: a timer that tells the interrupt how late it came, so that it can wait for the
  exact cycle. The side borders need the same cycle in every line.
- `set_rasters`: the table runs from now on, in every picture.

```rust
let mut time = 0u16;
loop {
    vic::wait_line(100);
    time = (time + 1) % 1600;
    for (k, sprite) in SPRITES.iter().enumerate() {
        let x = (time * 2 + k as u16 * 50) % 400;
        let y = BOB[(time as usize + k * 8) % 64];
        vic::set_sprite_pos(*sprite, x, y);
    }
}
```

- `wait_line(100)`: in the text's lines, far from the border's work.
- `time` counts 0 to 1599 and again: X repeats after 200 pictures, Y after 64, both after 1600.
  (Counting on forever would go wrong: on the C64 `time * 2` would pass 65535 after 11 minutes and stop
  the program.)
- `x`: 2 dots per picture, each ball 50 dots behind the one before; `% 400` brings it back to the left.
  X 0 to 399 is the whole width of the picture; the text is X 24 to 343.
- `y`: from `BOB`, each ball 8 steps further, so they don't bob together.
- `vic::set_sprite_pos`: straight into the VIC's registers, without the screen's limits.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| 24 rows at the right line | the SDK's assembly (`c64-fx`, `asm/borders.s`) | between line 247 and 251, every picture |
| 38 columns in each side line | the SDK's assembly | one exact cycle in each line; a cycle late and the border is back |
| the stable start | the SDK's assembly (`c64-irq`) | an interrupt starts up to 7 cycles late |
| where the balls are | Rust, once per picture | in the text's lines there is time |

The main program loses its time from line 241 to 252, and with side borders down to their last line,
line 47 of the next picture. That is the price of this effect.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `fx::open_borders(side_lines)` | an entry of the raster table: the borders opened, the sides for so many lines |
| `fx::MOST_SIDE_LINES` | 109: the most lines the sides can stay open |
| `irq::start_stable_timer` | lets raster code start in an exact cycle |
| `irq::set_rasters(&table)` | runs a table of raster entries in every picture |
| `BALL.load()`, `figure`, `actor().set_color`, `show_at` | the sprites from `assets/`, see the example *sprites* |
| `vic::set_sprite_pos(sprite, x, y)` | a sprite's place, straight into the VIC: X 0 to 511, Y 0 to 255 |
| `vic::wait_line` | waits until the VIC draws a certain line |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$D011` bit 3 | 25 rows (1) or 24 (0) |
| `$D016` bit 3 | 40 columns (1) or 38 (0) |
| `$D000`–`$D010` | the sprites' places; `$D010` holds bit 8 of each X |
| `$3FFF` | the VIC shows this byte in the open border, as a pattern of black dots |

## Try this

- **Only above and below**: `fx::open_borders(0)`. The balls disappear at the sides, the processor has more
  time.
- **A blue background**: what does the VIC show in the open border then?
- **Bouncing**: let the balls bounce off the edges of the picture instead of flying through.
- **A bigger bob**: a `BOB` that goes from 0 to 40: where do the balls disappear behind the text?
