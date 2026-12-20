# DYCP: different Y character position

A scroll text rides on a wave: every letter at its own height, the wave rolling through them, the text
sliding along, 50 times a second. No register changes at an exact cycle: the VIC shows a character set that
the program draws anew in every picture.

![What it shows](picture.png)

**What you learn here:** how a band of characters, each place with a character of its own, lets a letter
stand at any height; how a wave table gives 40 heights in a few cycles; why the drawing must happen while
the beam is elsewhere; and how fine scrolling and moving the text by a letter make a smooth glide.

## How it works

A letter is 8 bytes, one for each line. To stand 3 lines lower it would have to be drawn across two
characters. DYCP makes that easy with a band of 6 rows in which every place has a character of its own:
column `c` shows the characters `6c` to `6c + 5`, one below the other. In the character set they follow each
other, so a column is one strip of 48 bytes, and a letter copied to byte `y` of its strip stands `y` lines
down, anywhere from 0 to 40.

![Column 2 of the band: its codes on the screen, its 48 bytes in the character set, and a letter 13 lines down](pictures/strips.svg)

For each column `fx::Dycp::draw` clears only the bytes of the old place that the new one doesn't cover, and
copies the letter's 8 bytes: 13 cycles a byte. The fine scrolling (`$D016`) moves the band by dots; every 8
dots the text moves on by a letter. The rest of the screen shows character 255, which the band never uses.

![One picture of the band, each letter at its column's height, and when the program draws over two pictures](pictures/wave.svg)

## Timing

```text
line 115 ▓▓▓ the band, rows 8 to 13: the VIC reads the character set
line 163 ─── the band is over: draw all 40 columns, 9,500 to 11,500 cycles
line  54 ─── (of the next picture) done, long before the band comes again;
             then the fine scrolling, and the next letters and heights (fx::sample)
```

The program must not change the character set while the beam shows the band: half a letter would be old,
half new. So it draws after the band, and prepares the next picture when the drawing is done.

## The program, piece by piece

```rust
static LOOPED: [u8; MESSAGE.len() + 40] = {
    let mut looped = [0u8; MESSAGE.len() + 40];
    let mut i = 0;
    while i < looped.len() {
        looped[i] = MESSAGE[i % MESSAGE.len()];
        i += 1;
    }
    looped
};
```

The message with its first 40 letters once more at the end: 40 letters from any place are one piece of
memory, without copying. Made while compiling.

```rust
static WAVE: [u8; 256] = fx::sine(20, 20);

const SCREEN: u16 = 0x8800;
const SET: u16 = 0xA000;
```

- `fx::sine(20, 20)`: 256 steps of a sine around 20, 20 up and down: heights 0 to 40.
- The VIC's bank `$8000` to `$BFFF`: the screen at `$8800`, the band's characters at `$A000`, and the font at
  `$8000`.

```rust
mem::copy_char_rom(mem::CharSet::LowerUpper, 0x8000);
VideoLayout::text(SCREEN, SET).apply();
vic::CONTROL2.modify(|c| c - vic::Control2::COLS40);
let mut dycp = fx::Dycp::new(SET, 6, 0x8000);
dycp.show(SCREEN, 8);
```

- `copy_char_rom`: the C64's own characters, with lower case, into RAM at `$8000`: the font the letters come from.
- `VideoLayout::text`: the VIC shows the screen at `$8800` with the characters at `$A000`.
- `- COLS40`: 38 columns. The border hides the columns where letters come in and go while the band scrolls.
- `Dycp::new(SET, 6, 0x8000)`: a band of 6 rows. `show(SCREEN, 8)`: its codes into rows 8 to 13, all empty.

```rust
irq::install();
irq::set_kernal_tick(false);
```

The KERNAL's 60 Hz tick (keyboard, clock) is switched off: it would take time from the drawing.

```rust
let text: &[u8; 40] = LOOPED[first..first + 40].try_into().unwrap();
fx::sample(&WAVE, phase.wrapping_sub(fine), 8, &mut heights);
vic::wait_line(163);
dycp.draw(text, &heights);
vic::set_scroll_x(7 - fine);
```

- `text`: the 40 letters from `first` on.
- `fx::sample`: `heights[k] = WAVE[phase - fine + 8k]`. 8 steps a column make one wave over 32 columns. `- fine`
  keeps the wave in its place on the screen while the band moves.
- `wait_line(163)`: below the band. Then `draw`, and the band 7 − `fine` dots to the right.

```rust
fine += 1;
if fine == 8 {
    fine = 0;
    first = if first + 1 == MESSAGE.len() { 0 } else { first + 1 };
}
phase = phase.wrapping_add(3);
```

- After 8 dots the text moves on by a letter, and the fine scrolling begins again.
- `first` goes back to 0 at the message's end; `phase` is a `u8` and goes round at 256, as the wave does.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| clearing and copying the letters | the SDK's assembly (`c64-fx`, `asm/dycp.s`) | 40 columns in less than a picture |
| the heights from the wave | the SDK's assembly (`fx::sample`) | 1,100 cycles instead of 3,000 in Rust |
| the text, the wave's phase, the scrolling | Rust | once per picture |

A gentle wave is a fast wave: when the text moves on by a column, each height jumps by a column's step of the
wave, and a big jump means more to clear. 8 steps a column and 3 a picture keep the drawing below 11,500 cycles.

After the example `dycp` of the SDK's `c64-fx`. More in the SDK: `docs/effects/dycp.md`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `fx::Dycp::new(chars, rows, font)` | a band of 2 to 6 rows, its characters at `chars`, letters from `font` |
| `dycp.show(screen, row)` | clears the band's characters, writes its codes into the screen from `row` on |
| `dycp.draw(&text, &heights)` | 40 letters, each at its height: clears the old places, copies the new |
| `fx::sine(middle, amplitude)` | a table of 256 steps of a sine, made while compiling |
| `fx::sample(&table, angle, step, &mut out)` | `out[k] = table[angle + k × step]` |
| `mem::copy_char_rom` | the C64's characters into RAM |
| `VideoLayout::text(screen, chars).apply()` | where the VIC finds the screen and the characters |
| `irq::install`, `irq::set_kernal_tick(false)` | the SDK's interrupt, without the KERNAL's tick |
| `vic::wait_line`, `vic::set_scroll_x` | waits for a line; the fine scrolling, 0 to 7 dots |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$8000`–`$87FF` | the font: a copy of the C64's characters |
| `$8800`–`$8BE7` | the screen: codes 0 to 239 in rows 8 to 13, 255 elsewhere |
| `$A000`–`$A77F` | the band's characters, 40 strips of 48 bytes |
| `$A7F8`–`$A7FF` | character 255: empty |
| `$D800`–`$DBE7` | the colour RAM: the rainbow, 5 columns a colour |

## Try this

- **A flatter wave**: `fx::sine(10, 10)`, and fewer rows in `Dycp::new`.
- **A shorter wave**: 16 steps a column instead of 8, and watch whether the drawing still ends in time.
- **Colours that move** with the letters instead of standing still.
- **Faster**: `phase.wrapping_add(6)`: the wave rolls twice as fast. Does the drawing still end in time?
