# Raster bars

Bars of colour across the whole picture, colours that run through them, and a line of text that waves.
Nothing on the screen moves in memory: a list of changes tells the VIC new colours and a new scrolling
at certain lines, in every picture.

![What it shows](picture.png)

**What you learn here:** how the C64 draws its picture line by line, how rows of text and lines of the
picture relate (and why the program says `51 + TEXT_ROW * 8`), what a copper list is and which rules
it has, and how a program changes such a list 50 times a second.

## How the picture is drawn

The VIC, the C64's graphics chip, draws the picture as 312 horizontal **lines** (raster lines), one
after the other, from top to bottom, and starts again: 50 pictures a second on a PAL C64. The processor
can ask which line the VIC is at, and the VIC can interrupt it when it reaches a chosen line.

That is all this example needs. If the border's colour changes while the VIC is in line 70, everything
from line 70 down has the new colour, until the next change. Change it in every line, and each line has
its own colour: a **raster bar**.

![One picture, line by line: the bars at lines 70, 100 and 200, the waving text at 139 to 154, and where the main loop works](pictures/frame.svg)

Each line takes 63 cycles of the processor (64 microseconds). That is little: a routine that writes a
colour in every line must be ready for the next line in time, every time. The SDK has such routines,
written in assembly, and a **copper list** says which of them runs at which line.

## Rows of text and lines of the picture

Two kinds of numbers meet in this program, and they are easy to mix up:

| | counts | from | to | used by |
|---|---|---|---|---|
| **row** | rows of text, 8 lines high | 0 (top) | 24 (bottom) | `screen::move_to(column, row)` |
| **line** | lines of the picture | 0 (top of the picture) | 311 (bottom) | the copper list, `vic::wait_line` |

The screen with its 25 rows doesn't begin at line 0: above it is the border, lines 0 to 50. Row 0 is
lines 51 to 58, row 1 is lines 59 to 66, and so on: each row is 8 lines, because a character is 8 dots
high and each row of dots is one line.

![A character is 8 dots high; row r begins at line 51 + 8 × r; rows 11 and 12 are lines 139 to 154](pictures/rows.svg)

So the first line of a row is **51 + 8 × row**. That is exactly what the program writes:

```rust
const TEXT_ROW: u8 = 11;                            // the row where the text is printed
const TEXT_LINE: u16 = 51 + TEXT_ROW as u16 * 8;    // the same place in lines: 139
```

- **51**: the first line of the screen. Lines 0 to 50 are the border above it. (The VIC can be set to
  show 24 rows or to scroll the screen up and down; then the screen begins elsewhere. This program
  keeps the normal setting, as nearly every program does.)
- **8**: lines per row.
- **`as u16`**: the picture has 312 lines, more than a `u8` (0 to 255) can hold. `TEXT_ROW` is a `u8`,
  because rows only go to 24; it is made a `u16` before it is multiplied.
- `TEXT_ROW` is used twice: by `screen::move_to` to print the text there, and through `TEXT_LINE` by
  the wave, so that the wave is exactly where the text is.

## A bar

`copper::bar(70, colours)` is an entry of the list: at line 70 an interrupt begins, and in each of the
next lines it writes the next of the colours to the border (`$D020`) and the background (`$D021`),
exactly when the VIC begins that line. With 13 colours the bar is 13 lines high, lines 70 to 82. After
the last one both colours are what they were before: black.

**Colour cycling**: the main loop gives each bar 13 new colours in every picture, taken from the
28 colours of `RAINBOW`, each time from one place further on. The colours seem to run through the bar.

![The rainbow of 28 colours, the window of 13 that a bar shows, and how it moves one place on per picture](pictures/bar.svg)

```rust
let colors = |from: usize| -> &'static [Color] { &RAINBOW[from % 16..][..13] };
```

- `colors` is a closure: a small function inside `start`, which takes the place to begin at.
- `from % 16`: the remainder of the division by 16, so the place goes 0, 1, 2 … 15 and then 0 again,
  however large `time` gets.
- `[from % 16..]` is the rainbow from that place on, `[..13]` the first 13 of it. The largest place is
  15, and 15 + 13 = 28: the rainbow is exactly long enough.
