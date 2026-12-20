# Hello C64

The first program: text in colours, and the two colours that frame everything, the **border** and the
**background**.

![What it shows](picture.png)

**What you learn here:** what the text screen is (memory, 1000 bytes), where a place's character and
its colour are, the 16 colours and their numbers, printing text, and waiting for a key.

## The screen is memory

The C64's text screen has **40 columns and 25 rows**: 1000 places. Each place shows one character,
and what it shows is a byte in memory:

- **Screen memory**, from `$0400`: one byte per place, the number of the **character**. Not a letter
  as you type it: 1 is `a`, 32 a space, 160 a full square.
- **Colour memory**, from `$D800`: one byte per place, its **colour**, 0 to 15.

The places are numbered row after row: row 0 is places 0 to 39, row 1 places 40 to 79, and so on.
So the place in column `c` and row `r` has the number **r × 40 + c**, and it is at `$0400` plus that
number in screen memory and at `$D800` plus that number in colour memory.

![The screen as this program fills it, and place (2, 5): number 202, at $04CA in screen memory and at $D8CA in colour memory](pictures/places.svg)

`println!` and `print!` do all of this for you: they turn letters into character numbers, write them
where the cursor is, and give them the text colour. For the squares the program writes the numbers
itself, to show how it works.

## The 16 colours

A C64 has 16 colours, numbered 0 to 15. The SDK names them in `Color`: `Color::Black` is 0,
`Color::LightGray` 15.

![The 16 colours with their numbers and names, and how 15 + 1 becomes 0 again](pictures/colours.svg)

The **border** and the **background** are not memory but registers of the **VIC-II**, the C64's
graphics chip: `$D020` and `$D021`. Writing one changes the whole picture at once. Square number 6 is
on the screen, too: blue on a blue background, which nobody can see. That's why the names are light
blue.

## The program, piece by piece

```rust
#![no_std]
#![no_main]
use c64::prelude::*;
c64::main!(start);
```

- `#![no_std]` and `#![no_main]`: the C64 has no operating system, so there is no standard library
  and no `main` of Rust's own.
- `use c64::prelude::*`: the SDK's usual names, here `vic`, `screen`, `mem`, `color_ram`, `keyboard`,
  `Color`, `print!` and `println!`.
- `c64::main!(start)`: the program begins with the function `start`. If it stops with an error, the
  SDK shows the message on a red screen.

```rust
static NAMES: [&str; 16] = [ ... ];
const SCREEN: u16 = 0x0400;
const SQUARE: u8 = 160;
```

- `NAMES`: the 16 names, in the order of the colours' numbers, so `NAMES[n]` is the name of colour `n`.
- `SCREEN`: where screen memory begins. `0x0400` is Rust's way of writing `$0400`, 1024.
- `SQUARE`: character 160. Characters 128 to 255 are 0 to 127 in reverse, with all dots swapped;
  32 is a space, so 128 + 32 = 160 is a space in reverse: a full square.

```rust
vic::BORDER.write(Color::LightBlue);
vic::BACKGROUND0.write(Color::Blue);
screen::set_text_color(Color::White);
screen::clear();
screen::move_to(14, 1);
println!("Hello, C64!");
```

- `vic::BORDER` is `$D020`, `vic::BACKGROUND0` is `$D021`. `.write` puts a colour into them.
- `set_text_color` chooses the colour of what is printed from now on; `clear` fills the screen with
  spaces in that colour and puts the cursor at the top left.
- `move_to(14, 1)`: column 14, row 1. "Hello, C64!" has 11 letters: 14 + 11 + 15 = 40, nearly the
  middle.
- `println!` prints and then moves the cursor to the start of the next row.

```rust
for n in 0..16u8 {
    let (column, row) = (2 + n / 8 * 19, 5 + n % 8 * 2);
    let place = screen::cell(column, row);
    mem::ram_write(SCREEN + place, SQUARE);
    mem::ram_write(SCREEN + place + 1, SQUARE);
    color_ram::write(place, Color::from_nibble(n));
    color_ram::write(place + 1, Color::from_nibble(n));
```

- `0..16u8`: `n` goes from 0 to 15. The `u8` says what kind of number it is: a byte.
- `n / 8` is 0 for colours 0 to 7 and 1 for 8 to 15: the left column is 2, the right one 2 + 19 = 21.
  `n % 8` is the rest, 0 to 7, times 2: rows 5, 7, 9 … 19, with an empty row between.
- `screen::cell(column, row)` is the place's number, `row * 40 + column`.
- `mem::ram_write(address, byte)` writes a byte into memory: the square, twice, side by side.
- `color_ram::write(place, colour)` writes the colour of a place. `Color::from_nibble(n)` turns the
  number `n` into the colour with that number.

```rust
    screen::move_to(column + 3, row);
    if n < 10 {
        print!(" ");
    }
    print!("{n} {}", NAMES[n as usize]);
}
```

- The number and the name, one place after the squares. Numbers below 10 get a space first, so the
  names stand in a straight line.
- `print!("{n} {}", …)`: `{n}` prints `n`, `{}` the next value, the name. `n as usize`: an index into
  an array must be a `usize`.

```rust
loop {
    keyboard::wait_key();
    let next = vic::BORDER.read() as u8 + 1;
    vic::BORDER.write(Color::from_nibble(next));
}
```

- `loop` repeats forever: a C64 program doesn't end.
- `keyboard::wait_key()` waits until a key is pressed. It returns which one; the program doesn't
  need to know.
- `vic::BORDER.read()` gives the border's colour, `as u8` its number. Plus 1 is the next colour; after
  15 that is 16, and `from_nibble` keeps only the lower 4 bits of it: 0, black.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `c64::main!` | the program begins with `start` |
| `vic::BORDER`, `vic::BACKGROUND0` | the registers of the border's and the background's colour, `$D020` and `$D021`; `.write`, `.read` |
| `screen::clear` | fills the screen with spaces, the cursor goes to the top left |
| `screen::set_text_color` | the colour of what is printed from now on |
| `screen::move_to` | puts the cursor at a column (0 to 39) and a row (0 to 24) |
| `print!`, `println!` | print text and numbers at the cursor; `println!` then goes to the next row |
| `screen::cell` | the number of a place: row × 40 + column |
| `mem::ram_write` | writes one byte into memory |
| `color_ram::write` | writes the colour of one place |
| `Color::from_nibble` | the colour with a number; only the lower 4 bits count |
| `keyboard::wait_key` | waits for a key and gives it |

In the editor, rest the mouse on a name to see the SDK's own description, or press F12 to go to it.
**Help > SDK Reference** has all of them.

## Memory

| Address | What |
|---|---|
| `$0400`–`$07E7` | the text screen: 1000 characters |
| `$D800`–`$DBE7` | the colour of each character |
| `$D020`, `$D021` | border, background |

## Try this

- **A black background**: `vic::BACKGROUND0.write(Color::Black)`. Which colour's name can't you read
  any more?
- **Names in their own colour**: before the `print!` in the loop, `screen::set_text_color(Color::from_nibble(n))`.
  Which names disappear now, and why?
- **A border that changes by itself**: replace `keyboard::wait_key()` by `vic::wait_frames(50)`, which
  waits 50 pictures: one second on a European C64.
- **Your name in the middle of the screen**: row 12, and the column so that it is centred: (40 minus
  the number of letters) / 2.
- **The whole character set**: `for i in 0..256u16 { mem::ram_write(SCREEN + i, i as u8); }` writes
  the numbers 0 to 255 into the first 256 places: the C64's characters, one after the other.
