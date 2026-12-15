# Open borders

Balls in the border, where the C64 can't show anything: above the text, below it, from the left edge of
the picture to the right one.

![What it shows](picture.png)

## How it works

The border is no wall but a switch inside the VIC. At line 251 it compares: is the screen 25 rows high
(then the border begins here)? If the screen is 24 rows high at that moment, the VIC compared at line
247 already, missed it there too, and never switches the border on: it stays off for the rest of the
picture and above the text of the next one. The trick: switch to 24 rows between line 247 and 251, and
back to 25 rows later. That opens the border **above and below**.

The **sides** work the same, line by line: the VIC switches the side border on at the right edge of the
text, X 344 with 40 columns, X 335 with 38. Switched to 38 columns in the cycle between the two, it misses
both. So in each line of the lower
border the program switches to 38 columns and back, in the same cycle each time.

In the open border the VIC draws sprites and the background colour; in text mode also the bank's last
byte, `$3FFF`, as a pattern of black dots, which nobody sees on a black background. A sprite's Y has 8 bits, but a
European picture has 312 lines: a ball at Y 12 is drawn at line 13, in the upper border, and again at
line 269, in the lower one. Every ball is there twice.

## Timing

```text
line 241 ─── the interrupt; it gets ready
line 248 ─── at its end: 24 rows, so the VIC misses line 251
line 251 ┬── no border: from here sprites and the background colour
         │   each line: 38 columns in one exact cycle, 40 again → the sides stay open
line  47 ┴── (of the next picture) the side borders close; the text begins at 51
line 100 ─── the main program: the balls' places
```

## The code

```rust
// One entry does all of it, for the most lines there are.
static TABLE: [Raster; 1] = [fx::open_borders(fx::MOST_SIDE_LINES)];

irq::start_stable_timer();   // the side borders need the same cycle in every line
irq::set_rasters(&TABLE);

// The balls go straight into the VIC's registers: X 0 to 399, Y 0 to 255.
vic::set_sprite_pos(*sprite, x, y);
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| 24 rows at the right line | the SDK's assembly (`c64-fx`, `asm/borders.s`) | between line 247 and 251, every picture |
| 38 columns in each side line | the SDK's assembly | one exact cycle in each line; a cycle late and the border is back |
| the stable start | the SDK's assembly (`c64-irq`) | an interrupt starts up to 7 cycles late |
| where the balls are | Rust, once per picture | in the text's lines there is time |

The main program loses its time from line 241 to 252, and with side borders down to their last line,
line 47 of the next picture. That is the price of this effect.

## Try this

- `fx::open_borders(0)`: only above and below. The balls disappear at the sides, the processor has
  more time.
- A blue background: what does the VIC show in the open border then?
- Let the balls bounce off the edges of the picture instead of flying through.
