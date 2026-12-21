# Sine scroller

A line of text runs along a wave, and the letters bend with it: each of the 320 columns of dots rides at its
own height. Smoother than [DYCP](../dycp/README.md), where a letter moves as a whole.

![What it shows](picture.png)

**What you learn here:** how a letter can bend, dot column by dot column; why the SDK writes a little program
for each letter instead of copying bytes; how two character sets let a drawing take longer than a picture;
and how a raster interrupt and the main program hand a picture over.

## How it works

The band is the same as DYCP's: 6 rows in which every place has a character of its own, so a column of the
screen is a strip of 48 bytes. But now each of a letter's 8 columns of dots goes to its own height.

![The same four letters on the same wave as a DYCP draws them and as the sine scroller does, and the code for a T](pictures/bend.svg)

At the start, `fx::SineScroller` writes a little program for each different letter of the message: for every
dot the letter has, one store to the right place of the strip, about 420 cycles a letter whatever the wave. The
programs live in the 8 KB of RAM under the KERNAL, which the program switches off
(`mem::prepare!(mem::Config::Io)`). A program takes about 200 bytes, and the tables 1,288: about 34 different
letters fit. Capitals only leave room for a long message; lower case, digits and signs each take a place of
their own.

> [!NOTE]
> With too many letters the program stops. From its v0.2.0 on, the SDK says why: "fx::SineScroller: the work area
> is too small for the letters (about 200 bytes each)". Its v0.1.1 stops with "attempt to subtract with
> overflow" in `sine_scroll.rs` instead.

## Timing

A picture takes 16,000 to 27,000 cycles to draw; a PAL picture has 19,656. So the scroller has **two character
sets**: it draws into one while the VIC shows the other.

```text
          ░░░ main program: draw the next picture into the hidden set (most of two pictures)
line 252 ─── raster interrupt: if a new picture is ready and two pictures have passed,
             show its set ($D018) and its fine scrolling ($D016)
```

25 pictures a second, evenly, on PAL and NTSC: the interrupt waits for the second picture also when the drawing
was faster.

![Six pictures: the set the VIC shows, the program drawing into the other, the swaps at line 252, and the work area under the KERNAL](pictures/sets.svg)

## The program, piece by piece

```rust
c64::main!(start);
// The KERNAL off: 8 KB of RAM under it for the letters' code.
mem::prepare!(mem::Config::Io);
```

`Config::Io`: the chips stay at `$D000`, the BASIC and KERNAL ROMs go. The RAM under the KERNAL, `$E000` to
`$FFFF`, is free for the program then.

```rust
static WAVE: [u8; 256] = {
    let sine = fx::sine(20, 20);
    let mut w = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        w[i] = sine[2 * i % 256];
        i += 1;
    }
    w
};
```

Every second step of a sine, twice round: two waves over the 256 dots of the table, heights 0 to 40.

```rust
static NEXT: mem::ZeroPage<MemoryPointers> = mem::ZeroPage::new(MemoryPointers::new(0x0800, 0x2000));
static SCROLL: mem::ZeroPage<u8> = mem::ZeroPage::new(0);
static READY: mem::ZeroPage<u8> = mem::ZeroPage::new(0);
static SINCE: mem::ZeroPage<u8> = mem::ZeroPage::new(0);
```

What the main program and the interrupt share, in the zero page: the next value for `$D018`, the next fine
scrolling, whether they are ready, and the pictures since the last swap.

```rust
extern "C" fn below_screen() {
    let n = SINCE.get().saturating_add(1);
    if READY.get() != 0 && n >= 2 {
        vic::MEMORY.write(NEXT.get());
        vic::set_scroll_x(SCROLL.get());
        READY.set(0);
        SINCE.set(0);
    } else {
        SINCE.set(n);
    }
}
```

- The raster interrupt at line 252, below the band, in every picture.
- A picture is ready and two have passed: the new set and fine scrolling, both at once, so the VIC never shows
  half of each. `READY.set(0)` tells the main program.
