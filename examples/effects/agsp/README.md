# AGSP: any given screen position

A world of 64 × 64 characters, four times the screen, glides by in every direction, smoothly, and the screen is
never copied. Only the characters that come in at the edges are written.

![What it shows](picture.png)

**What you learn here:** how three tricks of the VIC (a gap, line crunch and VSP) let the screen begin at any of its
1,024 characters; why the gap is as long as the crunch is short; how a world larger than the screen scrolls by
writing only its edges; and where to write them so that no picture shows them half done.

## How it works

`fx::agsp` lets the screen begin at any of its 1,024 characters: a step to the side moves the beginning by 1, a step
of a row by 40. It combines three tricks of the VIC in a black band above the first row:

1. **A gap** ([FLD](../fld/README.md)): lines in which no row begins.
2. **Line crunch**: `start / 40` lines, each of which moves the screen's beginning by a whole row.
3. **[VSP](../vsp/README.md)**: one line that moves it by the rest, `start % 40` characters.

The gap is as long as the crunch is short, so the first row always begins at the same line, whatever `start` is.
The fine scrolling moves the rest by dots: `$D016` sideways, `fx::agsp`'s second argument up and down. 38 columns
and 24 rows hide the edges that are being written.

![The band of lines 46 to 78 for the starts 0, 517 and 1000, and the 1,024 bytes the rows show for start 517](pictures/lines.svg)

> [!WARNING]
> **On some C64s VSP corrupts memory**: bytes at `$xx07`, `$xx0F`, ... can change. A demo takes that risk; a game
> that must keep its data protects them. With `start % 40` = 0 no VSP happens. VICE shows the fault only with
> `-VICIIvspbug`.

## Timing

```text
line  34 ─── the interrupt: the routine prepares its values
line  48 ░░░ the gap: no row begins
         ░░░ line crunch: start / 40 lines, a row each
         ░░░ VSP: one line, start % 40 characters
line  75 ▓▓▓ the first row (plus fine), 22 rows of the world
line 250 ─── main program: the new start and scrolling, then the characters that come in
```

From line 34 to the first row the processor is the routine's; the rest of the picture is the main program's.
On PAL that leaves 855 thousandths of what an ordinary text screen leaves.

![The world of rooms with the screen moving over it, and where the characters of a step are written](pictures/world.svg)

## The program, piece by piece

```rust
static mut WORLD: [u8; SIZE * SIZE] = [0; SIZE * SIZE];
static mut PAINT: [u8; SIZE * SIZE] = [0; SIZE * SIZE];
```

The world: 64 × 64 screen codes, and a colour for each place, 4 KB each.

```rust
let room = (x / 16 + y / 8 * 3) % 8;
let (code, color) = if x % 16 == 0 || y % 8 == 0 {
    (0xA0, ROOMS[room]) // a wall: a reversed space, all colour
} else if x % 4 == 2 && y % 4 == 2 {
    (0x51, Color::White) // a ball
} else if (x + y) % 4 == 0 {
    (0x2E, ROOMS[room]) // a dot on the floor
} else {
    (0x20, Color::Black)
};
```

`build` makes rooms of 16 × 8 characters: walls on every 16th column and every 8th row, a ball every 4 places, dots
on the floor between. `* 3` makes neighbouring rooms differ in colour.

```rust
fn put_row(at: u16, x: u16, y: u16, n: u16) {
```

Copies `n` places of the world's row `y`, from column `x` on, into the screen from its character `at` on, and the
colours alike. The screen wraps at 1,024 and the world at 64: the copy goes in pieces that wrap neither, about 30
cycles a place.

```rust
fn put_column(at: u16, x: u16, y: u16) {
```

One place in each of the 22 rows: 40 further on the screen, 64 further in the world. Adding instead of multiplying.

```rust
static HILL: [u8; 512] = {
```

`HILL[x] = x × (512 − x) × 15 / 4,096`: a parabola from 0 to 240 and back, made while compiling. Two of them, one
upside down, make `wave`, a sine of sorts from −240 to 240 for an angle of 0 to 1,023. A table, because the
multiplication in 32 bits took 1,000 cycles each time.

```rust
fn camera(t: u16) -> (u16, u16) {
    let x = 256 + wave(t);
    let y = 256 + wave(t.wrapping_mul(2).wrapping_add(256));
    (x as u16 & 511, y as u16 & 511)
}
```

