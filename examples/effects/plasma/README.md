# Plasma

Fire flows over the whole screen, 50 pictures a second: hills and valleys of three waves, in shades from black
through red and orange to yellow.

![What it shows](picture.png)

## How it works

Every cell gets a value, `xs[column + shifts[row]] + ys[row] + cycle`, and the value is the cell's character. The
character set has 256 shades, made at the start from the colours of multicolour mode (black, red, orange, yellow)
and a 4 × 4 dither: a shade between two colours shows some dots of the next.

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

## The code

```rust
    let mut plasma = fx::Plasma::new(SCREEN, 40, 25, None, AREA);

        vic::wait_line(251);
        plasma.draw(d);
        fx::sample(&WAVE, a, 5, &mut plasma.xs()[..56]);
        fx::sample(&WAVE, b, 7, plasma.ys());
        fx::sample(&BEND, c, 9, plasma.shifts());
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the 1,000 cells | a routine that the SDK writes at the start | no loop: 11 cycles a cell |
| the waves | the SDK's assembly (`fx::sample`) | 25 cycles a value |
| the character set of shades | Rust, once | before the first picture |

The whole loop takes at most 15,200 cycles of a PAL picture's 19,656: 50 pictures a second, and 60 on NTSC.

After the example `plasma` of the SDK's `c64-fx`. More in the SDK: `docs/effects/plasma.md`.

## Try this

- Other colours: `BACKGROUND1`, `BACKGROUND2` and the colour RAM are the three colours besides black.
- `fx::sample_add` adds a second wave to the rows: richer, and about 1,000 cycles more.
- A palette (`Plasma::new`'s fourth argument) to colour the cells through the colour RAM instead of characters.
