# Flexible line distance

A logo bounces, and not a byte of it moves in memory: the VIC is told to begin its rows of text later.

![What it shows](picture.png)

**What you learn here:** when the VIC begins a row of text (the bad line), how changing the vertical
scrolling in every line stops it and leaves a gap, how two gaps move one part of the screen and keep the
rest in place, and why the scrolling must be put back for the next picture.

## How it works

The VIC begins a new row of text in a line where the lowest 3 bits of the line number are the same as
the vertical fine scrolling (`$D011`, bits 0 to 2). Change the scrolling in every line before that
happens, and the VIC begins no row at all: it draws empty lines, a **gap**, and all rows below come
later.

![Twelve lines around line 51: without FLD a row begins at 51 and 59; with a gap of 6 lines only at 57](pictures/lines.svg)

Two gaps: one above the logo, 0 to 40 lines, and one below it, 40 lines minus the first. Together they
are always 40 lines, so the rows below the logo begin where they always do in this program, 40 lines
lower than without the gaps. After the gaps the scrolling is wrong for the rest of the picture; an entry
at line 258 puts it back to 3.

![The picture with the logo bouncing: gap 1 above it, gap 2 below it, the rows below in place](pictures/gaps.svg)

## The program, piece by piece

```rust
static LOGO: [&str; 5] = [
    "#### #   #  #### #####",
    "#  # #   # #       #  ",
    "#### #   #  ###    #  ",
    "# #  #   #     #   #  ",
    "#  #  ###  ####    #  ",
];
```

The letters R, U, S and T, drawn as text: each `#` becomes a full square on the screen, in rows 0 to 4.

```rust
const GAPS: u8 = 40;
const ROW_0: u16 = 51;
const LOGO_LINES: u16 = 40;
```

- `GAPS`: both gaps together, 40 lines.
- `ROW_0`: the line where row 0 begins, with the usual vertical scrolling of 3.
- `LOGO_LINES`: the logo's height, 5 rows of 8 lines.

```rust
static HEIGHT: [u8; 32] = [0, 0, 1, 3, 5, 8, 11, 15, 19, 23, 28, 33, 38, 40, 38, 33, 28, 23, 19, 15, 11, 8, 5, 3, 1, 0, 0, 0, 0, 0, 0, 0];
```

The gap above the logo in 32 pictures: it falls faster and faster (1, 2, 2, 3, 3, 4 ... lines more each
picture), bounces at 40 and rises slower and slower, then rests for 7 pictures.

```rust
static LIST: Copper<3> = Copper::new([
    fx::fld(ROW_0, 0),
    fx::fld(ROW_0 + LOGO_LINES, GAPS),
    copper::scroll_y(258, 3),
]);
```

- `fx::fld(line, lines)`: a gap of `lines` lines from `line` on. 0 lines does nothing: the first gap at
  the start.
- The second gap begins below the logo and is 40 lines.
- `copper::scroll_y(258, 3)`: below the picture, the vertical scrolling back to 3 for the next one.

```rust
for (row, (text, color)) in LOGO.iter().zip(LOGO_COLORS).enumerate() {
    for (column, c) in text.bytes().enumerate() {
        if c == b'#' {
            let place = screen::cell(9 + column as u8, row as u8);
            mem::ram_write(0x0400 + place, 160);
            color_ram::write(place, color);
        }
    }
}
```

- `zip` puts each row of text beside its colour; `enumerate` counts the rows.
- `text.bytes()`: the row's characters as bytes; `enumerate` counts the columns.
- `160` is a full square, from column 9 on: the logo is 22 wide and stands in the middle.

```rust
let mut time = 0usize;
loop {
    vic::wait_line(251);
    time = (time + 1) % HEIGHT.len();
    let gap = HEIGHT[time];
    LIST.set(0, fx::fld(ROW_0, gap));
    LIST.set(1, fx::fld(ROW_0 + gap as u16 + LOGO_LINES, GAPS - gap));
}
```

- Below the picture, the next picture's gaps.
- `time` counts 0 to 31 and again; `% HEIGHT.len()` keeps it inside the table. (Counting on forever would
  go wrong: on the C64 a `usize` has 16 bits, and after 22 minutes `time + 1` would stop the program.)
- The first gap is `gap` lines; the logo begins `gap` lines later, and so does its end, where the second
  gap begins, `40 - gap` lines.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the scrolling in each line of a gap | the SDK's assembly (`c64-fx`, `asm/fld.s`) | each write must come before the VIC compares, in every line |
| how big the gaps are | Rust | once per picture |

FLD needs no exact cycle: anywhere in the line before the VIC's comparison will do. Sprites don't
disturb it.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `fx::fld(line, lines)` | an entry: a gap of `lines` empty lines from `line` on |
| `copper::scroll_y(line, value)` | an entry: the vertical scrolling from this line on |
| `Copper::new`, `start`, `set` | the list of changes, see the example *bars* |
| `vic::wait_line` | waits until the VIC draws a certain line |
| `screen::cell`, `mem::ram_write`, `color_ram::write` | the logo's squares |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$D011` bits 0–2 | the vertical scrolling: where the VIC begins its rows |
| `$0400`–`$04DB` | rows 0 to 4 of the screen: the logo, never moved |
| `$3FFF` | the VIC shows this byte in a gap, as a pattern of black dots: on black nobody sees them (`fx::clean_gaps` makes it 0) |

## Try this

- **One gap**: take the second one out (`Copper<2>`, and the `set(1, …)` and the index of `scroll_y`):
  the text below bounces with the logo.
- **Line crunch**: `fx::line_crunch` is the opposite, rows squeezed to one line each, and the screen moves up.
- **A lower bounce each time**, as a ball's: a longer `HEIGHT` with smaller jumps.
- **A gap in the middle of the text**: move the logo to rows 10 to 14 and its gaps with it.
