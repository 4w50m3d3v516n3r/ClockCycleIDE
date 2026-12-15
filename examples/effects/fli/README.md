# FLI picture

A picture with colours of their own in every line: a photo converted in the image editor with the mode
**FLI**. Open `assets/sunset.picture.ron` to see it there.

![What it shows](picture.png)

## How it works

In multicolor bitmap mode each block of 4 × 8 dots has two colours from the screen memory, one from the
colour RAM and the background. The VIC reads the screen memory once in 8 lines, in a **bad line**. FLI
(*flexible line interpretation*) makes every line a bad line: in each line the program changes the
vertical scrolling, so that the VIC thinks a new row begins, and points it at another screen. With 8
screens, one for each line of a row, each block has its two colours for each line: 4 × 1 dots instead
of 4 × 8.

The price: in each forced bad line the VIC begins 3 characters too late to read their colours. The
leftmost 24 dots of each line but the first can't have colours of their own: FLI shows the line's
background there, light grey and others where the picture's colours are missing. That is the **FLI
bug**, the strip on the left. The image editor draws lines over it and keeps it so. The last three lines
keep the colours of the line above them: the VIC reads no new ones there.

## Timing

```text
line  43 ─── the interrupt; it gets ready and stable
line  51 ┬── from here each line:
         │     $D011: the scrolling of the next line → a bad line
         │     $D018: the next of 8 screens
         │     (each change in the same cycle of its line)
line 250 ┴── the picture is done
line 252 ─── from here a raster table could have its next entry (music, for example)
```

## Memory

| Address | What |
|---|---|
| `$C000`–`$DFFF` | 8 screens of 1000 colours |
| `$E000`–`$FF3F` | the dots |
| `$D800` | the colour RAM: one more colour for each block, the same in all lines |

That is all of `$C000` to `$FFFF`, so the program says `c64::main!(start, stack_top = 0xC000)`: its stack
lies below. The picture's file is loaded somewhere else and copied into place, with the screen off: a
program with FLI has about 28 KB for itself.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| two registers in each of 200 lines | the SDK's assembly (`c64-fx`) | in one exact cycle per line; a cycle late and the line shows the wrong colours |
| copying the picture into place | Rust, once | no hurry |

## Try this

- Convert another photo in the image editor, mode FLI, and build again.
- Compare it with the same photo in multicolor, as in the basic example `bitmap`.
- AFLI: hires FLI, two colours per 8 × 1 dots. The image editor has it as a mode too.
