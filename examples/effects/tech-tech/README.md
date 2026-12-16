# Tech-tech

A big logo sways like a flag in the wind: every one of its 64 lines slides to the side on its own, 50 times a
second, and not a byte of the screen moves.

![What it shows](picture.png)

## How it works

The VIC reads a row's characters once, in its first line, but the **dots** of each character in every line, from
the character set that `$D018` names at that moment. `fx::TechTech` writes the logo into 7 character sets, each one
8 dots further right. Choose the set for a line, and the line moves by 8 dots; add the fine scrolling (`$D016`), and
it moves by single dots: 0 to 55 dots, every line on its own.

The logo is "C64" in the C64's own letters, every dot of them a character: a ball. The sets and the screen fill the
VIC's last bank, `$C000` to `$FFFF`, so the program's stack begins below it and the KERNAL is switched off.

## Timing

```text
line 102 ─── the interrupt, 13 lines early: where are the bad lines?
line 115 ▓▓▓ the band, 64 lines: in each line $D016 in cycle 2 and $D018 in cycle 10, 22 cycles a line
line 179 ─── the old set and scrolling again
         ░░░ main program: the 64 places of the next picture
```

Both writes must come before the VIC reads the line's first dots, in cycle 15. In a bad line that is just in time:
from cycle 11 on the VIC has the processor.

## The code

```rust
static LIST: Copper<1> = Copper::new([fx::tech_tech(51 + 8 * ROW as u16, LINES)]);

    let mut tech = fx::TechTech::new(&SETS, SCREEN);
    tech.show(&FONT, &logo, 24, ROW, 5);

        fx::sample(&WAVE, angle, 2, &mut places);
        tech.set(&places);
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| set and scrolling in every line | the SDK's assembly (`c64-fx`, `asm/techtech.s`) | two writes before cycle 15 of each line |
| the 64 places into the routine's table | the SDK's assembly | 33 cycles a line instead of 100 in Rust |
| the wave | Rust and `fx::sample` | once per picture |

After the example `tech_tech` of the SDK's `c64-fx`. More in the SDK: `docs/effects/techtech.md`.

## Try this

- `angle, 4` instead of `angle, 2`: a whole wave over the logo instead of half of one.
- Fewer sets: 4 sets reach 32 dots. Make the wave smaller, too: `fx::sine(16, 15)`.
- Sprites over the logo: each one takes 2 cycles of the lines it is in. The routine measures and waits less.
