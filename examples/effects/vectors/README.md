# Vector cube

A cube of lines tumbles in perspective, its hidden edges left out so that it looks solid, 25 pictures a second.

![What it shows](picture.png)

**What you learn here:** how a character set becomes a canvas for lines; how Bresenham's method draws a line
without multiplying; how a 6502 turns points in 3D with tables of squares; how the faces that look at the eye are
found; and how two canvases in two character sets swap with a single register.

## How it works

**The canvas.** A character set whose codes run down the columns: 14 × 14 characters, 112 × 112 dots. A dot's
byte is then `column × 112 + y`, so a line steps from dot to dot with a single instruction. `fx::Lines` draws with
Bresenham's method, unrolled: about 23 cycles a dot, 10.5 on a flat line, which collects the dots of a byte.

![The canvas's codes down the columns, one column's bytes, a line's dots in four columns of characters, and the code for a dot](pictures/canvas.svg)

**3D without multiplying.** The 6502 can't multiply. `fx::Matrix::turn` makes the turn for two angles from tables,
and `fx::Projection` turns the 8 corners and puts them on the canvas in perspective, with a table of squares:
`a × b = f(a + b) − f(a − b)` with `f(x) = x² / 4`. A corner further away is pulled towards the middle.

**Hidden lines.** `fx::facing` tells from the corners on the canvas which faces look at the eye: a face that looks
at it turns clockwise. Only their edges are drawn, from a table made while compiling: 3 to 5 lines fewer.

![One picture's cube with its numbered corners and hidden edges dashed, the steps of a picture with their cycles, and four more pictures](pictures/cube.svg)

## Timing

Two canvases in two character sets, with the same codes on the screen: only `$D018` changes.

```text
          ░░░ main program: turn, project, clear the hidden canvas, draw its edges
line 251 ─── below the screen: show it ($D018), the other one becomes hidden
```

The work takes at most 28,702 cycles on PAL and 29,252 on the old NTSC machines: two pictures have 39,312 and
33,536. 25 pictures a second on PAL, 30 on NTSC.

## The program, piece by piece

```rust
const SCREEN: u16 = 0x8400;
const SETS: [u16; 2] = [0x8800, 0xA000];
const SIZE: u8 = 14;
```

- The screen and two character sets in the VIC's bank `$8000` to `$BFFF`. Not `$9000` to `$9FFF`: there the VIC sees
  the character ROM.
- The second set at `$A000`, where the BASIC ROM was: `mem::prepare!(mem::Config::Io)` switches it off, so the
  program can read its own lines back.
- `SIZE`: 14 × 14 characters, 196 of the 255 a canvas may have.

```rust
const CUBE: [[i8; 3]; 8] = [
    [-26, -26, -26], [26, -26, -26], [-26, 26, -26], [26, 26, -26],
    [-26, -26, 26], [26, -26, 26], [-26, 26, 26], [26, 26, 26],
];
const EDGES: [[u8; 2]; 12] = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
```

- The corners, 26 dots from the middle in each direction: x to the right, y down, z into the screen.
- Corner `i` has x in bit 0, y in bit 1, z in bit 2 of `i`. An edge joins two corners that differ in one bit.

```rust
static VIEW: fx::Projection = fx::Projection::new(200, [56, 56]);
```

The eye 200 dots in front of the cube, the middle at (56, 56), the middle of the canvas. A point goes to
`56 + x × 200 / (200 + z)`: further away, nearer the middle. The table for the division is made while compiling.

```rust
const FACES: [[u8; 3]; 6] = [[0, 2, 6], [1, 5, 7], [0, 4, 5], [2, 3, 7], [0, 1, 3], [4, 6, 7]];
const SIDES: [[u8; 2]; 12] = [[2, 4], [3, 4], [2, 5], [3, 5], [0, 4], [1, 4], [0, 5], [1, 5], [0, 2], [1, 2], [0, 3], [1, 3]];
```

- Each face by three of its corners, clockwise as seen from outside: −x, +x, −y, +y, −z, +z.
- `SIDES`: the two faces at each edge of `EDGES`.

```rust
static SHOWN: [([[u8; 2]; 12], u8); 64] = {
```

For each of the 64 sets of faces that look at the eye (6 bits), the edges to draw: an edge shows if one of its two
faces does. Made while compiling: in the loop it is one lookup.

```rust
let mut canvases = SETS.map(|set| fx::Lines::new(set, SIZE, SIZE));
mem::fill(SCREEN, 1000, 255);
canvases[0].show(SCREEN, 5, 13);
```

- A canvas in each set.
- Code 255 is blank: the rest of the screen.
- `show` writes the canvas's codes into rows 5 to 18, columns 13 to 26. Both canvases have the same codes, so the
  screen is written once.

```rust
for (r, c) in SHINE.into_iter().enumerate() {
    mem::fill(0xD800 + 40 * (5 + r as u16) + 13, SIZE as u16, c as u8);
}
```

A colour for each row of the canvas in the colour RAM: blue at the edges, white in the middle. A line takes the
colour of the rows it crosses.

```rust
let turn = fx::Matrix::turn(a, b, 0);
let mut points = [[0u8; 2]; 8];
VIEW.project(&turn, &CUBE, &mut points);
canvases[hidden].clear();
canvases[hidden].edges(&points, shown(&points));
vic::wait_line(251);
vic::MEMORY.write(MemoryPointers::new(SCREEN - 0x8000, SETS[hidden] - 0x8000));
hidden ^= 1;
a = a.wrapping_add(2);
b = b.wrapping_add(3);
```

- `turn(a, b, 0)`: `a` round the x axis, `b` round the y axis; 256 make a whole turn.
- `project`: the 8 corners on the canvas.
- `clear` wipes only the box the last lines in this canvas took; `edges` draws the edges that show.
- At line 251: `$D018` shows the new canvas; the other is next.
- `a` and `b` grow by 2 and 3 a picture: the cube tumbles, and after 256 pictures it is where it began. `u8` goes
  round at 256 as the angles do.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| lines and clearing | the SDK's assembly (`c64-fx`, `asm/lines.s`) | a couple of dozen cycles a dot |
| turning and projecting | the SDK's assembly, with tables of squares | the 6502 has no multiplication |
| which edges show | the SDK's assembly (`facing`), then Rust, from a table made while compiling | a lookup per picture |
| the angles, swapping canvases | Rust | once per picture |

After the example `vectors` of the SDK's `c64-fx`. More in the SDK: `docs/effects/lines.md`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `mem::prepare!(mem::Config::Io)` | the ROMs out, the chips in: RAM at `$A000` |
| `fx::Lines::new(set, columns, rows)` | a canvas of characters in a character set |
| `canvas.show(screen, row, column)` | its codes into the screen |
| `canvas.clear()` | wipes the box the last lines took |
| `canvas.edges(&points, &edges)` | draws lines between points |
| `fx::Matrix::turn(x, y, z)` | a turn from three angles |
| `fx::Projection::new(distance, middle)`, `VIEW.project(&turn, &points, &mut out)` | corners turned and in perspective |
| `fx::facing(&points, &faces)` | which faces look at the eye, a bit each |
| `mem::fill(address, len, value)` | the screen and the colour RAM |
| `VideoLayout::text(screen, set).apply()` | the VIC's bank, the screen and the first set |
| `vic::MEMORY`, `MemoryPointers::new(screen, set)` | `$D018`: which canvas the VIC shows |
| `vic::wait_line(line)` | waits until the beam reaches that line |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$8400`–`$87E7` | the screen |
| `$8800`–`$8E1F` | canvas A: 196 characters |
| `$A000`–`$A61F` | canvas B, where the BASIC ROM was |

## Try this

- **Another body**: a pyramid has 5 corners, 8 edges and 5 faces. Change `CUBE`, `EDGES`, `FACES` and `SIDES`.
- **A wire frame**: all 12 edges instead of `shown(&points)`, and slower.
- **Stronger perspective**: the eye nearer, `fx::Projection::new(120, [56, 56])`. Keep the corners on the canvas.
