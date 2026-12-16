# DYSP: different Y sprite positions

Eight balls wave through the picture, out of the screen into the left border, back across and out into the
right one, each at its own height, as if the C64's frame weren't there.

![What it shows](picture.png)

## How it works

The side borders hide everything outside the screen's 320 dots, sprites too. They open if the program switches
from 40 to 38 columns in cycle 55 of a line: the VIC then misses the edge where it would close the border. For
sprites at any height that must happen in **every line** they cross.

Two things are in the way:

- **Bad lines.** Every 8 lines the VIC begins a row of text and stops the processor for 40 cycles: no write would
  land in cycle 55. So the band has no rows: in each line the vertical scrolling changes to a value that fits no
  line near it, the trick of [FLD](../fld/README.md).
- **The sprites' cycles.** Each sprite in a line takes 2 cycles of it, and which sprites are in a line changes with
  every picture. `fx::open_sides` measures instead of counting: it reads the CIA timer that runs with the beam and
  jumps into a slide of 2-cycle instructions, so that it lands in cycle 50 whatever the sprites took.

## Timing

```text
line  51 ─── rows 0 to 2 of text
line  75 ▓▓▓ the band, 160 lines: in each the scrolling ($D011) and 40 → 38 → 40 columns ($D016)
line 236 ─── rows 3 and 4 of text
line 240 ─── main program: the balls' places for the next picture
line 258 ─── vertical scrolling back to 3
```

## The code

```rust
static LIST: Copper<2> = Copper::new([fx::open_sides(75, 160), copper::scroll_y(258, 3)]);

        vic::wait_line(240);
            vic::set_sprite_pos(s, x, y);
```

A sprite at X 0 is in the left border, at X 344 in the right one. The VIC shows the last byte of its memory in the
band, so the program puts a 0 at `$3FFF`.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the band, line by line | the SDK's assembly (`c64-fx`, `asm/sides.s`) | a write in cycle 55 of every line, whatever the sprites take |
| the balls' places | Rust | once per picture, below the band |

After the example `dysp` of the SDK's `c64-fx`. More in the SDK: `docs/effects/dysp.md`.

## Try this

- Make the band shorter, `fx::open_sides(75, 80)`, and watch the balls vanish where the borders are closed again.
- Y-expanded balls: `vic::SPRITE_EXPAND_Y`. The slide measures them too.
- Other waves: `SIDE1`, `SIDE2` and `UP_DOWN` are `fx::sine(middle, amplitude)`.
