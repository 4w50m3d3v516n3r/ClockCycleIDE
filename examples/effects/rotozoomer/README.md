# Rotozoomer

A tiled pattern turns and comes nearer and goes away again, over 18 rows of the screen, 25 pictures a second.

![What it shows](picture.png)

## How it works

The pattern is a tile of 16 × 16 texels. For every cell of the screen the rotozoomer walks through the tile at an
angle: one step `(du, dv)` from cell to cell along a row, a step at right angles from row to row. The size of the
step is the zoom: small steps show the tile big, big steps show it small, repeated.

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

## The code

```rust
        let mut r = fx::Rotozoomer::new(SCREENS[k] + 40 * ROW, 40, ROWS, mem::Region { start: AREAS[k], len: 0x1000 });
        r.texture().copy_from_slice(&TILE);

        rotos[hidden].draw(angle, step, angle, 0x80);
        vic::wait_line(251);
        vic::MEMORY.write(MemoryPointers::new(SCREENS[hidden] - 0x8000, CHARSET - 0x8000));
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the cells | a routine that the SDK writes at the start, one for each screen | no loop: 33 cycles a cell |
| the steps for angle and zoom | the SDK's assembly | 2,700 cycles in Rust, much less with squares |
| the tile, the angle, swapping screens | Rust | once per picture |

After the example `rotozoomer` of the SDK's `c64-fx`. More in the SDK: `docs/effects/rotozoomer.md`.

## Try this

- Your own tile: 256 values of 0 to 3 in `TILE`, a letter or a face.
- Fewer rows (`ROWS`): with 12 rows it runs at 50 pictures a second.
- `draw`'s third argument moves the tile under the screen: a floor that you fly over.
