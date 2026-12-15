+++
id = "screen-memory"
title = "The screen is memory"
sdk = "0.1"
requires = ["first-program"]
minutes = 20
+++

What you see on the C64's screen is 1000 bytes of memory, from $0400 on: one byte for each of the
40 × 25 places, row after row. The VIC reads them 50 times a second and draws the character each byte
names. Write another byte there, and the next picture shows another character.

## Places and their addresses

The place in column `c` of row `r` is byte `r × 40 + c` of the screen. `screen::cell(column, row)` works
that out for you, and the address is the screen's beginning plus that place:

```rust
    let place = screen::cell(0, 5);
    mem::ram_write(SCREEN + place, SQUARE);
```

The bytes aren't letters as a PC knows them, but *screen codes*: 1 is A, 2 is B, 32 a space, and 160 a
full square, which is a space shown the other way round.

## Where is it?

```quiz
ask = "value"
question = "At which address is the place in column 3 of row 2? Rows and columns count from 0."
code = "SCREEN = $0400, 40 places in a row"
answer = 0x0453
why = "Row 2 begins 2 × 40 = 80 places after the screen's beginning, and column 3 is 3 places further: $0400 + 83 = $0453, which is 1107."
```

## Colours of their own

Each place has a colour too, in the *colour RAM* from $D800 on, in the same order as the screen. Only
the lower 4 bits of each byte are there: a colour from 0 to 15. `color_ram::write(place, colour)` writes
it, with the same place as for the screen:

```rust
    color_ram::write(place, Color::White);
```

## Your turn

The program draws one white square at the beginning of row 5. Change it so that **ten yellow squares**
stand in row 5, in columns 0 to 9, and nothing else in that row.

A `for` loop over the columns does it: `for column in 0..10 { ... }` runs its body for 0, 1, ... 9.

```exercise
hints = [
    "Put the three lines that draw the square into a loop: for column in 0..10 { ... }, with screen::cell(column, 5).",
    "Color::Yellow is the colour; color_ram::write needs the same place as the screen.",
]
```