- `&'static [Color]`: a slice of colours that lives as long as the program. The copper list keeps the
  slice and reads it in every picture, so it must not point at something that is gone later; `RAINBOW`
  is a `static`, so its parts are `'static` too.

The three bars get `colors(time)`, `colors(time + 5)` and `colors(time + 10)`: the same rainbow, each
five places further, so they don't look alike.

## The wave

`copper::wave(TEXT_LINE, dots)` changes the VIC's **fine scrolling** in each line: `$D016`, bits 0 to
2, says how many dots (0 to 7) the VIC pushes the picture to the right. Written anew in every line,
each line of the two rows has its own place, and the text waves.

![The table WAVE with 32 numbers, the 16 that each picture uses, and the 16 lines of the text, pushed by them](pictures/wave.svg)

- `WAVE` holds 32 numbers, two waves one after the other. A picture uses 16 of them, one for each line
  of two rows of text (2 × 8).
- `&WAVE[time / 2 % 16..][..16]`: like the colours, from a place that moves. `time / 2` moves it only
  every second picture, 25 times a second, so the wave runs calmly down the text.
- Every number must be 0 to 7. `copper::wave` checks that: in the list while the program is
  compiled, in `LIST.set` while it runs.

## The copper list and its rules

```rust
static LIST: Copper<4> = Copper::new([
    copper::bar(70, &STEEL),
    copper::bar(100, &STEEL),
    copper::wave(TEXT_LINE, &WAVE),
    copper::bar(200, &STEEL),
]);
```

- `Copper<4>`: a list of four entries. `static`: it lives as long as the program; the interrupts read
  it in every picture.
- The entries begin with `STEEL`, grey colours, and the whole `WAVE`: what the first picture shows,
  before the loop sets the rainbow.
- An interrupt can't start a routine at the last moment: it needs a few lines to get ready. So the
  list has **rules**, and `Copper::new` checks them while the program is compiled:

![The list as the example has it, the same with TEXT_ROW = 1, which breaks the rules, and a list that keeps them with the text at row 1](pictures/list.svg)

1. The entries go down the picture in the order of the list.
2. From one entry to the next there are at least 8 lines, one row of text.
3. Before a bar or a wave there are at least 10 lines, counted from the end of the entry before.

A list that breaks a rule doesn't compile: the message says which entry is too close. This is why
changing `TEXT_ROW` alone can make the program fail (see "Try this").

## The program, piece by piece

```rust
#![no_std]
#![no_main]
use c64::prelude::*;
use Color::*;
c64::main!(start);
```

- `#![no_std]` and `#![no_main]`: the C64 has no operating system, so there is no standard library
  and no `main` of Rust's own.
- `use c64::prelude::*`: the SDK's usual names, here `vic`, `screen`, `copper`, `Copper` and `Color`.
- `use Color::*`: the colours by their names alone, `Blue` instead of `Color::Blue`.
- `c64::main!(start)`: the program begins with the function `start`. If it ever stops with an error
  (a panic), the SDK shows the message on a red screen.

```rust
fn start() {
    vic::BORDER.write(Black);
    vic::BACKGROUND0.write(Black);
    screen::clear();
    screen::set_text_color(White);
    screen::move_to(9, TEXT_ROW);
    screen::print("Rust on the Commodore 64");
    ...
    LIST.start();
```

- `vic::BORDER` is the border's colour register (`$D020`), `vic::BACKGROUND0` the background's
  (`$D021`). Both black: the bars are the only colour.
- `screen::clear()` fills the screen with spaces; `set_text_color` chooses the colour of what is
  printed next; `move_to(9, TEXT_ROW)` puts the cursor in column 9 (of 0 to 39) and row 11; `print`
  writes the text there. The second line goes to `TEXT_ROW + 1` in light blue.
- `LIST.start()`: from now on the C64 works through the list in every picture, by itself. The first
  time it measures the C64 for a tenth of a second, to make the interrupts exact.

