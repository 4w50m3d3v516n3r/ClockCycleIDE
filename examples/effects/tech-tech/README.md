# Tech-tech

A big logo sways like a flag in the wind: each of its 64 lines slides to the side on its own, 50 times a
second, and not a byte of the screen moves.

![What it shows](picture.png)

**What you learn here:** when the VIC reads codes and when it reads dots; how seven character sets and the fine
scrolling put each line of a logo at its own place while the screen stays as it is; why both writes must come
before cycle 15; and how one wave, sampled anew each picture, runs down through the logo.

## How it works

The VIC reads a row's characters once, in its first line, but the **dots** of each character in every line, from
the character set that `$D018` names at that moment. `fx::TechTech` writes the logo into 7 character sets, each one
8 dots further right. Choose the set for a line, and the line moves by 8 dots; add the fine scrolling (`$D016`), and
it moves by single dots: 0 to 55 dots, every line on its own.

![Row 3 of the logo: the screen's codes, the same codes in the seven sets, a line at place 21, and the two writes in a bad line](pictures/sets.svg)

The logo is "C64" in the C64's own letters, every dot of them a character: a ball. The sets and the screen fill the
VIC's last bank, `$C000` to `$FFFF`, so the program's stack begins below it and the KERNAL is switched off.

![The logo as the band shows it, every line at its place, swaying](pictures/wave.svg)

## Timing

```text
line 102 ─── the interrupt, 13 lines early: where are the bad lines?
line 115 ▓▓▓ the band, 64 lines: in each line $D016 in cycle 2 and $D018 in cycle 10, 22 cycles a line
line 179 ─── the old set and scrolling again
         ░░░ main program: the 64 places of the next picture
```

Both writes must come before the VIC reads the line's first dots, in cycle 15. In a bad line that is just in time:
from cycle 11 on the VIC has the processor.

From line 102 to the end of the band the processor is the routine's: 77 of the 312 lines. `tech.set` fills the
routine's table for the next picture, 33 cycles a line, and waits for the band: once a picture.

## The program, piece by piece

```rust
c64::main!(start, stack_top = 0xC000);
mem::prepare!(mem::Config::Io);
```

- The sets and the screen take all of `$C000` to `$FFFF`: the stack must begin below them.
- `Config::Io`: the KERNAL off, so the RAM under it at `$E000` to `$FFFF` is free for three of the sets and the
  screen. The VIC sees RAM at `$D000` to `$DFFF` too, under the chips.

```rust
const SETS: [u16; 7] = [0xC000, 0xC800, 0xD000, 0xD800, 0xE000, 0xE800, 0xF000];
const SCREEN: u16 = 0xF800;
static WAVE: [u8; 256] = fx::sine(28, 27);
```

- 7 sets reach 7 × 8 = 56 dots: places 0 to 55. `fx::sine(28, 27)` stays within 1 to 55.
- `ROW = 8` and `LINES = 64`: the logo's 8 rows of balls are rows 8 to 15, lines 115 to 178.

```rust
static FONT: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0x3C, 0x7E, 0xFF, 0xFF, 0xFF, 0xFF, 0x7E, 0x3C];
```

Two characters of 8 bytes: 0 is empty, 1 a ball (`$3C` is `..####..`, `$7E` is `.######.`, `$FF` is `########`).

```rust
mem::copy_char_rom(mem::CharSet::UpperGraphics, 0x8000);
let mut logo = [0u8; 8 * 24];
for (l, code) in [3u16, 54, 52].into_iter().enumerate() {
    for r in 0..8 {
        let dots = mem::ram_read(0x8000 + 8 * code + r as u16);
        for b in 0..8 {
            logo[24 * r + 8 * l + b] = dots >> (7 - b) & 1;
        }
    }
}
```

The C64's letters C, 6 and 4 (screen codes 3, 54 and 52) from a copy of the character ROM: each of their 8 × 8
dots becomes a code of the logo, 1 for a ball, 0 for nothing. The logo is 24 codes wide and 8 high.

```rust
let mut tech = fx::TechTech::new(&SETS, SCREEN);
mem::fill(SCREEN, 1000, 0);
tech.show(&FONT, &logo, 24, ROW, 5);
```

- `show` draws the logo into each set, one character further right from set to set, and gives each row of the
  screen its own codes: 24 + 6 = 30 a row, from column 5 to 34, codes 1 to 240 for the 8 rows.
- Code 0 is empty in every set, so the rest of the screen stays black.

```rust
for r in 0..8u16 {
    mem::fill(0xD800 + 40 * (ROW as u16 + r), 40, RAINBOW[r as usize] as u8);
}
```

A colour for each row of balls in the colour RAM. The colours stay where they are while the dots move.

```rust
loop {
    fx::sample(&WAVE, angle, 2, &mut places);
    tech.set(&places);
    angle = angle.wrapping_add(2);
}
```

- `fx::sample(&WAVE, angle, 2, &mut places)`: `places[l] = WAVE[angle + 2l]`, every second step for the 64 lines:
  half a wave over the logo.
- `tech.set`: the 64 places into the routine's other table; it waits until the band has taken the last ones.
- `angle` grows by 2 a picture: line `l` does what line 0 did `l` pictures ago, and the wave runs down through the
  logo. After 128 pictures it is round. A `u8` goes round at 256, as the table does.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| set and scrolling in every line | the SDK's assembly (`c64-fx`, `asm/techtech.s`) | two writes before cycle 15 of each line |
| the 64 places into the routine's table | the SDK's assembly | 33 cycles a line instead of 100 in Rust |
| the wave | Rust and `fx::sample` | once per picture |

After the example `tech_tech` of the SDK's `c64-fx`. More in the SDK: `docs/effects/techtech.md`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `c64::main!(start, stack_top = 0xC000)` | the program's start, with the stack below the VIC's bank |
| `mem::prepare!(mem::Config::Io)` | the ROMs out, the chips in: RAM under the KERNAL |
| `fx::tech_tech(line, lines)` | the raster entry: set and scrolling in every line of the band |
| `Copper::new`, `LIST.start()` | the raster table, checked while compiling, and started |
| `fx::TechTech::new(&sets, screen)` | the tech-tech with its sets and screen |
| `tech.show(&font, &logo, width, row, column)` | the logo into the sets, its codes into the screen |
| `tech.set(&places)` | the places of the next picture; waits for the band |
| `fx::sine(middle, amplitude)`, `fx::sample(&table, angle, step, &mut out)` | the wave, and 64 values of it |
| `mem::copy_char_rom(set, to)`, `mem::ram_read(address)` | a copy of the C64's letters, and a byte of it |
| `mem::fill(address, len, value)` | the screen and the colour RAM |
| `VideoLayout::text(screen, set).apply()` | the VIC's bank, screen and set outside the band |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$8000`–`$87FF` | a copy of the C64's letters, read once |
| `$C000`–`$F7FF` | the 7 character sets, 2 KB each; the logo takes 1,928 bytes of each |
| `$F800`–`$FBE7` | the screen |

## Try this

- **A whole wave**: `angle, 4` instead of `angle, 2`: the logo twists into italics. With 1 it bends like a reed.
- **Fewer sets**: 4 sets reach 32 dots. Make the wave smaller, too: `fx::sine(16, 15)`.
- **Sprites over the logo**: each one takes 2 cycles of the lines it is in. The routine measures and waits less,
  but keep them out of the band's first lines.
