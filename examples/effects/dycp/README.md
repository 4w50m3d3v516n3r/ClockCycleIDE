# DYCP: different Y character position

A scroll text rides on a wave: every letter at its own height, the wave rolling through them, the text
sliding along, 50 times a second. No register changes at an exact cycle: the VIC shows a character set that
the program draws anew in every picture.

![What it shows](picture.png)

## How it works

A letter is 8 bytes, one for each line. To stand 3 lines lower it would have to be drawn across two
characters. DYCP makes that easy with a band of 6 rows in which every place has a character of its own:
column `c` shows the characters `6c` to `6c + 5`, one below the other. In the character set they follow each
other, so a column is one strip of 48 bytes, and a letter copied to byte `y` of its strip stands `y` lines
down, anywhere from 0 to 40.

For each column `fx::Dycp::draw` clears only the bytes of the old place that the new one doesn't cover, and
copies the letter's 8 bytes: 13 cycles a byte. The fine scrolling (`$D016`) moves the band by dots; every 8
dots the text moves on by a letter. The rest of the screen shows character 255, which the band never uses.

## Timing

```text
line   0 ─── the next letters and heights (fx::sample)
line 115 ▓▓▓ the band, rows 8 to 13: the VIC reads the character set
line 163 ─── the band is over: draw all 40 columns, 9,500 to 11,500 cycles
line  54 ─── (of the next picture) done, long before the band comes again
```

The program must not change the character set while the beam shows the band: half a letter would be old,
half new. So it prepares the next picture while the band is shown and draws after it.

## The code

```rust
let mut dycp = fx::Dycp::new(SET, 6, 0x8000);
dycp.show(SCREEN, 8);

        fx::sample(&WAVE, phase.wrapping_sub(fine), 8, &mut heights);
        vic::wait_line(163);
        dycp.draw(text, &heights);
        vic::set_scroll_x(7 - fine);
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| clearing and copying the letters | the SDK's assembly (`c64-fx`, `asm/dycp.s`) | 40 columns in less than a picture |
| the heights from the wave | the SDK's assembly (`fx::sample`) | 1,100 cycles instead of 3,000 in Rust |
| the text, the wave's phase, the scrolling | Rust | once per picture |

A gentle wave is a fast wave: when the text moves on by a column, each height jumps by a column's step of the
wave, and a big jump means more to clear. 8 steps a column and 3 a picture keep the drawing below 11,500 cycles.

The KERNAL's 60 Hz tick is switched off (`irq::set_kernal_tick(false)`): it would take time from the drawing.

After the example `dycp` of the SDK's `c64-fx`. More in the SDK: `docs/effects/dycp.md`.

## Try this

- `fx::sine(20, 20)` is the wave: try `fx::sine(10, 10)` for a flatter one, and fewer rows in `Dycp::new`.
- 16 steps a column instead of 8: a shorter wave, and watch whether the drawing still ends in time.
- Colours that move with the letters instead of standing still.
