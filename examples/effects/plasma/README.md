# Plasma

Fire that flows over the whole screen, 50 pictures a second (60 on NTSC): hills and valleys of three waves, in
shades from black through red and orange to yellow.

![What it shows](picture.png)

**What you learn here:** how a sum of three waves makes clouds; how a character set of shades turns numbers into
colours; why a routine without loops is a third faster; and how starting below the screen keeps a picture from
showing half of two.

## How it works

Every cell gets a value, `xs[column + shifts[row]] + ys[row] + cycle`, and the value is the cell's character. The
character set has 256 shades, made at the start from the colours of multicolour mode (black, red, orange, yellow)
and a 4 × 4 dither: a shade between two colours shows some dots of the next.

![One picture of the program: its 1,000 cells, the waves above and beside them, one cell worked out, and the 49 shades](pictures/sum.svg)

- `xs`: 56 values along the line, every fifth step of a sine.
- `ys`: a value for each row, every seventh step. Alone, it would make every row the same line, lighter or darker.
- `shifts`: where each row starts reading in `xs`, 0 to 16. Rows that slide against each other bend the plasma:
  clouds, not a woven cloth.
- `cycle`: added to everything, so the colours run through the plasma.

A loop over 1,000 cells would spend 7 cycles of each on its counters. `fx::Plasma` writes a routine without loops
instead, one piece for each cell with its addresses built in: 11 cycles a cell, 11,500 cycles for the screen. The
routine and its tables are under the BASIC ROM, which the program switches off.

## Timing

```text
line 251 ─── below the screen: write all 1,000 cells, about 12,000 cycles
          ░░░ then the next picture's waves with fx::sample, about 3,000 cycles
line  51 ▓▓▓ the VIC shows the screen: each row was written after it showed it last
```

Started below the screen, the routine writes each row after the VIC has shown it in this picture and before it
shows it in the next: no picture shows half of two.

![The code the SDK writes for a row and a cell, and a chart of the routine writing the rows ahead of the beam](pictures/race.svg)

The whole loop takes at most 15,200 cycles of a PAL picture's 19,656: 50 pictures a second, and 60 on NTSC (17,095
cycles a picture).

## The program, piece by piece

```rust
c64::main!(start);
mem::prepare!(mem::Config::Io);
```

`Config::Io`: the BASIC and KERNAL ROMs off. The routine and its tables go to `$9000` to `$B2AD`: from `$A000` on,
where the BASIC ROM was.

```rust
const SCREEN: u16 = 0x8400;
const CHARSET: u16 = 0x8800;
const AREA: mem::Region = mem::Region { start: 0x9000, len: 0x2400 };
```

- The screen and the character set in the VIC's bank `$8000` to `$BFFF`.
- `AREA`: 9 KB at a multiple of 256. The plasma needs 8,877 bytes of it: 576 for the tables, 12 a row and 8 a cell
  of code (`fx::Plasma::needs`).

```rust
static WAVE: [u8; 256] = fx::sine(64, 63);
static BEND: [u8; 256] = fx::sine(8, 8);
```

`WAVE` goes from 1 to 127: `xs` + `ys` stays below 256, and the cycle pushes it round. `BEND` goes from 0 to 16: the
shifts.

```rust
const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

fn shade(level: u8, row: usize) -> u8 {
    let (colour, step) = (level / 16, level % 16);
    let mut byte = 0;
    for x in 0..4 {
        byte = byte << 2 | if BAYER[row][x] < step { colour + 1 } else { colour };
    }
    byte
}
```

- A byte of a multicolour character is 4 dots of 2 bits: `00` black, `01` red, `10` orange, `11` yellow.
- Shade `level` 0 to 48: `colour = level / 16`, and `step = level % 16` dots of the 16 in a 4 × 4 square already
  show the next colour. `BAYER` says which dots come first, spread evenly.

```rust
for v in 0..256u16 {
    let up = if v < 128 { v } else { 255 - v };
    let level = (up * 49 / 128) as usize;
    for row in 0..8 {
        mem::ram_write(CHARSET + 8 * v + row, rows[level][row as usize & 3]);
    }
}
```

Character `v` gets shade `up × 49 / 128`: lighter up to 127, darker again to 255. So value 255 and value 0 look
alike, and the waves wrap at 256 without a seam. Each character repeats its 4 rows of dither twice.

```rust
vic::BACKGROUND1.write(Color::Red);
vic::BACKGROUND2.write(Color::Orange);
mem::fill(0xD800, 1000, 8 | Color::Yellow as u8);
```

The colours of `01` and `10` (`$D022`, `$D023`), and of `11`: the colour RAM, yellow, with bit 3 for multicolour.

```rust
let mut plasma = fx::Plasma::new(SCREEN, 40, 25, None, AREA);
```

The routine for 40 × 25 cells of the screen; `None`: no palette, the values are the screen codes. Writing it takes
about 150,000 cycles, once.

```rust
vic::wait_line(251);
plasma.draw(d);
fx::sample(&WAVE, a, 5, &mut plasma.xs()[..56]);
fx::sample(&WAVE, b, 7, plasma.ys());
fx::sample(&BEND, c, 9, plasma.shifts());
a = a.wrapping_add(2);
b = b.wrapping_sub(3);
c = c.wrapping_add(1);
d = d.wrapping_add(1);
```

- `draw(d)`: the 1,000 cells with the cycle `d`, from line 251.
- Then the tables of the next picture: `fx::sample(&table, angle, step, &mut out)` gives `out[k] = table[angle + k × step]`.
  `xs` needs 40 values and 16 more for the largest shift.
- `a`, `b`, `c` and `d` move on by different steps, and the waves drift against each other: the picture repeats
  only after 256 pictures. Each is a `u8` that goes round at 256, as the tables do.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the 1,000 cells | a routine that the SDK writes at the start | no loop: 11 cycles a cell |
| the waves | the SDK's assembly (`fx::sample`) | 25 cycles a value |
| the character set of shades | Rust, once | before the first picture |

After the example `plasma` of the SDK's `c64-fx`. More in the SDK: `docs/effects/plasma.md`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `mem::prepare!(mem::Config::Io)` | the ROMs out, the chips in: RAM at `$A000` and `$E000` |
| `fx::Plasma::new(target, columns, rows, palette, area)` | writes the routine for the cells |
| `plasma.draw(cycle)` | all cells, once |
| `plasma.xs()`, `ys()`, `shifts()` | the routine's three tables, to fill |
| `fx::sine(middle, amplitude)`, `fx::sample(&table, angle, step, &mut out)` | the waves, and values of them |
| `mem::ram_write(address, value)` | a byte of the character set |
| `mem::fill(address, len, value)` | the colour RAM |
| `VideoLayout::text(screen, set).apply()` | the VIC's bank, screen and character set |
| `vic::BACKGROUND1`, `vic::BACKGROUND2`, `Control2::MULTICOLOR` | the colours of multicolour mode, and the mode |
| `vic::wait_line(line)` | waits until the beam reaches that line |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$8400`–`$87E7` | the screen |
| `$8800`–`$8FFF` | the 256 shades |
| `$9000`–`$B2AD` | the routine and its tables |

## Try this

- **Other colours**: `BACKGROUND1`, `BACKGROUND2` and the colour RAM are the three colours besides black.
- **Finer clouds**: a larger step for `xs` than 5. A larger step for the shifts than 9 makes them swirl.
- **A second wave** in the rows: `fx::sample_add` adds one, richer, and about 1,000 cycles more.
- **A palette** (`Plasma::new`'s fourth argument) to colour the cells through the colour RAM instead of characters.
