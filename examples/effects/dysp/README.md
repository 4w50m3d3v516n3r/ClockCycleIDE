# DYSP

"Different Y Sprite Positions": eight balls wave through the side borders, each at its own height, in a band of
160 lines without text.

![What it shows](picture.png)

**What you learn here:** how the side borders open in every line of a band; why that needs a band without rows
of text; how the SDK finds cycle 55 of a line whatever the sprites took from it; and how eight sprites follow
three waves as a snake.

## How it works

The side borders hide everything outside the screen's 320 dots, sprites too. They open if the program switches
from 40 to 38 columns in cycle 55 of a line: the VIC then misses the edge where it would close the border (see
[Open borders](../borders/README.md)). For sprites at any height that must happen in **every line** they cross.

![The whole picture with the band of open sides, the text rows above and below it, and the eight balls moving](pictures/band.svg)

Two things are in the way:

- **Bad lines.** Every 8 lines the VIC begins a row of text and stops the processor for 40 cycles: no write would
  land in cycle 55. So the band has no rows: in each line the vertical scrolling changes to a value that fits no
  line near it, the trick of [FLD](../fld/README.md).
- **The sprites' cycles.** Each sprite in a line takes 2 cycles of it, and which sprites are in a line changes with
  every picture. `fx::open_sides` measures instead of counting: it reads the CIA timer that runs with the beam and
  jumps into a slide of 2-cycle instructions, so that `dec $D016` begins in cycle 50 whatever the sprites took.

![One line of the band in cycles, without sprites and with all eight, and the vertical scrolling of eight lines](pictures/line.svg)

## Timing

```text
line  51 ─── rows 0 to 2 of text
line  75 ▓▓▓ the band, 160 lines: in each the scrolling ($D011) and 40 → 38 → 40 columns ($D016)
line 236 ─── rows 3 and 4 of text
line 240 ─── main program: the balls' places for the next picture
line 258 ─── vertical scrolling back to 3
```

The band takes all of the processor's time from line 62 (13 lines before it, for the interrupt to be on time) to
line 234. The main program has the rest: from line 235 to line 61 of the next picture.

## The program, piece by piece

```rust
static BALL: [[u8; 63]; 1] = [{
```

The ball, computed while compiling: a circle of 24 by 21 dots in multicolour (12 dots of double width), white at
the upper left (`01`, `$D025`), the sprite's own colour (`10`), grey at the lower right (`11`, `$D026`).

```rust
static LIST: Copper<2> = Copper::new([fx::open_sides(75, 160), copper::scroll_y(258, 3)]);
```

- `fx::open_sides(75, 160)`: the band from line 75, where row 3 would begin, 160 lines long, to line 234. A band
  should begin where a row begins (51, 59, ... with the scrolling at 3), and never in a row's second line.
- In the band the scrolling changes in each line, and it stays changed: `copper::scroll_y(258, 3)` puts it back
  below the screen, so that the next picture's rows begin at line 51 again.

```rust
static SIDE1: [u8; 256] = fx::sine(110, 106);
static SIDE2: [u8; 256] = fx::sine(64, 60);
static UP_DOWN: [u8; 256] = fx::sine(144, 69);
```

Three waves of 256 steps: `fx::sine(middle, amplitude)` goes from middle − amplitude to middle + amplitude. The
two to the side add up to X 8 to 340, the one up and down gives Y 75 to 213: the ball's 21 lines stay in the band.

```rust
unsafe { core::ptr::write_volatile(0x3FFF as *mut u8, 0) };
```

In the band the VIC shows the last byte of its memory, `$3FFF`, in every line: a 0 there leaves the band clean.

```rust
let shapes = Shapes::load(&BALL);
for (s, color) in Sprite::ALL.into_iter().zip(COLORS) {
    let mut ball = Actor::new(s, shapes, color);
    ball.set_multicolor(true);
    vic::show_sprite(s);
}
```

- `Shapes::load`: the shape where the VIC can see it.
- `Actor::new`: sprite `s` gets the shape and its colour; `set_multicolor(true)`, then `vic::show_sprite` switches
  it on. The places come from the loop, straight into the VIC's registers.

```rust
vic::wait_line(240);
for (k, s) in Sprite::ALL.into_iter().enumerate() {
    let k = k as u8;
    let x = SIDE1[t.wrapping_mul(2).wrapping_add(k * 20) as usize] as u16
        + SIDE2[t.wrapping_mul(3).wrapping_add(k * 28) as usize] as u16;
    let y = UP_DOWN[t.wrapping_mul(3).wrapping_add(k * 24) as usize];
    vic::set_sprite_pos(s, x, y);
}
t = t.wrapping_add(1);
```

- Below the band, at line 240: the band can't be disturbed now, and the new places are in before line 75.
- Picture `t`: the first side wave moves 2 steps a picture, the other two 3. Ball `k` is 20, 28 and 24 steps
  behind the one before it: they follow each other like a snake, though not exactly on one path.
- `wrapping_mul`, `wrapping_add`: a `u8` goes round at 256, as the tables do. After 256 pictures (5 seconds) all
  three waves are where they began.
- `X` can be more than 255: `set_sprite_pos` takes a `u16` and sets the ninth bit in `$D010`.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the band, line by line | the SDK's assembly (`c64-fx`, `asm/sides.s`) | a write in cycle 55 of every line, whatever the sprites take |
| the balls' places | Rust | once per picture, below the band |

After the example `dysp` of the SDK's `c64-fx`. More in the SDK: `docs/effects/dysp.md`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `fx::open_sides(line, lines)` | the band: sides open, no rows, in every line |
| `copper::scroll_y(line, value)` | the vertical scrolling back to 3 below the screen |
| `Copper::new`, `LIST.start()` | the raster table, checked while compiling; started with the timer the band reads |
| `fx::sine(middle, amplitude)` | a sine of 256 steps, made while compiling |
| `Shapes::load(&BALL)` | the shape where the VIC can see it |
| `Actor::new(sprite, shapes, color)`, `set_multicolor(true)` | a sprite with that shape and colour, in multicolour |
| `vic::show_sprite(s)` | switches a sprite on |
| `vic::SPRITE_MULTICOLOR0`, `vic::SPRITE_MULTICOLOR1` | `$D025` and `$D026`: the colours the balls share |
| `vic::SPRITE_PRIORITY` | `$D01B`: empty, the balls in front of the text |
| `vic::wait_line(line)` | waits until the beam reaches that line |
| `vic::set_sprite_pos(s, x, y)` | a sprite's place, X up to 511 |
| `screen::clear`, `screen::set_text_color`, `println!`, `print!` | the text in rows 0 to 4 |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Try this

- **A shorter band**: `fx::open_sides(75, 80)`, and watch the balls disappear at the sides below it, where the
  borders are closed again.
- **Taller balls**: Y-expanded, with `vic::SPRITE_EXPAND_Y`. The slide measures them too.
- **Other waves**: `SIDE1`, `SIDE2` and `UP_DOWN` are `fx::sine(middle, amplitude)`. Keep Y from 75 to 213.
- **A tighter snake**: `k * 10` instead of `k * 20`.
