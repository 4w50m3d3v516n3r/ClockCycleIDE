# Sine scroller

A line of text runs along a wave, and the letters bend with it: each of the 320 columns of dots rides at its
own height. Smoother than [DYCP](../dycp/README.md), where a letter moves as a whole.

![What it shows](picture.png)

## How it works

The band is the same as DYCP's: 6 rows in which every place has a character of its own, so a column of the
screen is a strip of 48 bytes. But now each of a letter's 8 columns of dots goes to its own height.

At the start, `fx::SineScroller` writes a little program for each letter of the message: for every dot the
letter has, one store to the right place of the strip, about 420 cycles a letter whatever the wave. The programs
live in the 8 KB of RAM under the KERNAL, which the program switches off (`mem::prepare!(mem::Config::Io)`).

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

## The code

```rust
let mut scroller = fx::SineScroller::new(SETS, 6, 0x8000, &WAVE, MESSAGE, area);

        scroller.draw(text, along.wrapping_add(scroll));
        NEXT.set(VideoLayout::text(SCREEN, scroller.flip()).pointers());
        READY.set(1);
        while READY.get() != 0 {}
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| a program for each letter | written by the SDK at the start, into RAM | only the dots a letter has, no masks |
| drawing a picture | those programs | 16,000 to 27,000 cycles: one picture in two |
| swapping the sets | Rust, in a raster interrupt | below the screen, so the VIC never shows half a picture |
| the text and the wave | Rust | once per picture |

After the example `sine_scroller` of the SDK's `c64-fx`. More in the SDK: `docs/effects/sine.md`.

## Try this

- One wave instead of two: `WAVE` as `fx::sine(20, 20)` itself.
- 4 dots a picture instead of 2: faster letters, the same work.
- The KERNAL's tick on again (`irq::set_kernal_tick(true)`), and see whether 25 pictures a second still hold.
