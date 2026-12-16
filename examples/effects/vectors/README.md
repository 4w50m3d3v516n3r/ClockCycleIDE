# Vector cube

A cube of lines tumbles in perspective, its hidden edges left out so that it looks solid, 25 pictures a second.

![What it shows](picture.png)

## How it works

**The canvas.** A character set whose codes run down the columns: 14 × 14 characters, 112 × 112 dots. A dot's
byte is then `column × 112 + y`, so a line steps from dot to dot with a single instruction. `fx::Lines` draws with
Bresenham's method, unrolled: about 23 cycles a dot, 10.5 on a flat line, which collects the dots of a byte.

**3D without multiplying.** The 6502 can't multiply. `fx::Matrix::turn` makes the turn for two angles from tables,
and `fx::Projection` turns the 8 corners and puts them on the canvas in perspective, with a table of squares:
`a × b = g(a + b) − g(a − b)`. A corner further away is pulled towards the middle.

**Hidden lines.** `fx::facing` tells from the corners on the canvas which faces look at the eye: a face that looks
at it turns clockwise. Only their edges are drawn, from a table made while compiling: 3 to 5 lines fewer.

## Timing

Two canvases in two character sets, with the same codes on the screen: only `$D018` changes.

```text
          ░░░ main program: turn, project, clear the hidden canvas, draw its edges
line 251 ─── below the screen: show it ($D018), the other one becomes hidden
```

## The code

```rust
static VIEW: fx::Projection = fx::Projection::new(200, [56, 56]);

        let turn = fx::Matrix::turn(a, b, 0);
        VIEW.project(&turn, &CUBE, &mut points);
        canvases[hidden].clear();
        canvases[hidden].edges(&points, shown(&points));
        vic::wait_line(251);
        vic::MEMORY.write(MemoryPointers::new(SCREEN - 0x8000, SETS[hidden] - 0x8000));
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| lines and clearing | the SDK's assembly (`c64-fx`, `asm/lines.s`) | a couple of dozen cycles a dot |
| turning and projecting | the SDK's assembly, with tables of squares | the 6502 has no multiplication |
| which edges show | Rust, from a table made while compiling | a lookup per picture |
| the angles, swapping canvases | Rust | once per picture |

After the example `vectors` of the SDK's `c64-fx`. More in the SDK: `docs/effects/lines.md`.

## Try this

- Another body: a pyramid has 5 corners, 8 edges and 5 faces. Change `CUBE`, `EDGES`, `FACES` and `SIDES`.
- All 12 edges instead of `shown(&points)`: a wire frame, and slower.
- The eye nearer, `fx::Projection::new(120, [56, 56])`: stronger perspective. Keep the corners on the canvas.
