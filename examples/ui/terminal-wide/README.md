# 80 columns

The terminal of [A terminal](../terminal/README.md) with 80 columns on a C64, as on the big terminals: the same main
panel, with room for a second column of figures. The letters are 4 dots wide.

![What it shows](picture.png)

**What you learn here:** how the C64 shows 80 columns although its text screen has 40, what that costs in memory
and time, and why a word in another colour should begin in an even column.

## A picture instead of the text screen

The C64's text screen has 40 columns of 8 × 8 dots. For 80, `Terminal::open_wide` draws the terminal into a picture of
320 × 200 dots in the VIC's bitmap mode, with letters only 4 dots wide, drawn for the SDK. Everything else works as in
40 columns: the menus, the command line, the keys, forms and lists. Only the columns go up to 79.

![The terminal in 80 columns, where its parts lie in memory, magnified cells with two characters each, and how long a character takes](pictures/wide.svg)

The picture lies where the desk's lies, so it costs the program little memory:

- its **dots** at `$E000`–`$FF3F`, in the RAM under the KERNAL;
- a **colour** for each cell of 8 × 8 dots at `$D000`–`$D3E7`, in the RAM under the I/O chips;
- the **letters**, unpacked from 512 bytes of the program into the text screen at `$0400`, which the VIC doesn't show
  now;
- what menus and boxes cover at `$D400`–`$DFFF`, 9 bytes for each two characters.

The code that draws the letters makes the program about 3.4 KB bigger than with `Terminal::open`.

## Two characters in a cell

The VIC gives each cell of 8 × 8 dots one colour for its dots. In 80 columns a cell holds two characters, so both have
the same colour: a character in another colour colours its neighbour too. Hence the rule: **begin a word in another
colour in an even column, with a space in front of it.** The program's `line` does that: the labels end in column 21,
the values begin in column 24.

## How long it takes

A character takes about 330 cycles, a whole row of 80 about 26,000: more than a frame, which has 19,656. 19 full rows
take half a second. Drawing switches the KERNAL out to reach the dots under it, but after every two
characters it lets interrupts in: music and the KERNAL's clock go on.

## The program, piece by piece

```rust
let mut terminal = Terminal::open_wide("STOCK 1.0");
terminal.window("Inventory - Main Panel");
```

`open_wide` instead of `open`: that is all it takes. The panel's title stands in the middle of 80 columns.

```rust
fn line(terminal: &mut Terminal, row: u8, column: u8, label: &str, value: &str) {
    terminal.write(row, column, label, Color::Cyan);
    terminal.write(row, column + 22, value, Color::White);
}
```

The helper of [A terminal](../terminal/README.md), with a column to begin in: the label from `column`, the value 22
columns further. With an even `column`, the value begins in an even column too.

```rust
line(&mut terminal, 1, 2, "Shop . . . . . . . .", "Commodore Corner");
line(&mut terminal, 1, 42, "Drive  . . . . . . .", "8, 1541-II");
```

Two columns of figures in one row: from column 2, and from column 42.

```rust
terminal.write(12, 2, "Small letters, CAPITALS, the digits 0123456789", Color::LightGray);
```

All the characters the letters for 80 columns have, to see how they look in 4 dots.

```rust
ui::Entry::new("Find ...", Key::F(2), Action::Find),
```

One entry more than in 40 columns: the key bar has room for it, `F2=Find`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `Terminal::open_wide(name)` | the terminal in 80 columns |
| `terminal.window(title)` | an empty panel |
| `terminal.write(row, column, text, colour)` | text in a colour; columns 0 to 79 |
| `terminal.note(row, column, text)` | a hint |
| `terminal.choose(menus)` | waits for a choice |
| `terminal.message(title, text)` | a box, 48 columns wide here |
| `terminal.say(text)` | a message below the panel |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$0400`–`$07FF` | the letters, 4 × 8 dots |
| `$D000`–`$D3E7` | the colours of the cells, under the I/O chips |
| `$D400`–`$DFFF` | what menus and boxes cover |
| `$E000`–`$FF3F` | the dots, under the KERNAL |
| `$FF40`–`$FFBF` | the pointer's two sprites |

A SID tune that plays from `$E000` or above, or a part of the program under the KERNAL, can't be used with it: the
program stops with a message.

## Try this

- **Odd and even**: `terminal.write(1, 25, "!", Color::Red)`. Which character turns red with it?
- **Wider forms**: a form in 80 columns has fields of up to 63 characters. Make the form of
  [A form in the terminal](../terminal-form/README.md) with `open_wide`.
- **How long?**: fill all 19 rows of the panel with text, and count the frames with `irq::frames()` before and after.