Where the screen's top left corner is in picture `t`, in pixels of the 512 × 512 world. Up and down goes twice as
fast as sideways and a quarter further on: the camera goes there and back along a bow, round in 1,024 pictures.
At most 4 pixels a picture: one character is the most the loop can follow.

```rust
VideoLayout::text(0x0400, 0x1000).apply();
vic::CONTROL2.modify(|c| c - vic::Control2::COLS40);
irq::modify_control1(|c| c - vic::Control1::ROWS25);
```

- The screen at `$0400` and the character ROM with graphics: the ball is among them.
- 38 columns and 24 rows: they hide the edges where the new characters come in. `irq::modify_control1`, not
  `vic::CONTROL1`: `$D011` also holds a bit of the raster interrupt's line.

```rust
let (right, left) = match (cx / 8).wrapping_sub(x) & 63 {
    0 => (false, false),
    1 => (true, false),
    63 => (false, true),
    _ => unreachable!("the camera moves one character at most"),
};
```

How the corner's character moved since the last picture: 0, 1 to the right, or 63, which is −1 in a world of 64.
The same up and down.

```rust
if right {
    (at, x) = ((at + 1) & 1023, (x + 1) & 63);
} else if left {
    (at, x) = (at.wrapping_sub(1) & 1023, x.wrapping_sub(1) & 63);
}
```

A step to the side: the screen's beginning moves by 1, the world's column by 1. A step of a row: 40 and 1.

```rust
let cols = if right { COLS - 1 } else { COLS };
if left {
    put_column(at, x, y);
}
if down {
    put_row(at + 40 * (ROWS - 1), x, y + ROWS - 1, cols);
} else if up {
    put_row(at, x, y, cols);
}
```

The new characters, written while this picture still runs: a new left column lies in this picture's column 39,
which 38 columns hide; a new row lies in the 144 characters below the 22 rows. A new right column lies in this
picture's column 0, of which 38 columns still show 1 to 8 pixels: it waits.

```rust
let entry = fx::agsp(at, 7 - (cy & 7) as u8);
vic::wait_line(250);
LIST.set(0, entry);
vic::set_scroll_x(7 - (cx & 7) as u8);
if right {
    put_column(at + COLS - 1, x + COLS - 1, y);
}
```

- The entry is built before the wait: `LIST.set` then takes about 600 cycles.
- At line 250: the start, the fine scrolling down (`7 − cy & 7`, in the entry) and the one sideways change
  together. Changed in a picture, they would show it torn.
- Then the new right column, now column 39 of the screen, hidden.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| gap, crunch and VSP | the SDK's assembly (`c64-fx`, `asm/agsp.s`) | writes at exact cycles in each line of the band |
| the characters that come in | Rust | 22 or 40 places a step, about 30 cycles each |
| where the camera is | Rust, with a table for the wave | once per picture |

After the example `wander` of the SDK's `c64-fx`. More in the SDK: `docs/effects/agsp.md` and `docs/effects/vsp.md`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `fx::agsp(start, fine)` | the raster entry: the screen begins at character `start`, the first row `fine` lines lower |
| `Copper::new`, `LIST.start()`, `LIST.set(index, entry)` | the raster table: checked while compiling, started, changed |
| `VideoLayout::text(screen, set).apply()` | the screen and the characters |
| `vic::CONTROL2`, `Control2::COLS40` | 38 columns |
| `irq::modify_control1`, `Control1::ROWS25` | 24 rows, without disturbing the raster interrupt |
| `vic::set_scroll_x(dots)` | the fine scrolling sideways |
| `vic::wait_line(line)` | waits until the beam reaches that line |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$0400`–`$07FF` | the screen: all 1,024 bytes, not only 1,000 |
| `$D800`–`$DBFF` | the colour RAM: 1,024 places, read with the same counter |
| in the program | `WORLD` and `PAINT`, 4 KB each |

## Try this

- **Your own world**: `build()` fills `WORLD` with characters and `PAINT` with colours.
- **A faster camera**: at most one character a picture, or the edges can't follow.
- **A camera that you steer** with the joystick: `joystick::port2()`, as in
  [Keyboard and joystick](../../basics/input/README.md); 4 pixels a picture at most.
