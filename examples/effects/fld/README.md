# FLD: flexible line distance

A logo falls and bounces, and not a byte of it moves in memory: the VIC is told to begin its rows of
text later. The text below it stays where it is.

![What it shows](picture.png)

## How it works

The VIC begins a new row of text in a line where the lowest 3 bits of the line number are the same as
the vertical fine scrolling (`$D011`, bits 0 to 2). Change the scrolling in every line before that
happens, and the VIC begins no row at all: it draws empty lines, a **gap**, and all rows below come
later.

Two gaps: one above the logo, 0 to 40 lines, and one below it, 40 lines minus the first. Together they
are always 40 lines, so the rows below the logo begin where they always do. After the gaps the
scrolling is wrong for the rest of the picture; an entry at line 258 puts it back to 3.

## Timing

```text
line  51 ░░░ gap 1: 0 to 40 lines, the scrolling changed in each
         ▓▓▓ the logo: rows 0 to 4, 40 lines
         ░░░ gap 2: 40 lines minus gap 1
line 131 ─── row 5 and below: where they always are
line 251 ─── main program: the next picture's gaps
line 258 ─── vertical scrolling back to 3
```

## The code

```rust
static LIST: Copper<3> = Copper::new([
    fx::fld(ROW_0, 0),                     // the gap above the logo
    fx::fld(ROW_0 + LOGO_LINES, GAPS),     // the gap below it
    copper::scroll_y(258, 3),              // the scrolling as it was, for the next picture
]);

let gap = HEIGHT[time % HEIGHT.len()];
LIST.set(0, fx::fld(ROW_0, gap));
LIST.set(1, fx::fld(ROW_0 + gap as u16 + LOGO_LINES, GAPS - gap));
```

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the scrolling in each line of a gap | the SDK's assembly (`c64-fx`, `asm/fld.s`) | each write must come before the VIC compares, in every line |
| how big the gaps are | Rust | once per picture |

FLD needs no exact cycle: anywhere in the line before the VIC's comparison will do. Sprites don't
disturb it.

## Try this

- Only one gap, without the second: the text below bounces with the logo.
- `fx::line_crunch`: the opposite, rows squeezed to one line each, and the screen moves up.
- A bounce that gets lower each time, as a ball's.