- Else it counts. `saturating_add` stops at 255 instead of going round.

```rust
let area = mem::claim_under_kernal().region();
let mut scroller = fx::SineScroller::new(SETS, 6, 0x8000, &WAVE, MESSAGE, area);
```

- `claim_under_kernal`: the 8 KB under the KERNAL, for the scroller.
- `SineScroller::new`: a band of 6 rows in the two sets, the letters from the font at `$8000`, the wave, and a
  program for each sign of `MESSAGE`. Writing them takes about 20,000 cycles a letter, a third of a second.

```rust
let text: &[u8; 40] = LOOPED[first..first + 40].try_into().unwrap();
let scroll = 7 - fine;
scroller.draw(text, along.wrapping_add(scroll));
NEXT.set(VideoLayout::text(SCREEN, scroller.flip()).pointers());
SCROLL.set(scroll);
READY.set(1);
while READY.get() != 0 {}
```

- `draw`: the 40 letters into the set the VIC doesn't show, dot column `k` of column `c` at
  `wave[phase + 8c + k]`. `+ scroll` keeps the wave in its place while the letters move.
- `flip`: the set just drawn is the one to show next; `pointers()` makes the value for `$D018`.
- `READY.set(1)`, then wait until the interrupt has swapped: then the other set is free to draw into.

```rust
fine += 2;
if fine == 8 {
    fine = 0;
    first = if first + 1 == MESSAGE.len() { 0 } else { first + 1 };
}
along = along.wrapping_sub(1);
```

- 2 dots a picture, a letter every 4 pictures.
- `along` makes the wave travel one step a picture; a `u8` goes round at 256, as the table does.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| a program for each letter | written by the SDK at the start, into RAM | only the dots a letter has, no masks |
| drawing a picture | those programs | 16,000 to 27,000 cycles: one picture in two |
| swapping the sets | Rust, in a raster interrupt | below the screen, so the VIC never shows half a picture |
| the text and the wave | Rust | once per picture |

After the example `sine_scroller` of the SDK's `c64-fx`. More in the SDK: `docs/effects/sine.md`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `mem::prepare!(mem::Config::Io)` | the ROMs out, the chips in: RAM under the KERNAL |
| `mem::claim_under_kernal()` | that RAM, for the scroller's work area |
| `fx::SineScroller::new(sets, rows, font, &wave, letters, area)` | the band in two sets, and the letters' code |
| `scroller.show(screen, row)`, `shown()` | the band's codes into the screen; the set shown now |
| `scroller.draw(&text, phase)`, `flip()` | a picture into the hidden set; that set to be shown |
| `fx::sine(middle, amplitude)` | a sine of 256 steps, made while compiling |
| `mem::ZeroPage` | a variable in the zero page, for the interrupt and the main program |
| `Raster::new(line, f)`, `irq::set_rasters` | the raster table with `below_screen` |
| `vic::MEMORY`, `vic::set_scroll_x` | `$D018` and the fine scrolling |
| `irq::install`, `irq::set_kernal_tick(false)` | the SDK's interrupt, without the KERNAL's tick |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$8000`–`$87FF` | the font: a copy of the C64's characters |
| `$8800`–`$8BE7` | the screen: the band in rows 9 to 14, character 255 elsewhere |
| `$A000`–`$A7FF` | character set A |
| `$A800`–`$AFFF` | character set B |
| `$E000`–`$FFFF` | under the KERNAL: tables, the wave, the letters' code |

## Try this

- **One wave** instead of two: `WAVE` as `fx::sine(20, 20)` itself.
- **Faster letters**: 4 dots a picture instead of 2: the same work.
- **The KERNAL's tick** on again (`irq::set_kernal_tick(true)`): do 25 pictures a second still hold?
- **Lower case** in the message: how many different letters fit before the program stops?
