# Hello C64

The first program: text in colours, and the two colours that frame everything, the **border** and the
**background**.

![What it shows](picture.png)

## Why it works

The C64's text screen is memory. From `$0400` on, each of the 1000 bytes is one place on the screen,
row after row, 40 places to a row. The byte is the number of a **character**, not a letter: 1 is `a`,
32 a space, 160 a space the other way round, a full square. `println!` turns letters into these
numbers for you; for the squares the program writes the number itself.

The colour of each place is in a second block of memory, the **colour RAM** at `$D800`, one colour
for each place. A C64 has 16 colours, numbered 0 to 15. Square number 6 is there, too: blue on a
blue background, which nobody can see. That's why the names are light blue.

The border and the background are registers of the **VIC-II**, the C64's graphics chip, at `$D020`
and `$D021`. Writing one changes the whole screen at once.

## Memory

| Address | What |
|---|---|
| `$0400`–`$07E7` | the text screen: 1000 characters |
| `$D800`–`$DBE7` | the colour of each character |
| `$D020`, `$D021` | border, background |

## The SDK

| What | Does |
|---|---|
| `c64::main!(start)` | the program begins with `start` |
| `vic::BORDER`, `vic::BACKGROUND0` | the two registers; `.write(Color::Blue)` |
| `screen::clear`, `move_to`, `set_text_color`, `print!`, `println!` | text where the cursor is |
| `screen::cell(column, row)` | the number of a place, for the screen and the colour RAM |
| `mem::ram_write`, `color_ram::write` | a byte into the screen, a colour into the colour RAM |
| `keyboard::wait_key` | waits for a key |

## Try this

- Make the background black: which colour's name can't you read any more?
- Print the names in their own colour instead of the squares.
- Let the border change by itself every second: `vic::wait_frames(50)` waits 50 frames, one second
  on a European C64.
