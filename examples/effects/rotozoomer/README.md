# Rotozoomer

A pattern of tiles turns, comes closer and moves away again, over 18 rows of the screen, 25 pictures a second.

![What it shows](picture.png)

**What you learn here:** how turning and scaling a picture becomes two additions a cell; why positions are bytes
in sixteenths of a texel; how a routine the SDK writes draws 720 cells; and how two screens in turn let a picture
take longer than the VIC needs to show one.

## How it works

The pattern is a tile of 16 × 16 texels. For every cell of the screen the rotozoomer walks through the tile at an
angle: one step `(du, dv)` from cell to cell along a row, a step at right angles, `(-dv, du)`, from row to row. The
size of the step is the zoom: small steps show the tile big, big steps show it small, repeated.

![The tile with the points that the cells around the middle read, the picture they make, and three more pictures of the loop](pictures/walk.svg)

A position is a byte: the high 4 bits are the texel, the low 4 bits sixteenths of one. A byte wraps at 256 as the
tile does at 16 texels, so the tiles repeat in every direction without a single compare.

`fx::Rotozoomer` writes a routine for its area at the start, with each cell's address built in: 33 cycles a cell.
At the beginning of each picture it works out the steps for the angle and the zoom in assembly, with a table of
squares instead of multiplying. A texel is a character: 4 characters of solid colour in multicolour mode.

## Timing

A picture of 40 × 18 cells takes about 30,000 cycles, more than one picture has. So there are two screens, and the
program draws into the one the VIC doesn't show:

```text
          ░░░ main program: the next picture into the hidden screen (about a picture and a half)
line 251 ─── below the screen: show it ($D018), the other one becomes hidden
```

![The code of one cell, a timeline of four pictures with the two screens, and the VIC's bank with the routines](pictures/buffers.svg)

The loop took at most 29,692 cycles on PAL and 30,208 on the old NTSC machines: two pictures each, 25 pictures a
second on PAL and 30 on NTSC, with more than 3,000 cycles to spare.

## The program, piece by piece

```rust
const SCREENS: [u16; 2] = [0x8000, 0x8400];
const CHARSET: u16 = 0x8800;
const AREAS: [u16; 2] = [0xA000, 0xB000];
const ROW: u16 = 3;
const ROWS: u8 = 18;
```

- Two screens and the character set in the VIC's bank `$8000` to `$BFFF`.
- The two routines at `$A000` and `$B000`, 4 KB each, where the BASIC ROM was: `mem::prepare!(mem::Config::Io)`
  switches it off.
- Rows 3 to 20: 18 rows of 40 cells, 720 cells.

```rust
static TILE: [u8; 256] = {
    // ...
        let (du, dv) = (2 * u - 15, 2 * v - 15);
        let d = du * du + dv * dv;
        t[i] = if d >= 14 * 14 && d < 19 * 19 { 3 } else if ((u >> 2) ^ (v >> 2)) & 1 == 0 { 1 } else { 2 };
    // ...
};
```

- The tile, computed while compiling: texel `(u, v)` at `16 v + u`.
- `(du, dv)` is twice the way from the tile's middle, 7.5: whole numbers, and `d` is its square. Between 14² and
  19², 7 to 9.5 texels from the middle, the ring: 3, white.
- Else a chessboard of 4 × 4 texels: `(u >> 2) ^ (v >> 2)` changes every 4 texels; 1 blue, 2 light blue.

```rust
for (code, byte) in [0x00u8, 0x55, 0xAA, 0xFF].into_iter().enumerate() {
    mem::fill(CHARSET + 8 * code as u16, 8, byte);
}
```

Four characters, each a solid block: in multicolour, `$55` is `01 01 01 01`, four dots of colour 1. So the
texture's values 0 to 3 are screen codes and colours at once.

```rust
let mut r = fx::Rotozoomer::new(SCREENS[k] + 40 * ROW, 40, ROWS, mem::Region { start: AREAS[k], len: 0x1000 });
r.texture().copy_from_slice(&TILE);
```

A rotozoomer for each screen, from row 3: 40 × 18 cells. `new` writes the routine into its area; `texture()` is the
tile it reads.

```rust
let step = SINE[angle.wrapping_mul(2) as usize] / 16 + 3;
rotos[hidden].draw(angle, step, angle, 0x80);
vic::wait_line(251);
vic::MEMORY.write(MemoryPointers::new(SCREENS[hidden] - 0x8000, CHARSET - 0x8000));
hidden ^= 1;
angle = angle.wrapping_add(3);
```

- `step`: 3 to 18 sixteenths of a texel a cell, twice in a turn. At 3 a tile is 85 cells wide, at 18 only 14.
- `draw(angle, step, u, v)`: turned by `angle` (256 to a turn), the middle cell at `u = angle`, `v = 128`: the floor
  slides while it turns.
- At line 251, below the screen: `$D018` shows the new screen. The VIC's addresses count from its bank, `$8000`.
- `hidden ^= 1`: the other screen is next. `angle` grows by 3 a picture: a turn in 85 pictures, about 3.4 seconds.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the cells | a routine that the SDK writes at the start, one for each screen | no loop: 33 cycles a cell |
| the steps for angle and zoom | the SDK's assembly | 2,700 cycles in Rust, about 1,050 in assembly |
| the tile, the angle, swapping screens | Rust | once per picture |

After the example `rotozoomer` of the SDK's `c64-fx`. More in the SDK: `docs/effects/rotozoomer.md`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `mem::prepare!(mem::Config::Io)` | the ROMs out, the chips in: RAM at `$A000` |
| `fx::Rotozoomer::new(target, columns, rows, area)` | writes the routine for the cells |
| `r.texture()` | the 256 texels, to fill |
| `r.draw(angle, step, u, v)` | all cells, turned and scaled |
| `fx::sine(middle, amplitude)` | the zoom's wave |
| `mem::fill(address, len, value)` | the characters, the screens, the colour RAM |
| `VideoLayout::text(screen, set).apply()` | the VIC's bank, the first screen and the characters |
| `vic::MEMORY`, `MemoryPointers::new(screen, set)` | `$D018`: which screen the VIC shows |
| `vic::BACKGROUND1`, `vic::BACKGROUND2`, `Control2::MULTICOLOR` | the colours of multicolour mode, and the mode |
| `vic::wait_line(line)` | waits until the beam reaches that line |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$8000`–`$83E7` | screen A |
| `$8400`–`$87E7` | screen B |
| `$8800`–`$881F` | the 4 characters |
| `$A000`–`$AFFF` | the routine and tables for screen A |
| `$B000`–`$BFFF` | the same for screen B |

## Try this

- **Your own tile**: 256 values of 0 to 3 in `TILE`, a letter or a face.
- **Faster**: fewer rows (`ROWS`): with 12 rows it runs at 50 pictures a second.
- **A floor you fly over**: `draw`'s third and fourth arguments move the tile under the screen.