```rust
let mut time = 0usize;
loop {
    vic::wait_line(215);
    time = (time + 1) % 32;
    LIST.set(0, copper::bar(70, colors(time)));
    LIST.set(1, copper::bar(100, colors(time + 5)));
    LIST.set(2, copper::wave(TEXT_LINE, &WAVE[time / 2 % 16..][..16]));
    LIST.set(3, copper::bar(200, colors(time + 10)));
}
```

- `time` counts the pictures: 0, 1, 2 … 31, then 0 again. The colours repeat after 16 pictures
  (`% 16`), the wave after 32 (`/ 2 % 16`), so 32 is enough. Counting on forever would go wrong: on the
  C64 a `usize` has 16 bits, and the SDK's projects stop with a message when a number gets too big
  (`overflow-checks` in `Cargo.toml`). After 65,536 pictures, 22 minutes, `time += 1` would do that.
- `vic::wait_line(215)` waits until the VIC reaches line 215: below the last bar (200 to 212). From
  here to the next picture's line 59 no entry of the list runs, so the loop can change it without a
  picture ever showing half of the change.
- `LIST.set(index, entry)` replaces entry number `index` (the first is 0) while the list runs. The
  lines stay the same; only the colours and the wave's start are new. `set` checks the rules, too.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `vic::BORDER`, `vic::BACKGROUND0` | the registers of the border's and the background's colour, `$D020` and `$D021` |
| `screen::clear` | fills the screen with spaces, the cursor goes to the top left |
| `screen::set_text_color` | the colour of what is printed from now on |
| `screen::move_to` | puts the cursor at a column (0 to 39) and a row (0 to 24) |
| `screen::print` | writes text at the cursor |
| `Copper::new` | a copper list; checks its rules while the program is compiled |
| `copper::bar` | an entry: one colour per line for border and background, from a line on |
| `copper::wave` | an entry: one fine scrolling (0 to 7 dots) per line, from a line on |
| `Copper::start` | the C64 works through the list in every picture from now on |
| `Copper::set` | replaces one entry while the list runs |
| `vic::wait_line` | waits until the VIC draws a certain line |

In the editor, rest the mouse on a name to see the SDK's own description, or press F12 to go to it.
**Help > SDK Reference** has all of them.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the bars and the wave, line by line | the SDK's assembly (`c64lib-copper64`) | a write in the wrong cycle moves the edge of a colour; compiled code can't promise cycles |
| the stable start of each interrupt | the SDK's assembly (`c64-irq`) | an interrupt begins up to 7 cycles late; it waits that out |
| which colours, where, how they move | Rust, once per picture | there is time: from line 215 to line 59 of the next picture |

Every eighth line of the screen is a **bad line**: the VIC takes 40 of its 63 cycles to read the next
row of characters, and the processor has only 23 left. The SDK's routines are counted to the cycle so
that they fit into those lines too.

## Try this

- **Move the text to the top, row 1.** Change `TEXT_ROW` to `1` and build: it doesn't compile. The
  wave would now be lines 59 to 74, but it is the third entry, after the bar at line 100 (rule 1),
  and it runs into the bar at line 70 (rule 3). Move the wave to the front of the list and the bars
  below it, for example to lines 100, 130 and 200, and change the numbers in `LIST.set` to match:
  entry 0 is now the wave, entries 1 to 3 the bars.
- **A fourth bar.** It needs 23 lines of room: 13 for itself and 10 before it. Make it `Copper<5>`,
  give it a place between two others, and a `LIST.set` in the loop.
- **Faster or slower colours.** `colors(time * 2)` runs them twice as fast. `colors(time / 4)` runs
  them a quarter as fast; then `time` must count further before it begins at 0 again, to 64 (`% 64`),
  or the colours jump.
- **A smoother rainbow.** After place 15 the bar jumps back to place 0, and you can see a small jump.
  It disappears if the colours repeat after 16 places: `RAINBOW[i]` the same as `RAINBOW[i + 16]`
  for each `i`. Design such a rainbow of 28 colours.
- **A different wave.** The numbers in `WAVE` can't be more than 7; try a steeper wave from 0 to 7
  and back, or one that only goes one way: that slants the text.
- **Bars that move up and down**, as in the basic example `raster`: change the line in `copper::bar`
  in the loop. Keep the rules: `set` stops the program if two entries get too close.
