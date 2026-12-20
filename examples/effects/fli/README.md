# FLI picture

A picture with colours of their own in every line: a photo converted in the image editor with the mode
**FLI**. Open `assets/sunset.picture.ron` to see it there.

![What it shows](picture.png)

**What you learn here:** where a multicolour picture keeps its colours, what a bad line is, how changing
two registers in every line gives each line colours of its own, what that costs (the FLI bug, two thirds
of the processor, all of the last 16 KB), and why the program moves its stack.

## How it works

In multicolor bitmap mode each block of 4 × 8 dots has two colours from the screen memory, one from the
colour RAM and the background. The VIC reads the screen memory once in 8 lines, in a **bad line**. FLI
(*flexible line interpretation*) makes every line a bad line: in each line the program changes the
vertical scrolling, so that the VIC thinks a new row begins, and points it at another screen. With 8
screens, one for each line of a row, each block has its two colours for each line: 4 × 1 dots instead
of 4 × 8.

![A field of the sunset, 4 dots and 8 lines, with the screen byte of each line, its background and the colour RAM](pictures/block.svg)

The price: in each forced bad line the VIC begins 3 characters too late to read their colours. In the
leftmost 24 dots of each line but the first only the line's background comes out right; other colours
become light grey or something else. That is the **FLI bug**, the strip on the left. The image editor
draws lines over it and gives its dots the line's background. The last three lines keep the colours of
the line above them: the VIC reads no new ones there.

![Lines 51 to 59 and 247 to 250 with the two registers, one line in cycles, and the memory](pictures/trick.svg)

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

## The program, piece by piece

```rust
c64::main!(start, stack_top = 0xC000);
```

A Rust program's stack grows down from `$D000`, normally. The picture needs all of `$C000` to `$FFFF`, so
the stack begins below it, and the program has 4 KB less. Without this line `show()` stops the program with
a message that says so.

```rust
assets::sunset::PICTURE.show();
loop {}
```

- `PICTURE` comes from `assets/sunset.picture.ron`: the IDE writes it into the program as an FLI Graph
  file, 17,474 bytes: a background for each line, the colour RAM, 8 screens and the dots.
- `show()` copies the picture into place, with the screen off for about 22 pictures, switches the VIC to
  it and starts the raster table with FLI's entry (`fx::fli()`).
- `loop {}`: the interrupt does all of the work from now on. A program with more to do does it here, in
  the third of the time that is left.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| two registers in each of 200 lines | the SDK's assembly (`c64-fx`) | in one exact cycle per line; a cycle late and the line shows the wrong colours |
| copying the picture into place | Rust, once | no hurry |

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `c64::main!(start, stack_top = 0xC000)` | the program's start, with its stack below the picture |
| `assets::sunset::PICTURE.show()` | the picture in place, and the raster table with `fx::fli()` |
| `fx::Fli` | an FLI or AFLI picture from the bytes of its file; `PICTURE` holds one |
| `fx::fli()` | the entry of the raster table that tricks the VIC in lines 43 to 250 |
| `irq::start_stable_timer`, `irq::set_rasters` | what `show()` calls to start it |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$C000`–`$DFFF` | 8 screens of 1000 colours |
| `$E000`–`$FF3F` | the dots |
| `$D800` | the colour RAM: one more colour for each block, the same in all lines |

That is all of `$C000` to `$FFFF`, so the program says `c64::main!(start, stack_top = 0xC000)`: its stack
lies below. The picture's file is loaded somewhere else and copied into place, with the screen off: a
program with FLI has about 28 KB for itself.

## Try this

- **Another photo**: convert it in the image editor, mode FLI, and build again.
- **Compare**: the same photo in multicolor, as in the basic example *bitmap*. Where does FLI win?
- **AFLI**: hires FLI, two colours per 8 × 1 dots. The image editor has it as a mode too, and `show()` takes it.
- **Music beside it**: a raster table of your own with `fx::fli()` first and the music from line 252, and
  `PICTURE.place()` instead of `show()`.
