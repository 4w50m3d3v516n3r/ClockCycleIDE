# AGSP: any given screen position

A world of 64 × 64 characters, four times the screen, glides by in every direction, smoothly, and the screen is
never copied. Only the characters that come in at the edges are written.

![What it shows](picture.png)

## How it works

`fx::agsp` lets the screen begin at any of its 1,024 characters: a step to the side moves the beginning by 1, a step
of a row by 40. It combines three tricks of the VIC in a black band above the first row:

1. **A gap** ([FLD](../fld/README.md)): lines in which no row begins.
2. **Line crunch**: `start / 40` lines, each of which moves the screen's beginning by a whole row.
3. **[VSP](../vsp/README.md)**: one line that moves it by the rest, `start % 40` characters.

The gap is as long as the crunch is short, so the first row always begins at the same line, whatever `start` is.
The fine scrolling moves the rest by dots: `$D016` sideways, `fx::agsp`'s second argument up and down. 38 columns
and 24 rows hide the edges that are being written.

**On some C64s VSP corrupts memory**: bytes at `$xx07`, `$xx0F`, ... can change. A demo takes that risk; a game
that must keep its data protects them. VICE doesn't show it.

## Timing

```text
line  34 ─── the interrupt: the routine prepares its values
line  48 ░░░ the gap: no row begins
         ░░░ line crunch: start / 40 lines, a row each
         ░░░ VSP: one line, start % 40 characters
line  75 ▓▓▓ the first row (plus fine), 22 rows of the world
line 250 ─── main program: the new start and scrolling, then the characters that come in
```

## The code

```rust
static LIST: Copper<1> = Copper::new([fx::agsp(0, 0)]);

        let entry = fx::agsp(at, 7 - (cy & 7) as u8);
        vic::wait_line(250);
        LIST.set(0, entry);
        vic::set_scroll_x(7 - (cx & 7) as u8);
```

The start, the fine scrolling down and the one sideways change together, below the screen: changed in a picture,
they would show it torn.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| gap, crunch and VSP | the SDK's assembly (`c64-fx`, `asm/agsp.s`) | writes at exact cycles in each line of the band |
| the characters that come in | Rust | 22 or 40 places a step, about 30 cycles each |
| where the camera is | Rust, with a table for the wave | once per picture |

After the example `wander` of the SDK's `c64-fx`. More in the SDK: `docs/effects/agsp.md` and `docs/effects/vsp.md`.

## Try this

- Your own world: `build()` fills `WORLD` with characters and `PAINT` with colours.
- A faster camera: at most one character a picture, or the edges can't follow.
- A camera that you steer with the joystick.
