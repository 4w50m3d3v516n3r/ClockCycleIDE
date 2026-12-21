# A form in the terminal

The form of [A form](../form/README.md), in the terminal's look: labels with dots, fields to type into, and messages
below the panel for what can't be right. The fields, their rules and the variables are the same; only the look is new.

![What it shows](picture.png)

**What you learn here:** that a form belongs to the program and not to its look, how the terminal draws the same
fields, and what is different for the people at the keyboard.

## One form, two looks

The program says which fields there are, what each may hold and which rules it has. The look draws them: the desk
with boxes and buttons, the terminal with dots and lines. Two lines of the program are different:

![The same form on the desk and in the terminal, the two lines that differ, and a table of what is different for the people at the keyboard](pictures/looks.svg)

| | Desk | Terminal |
|---|---|---|
| Fields | up to 8 | up to 16; a label up to 13 characters, a field up to 23 |
| OK, `true` | F1, or the button | F1, or RETURN in the last field |
| Cancel, `false` | RUN/STOP, or the button | F3, or RUN/STOP |
| Empty places | a white box | a line at the bottom: `349.00______` |
| `bool` | a box with a tick | `/` for yes, `_` for no |
| Messages | below the fields | in row 22, below the panel |

The rest is the same: RETURN and the cursor keys up and down go from field to field, letters replace the old text,
cursor left first changes only a part, and the space bar and the cursor keys left and right change a choice or a
`bool`. The key bar says what works: `F1=OK F3=Cancel RETURN=Next`.

## How a row is made

Each field has a row of the panel, the first in the panel's row 1:

- the **label** in column 1, in the theme's colour for labels, cyan;
- **dots** in every second column, the last in column 15;
- the **field** from column 17, in the colour for fields, light red. Each empty place shows a line at its bottom, so
  people see how much fits: a `u16` has 5 places, `Money` 12, a `Text<24>` 23 (the screen ends there).

The cursor is a reversed character in the field.

## The program, piece by piece

```rust
let mut name = Text::<24>::new("Disk drive 1541-II");
let mut pieces = 4u16;
```

The variables, as in [A form](../form/README.md): the form shows their values first, and changes them.

```rust
let mut terminal = Terminal::open("STOCK 1.0");
let ok = terminal.form("Change an article", &mut [
    ui::checked("Name", &mut name, |n| !n.is_empty(), "Every article needs a name."),
    ui::choice("Kind", &mut kind, &KINDS),
    ui::field("Price", &mut price),
    ui::checked("In stock", &mut pieces, |n| *n <= 999, "The shelf has room for 999."),
    ui::field("Since", &mut since),
    ui::field("Special offer", &mut offer),
]);
```

- `Terminal::open` instead of `Desk::open`, and `terminal.form` instead of `desk.form`. The fields are the very same
  calls.
- `form` draws the panel itself, with this title.
- `ok`: `true` for F1 or RETURN in the last field, `false` for F3 or RUN/STOP. After `false` some variables can be new
  already: the form writes into them while people type.

```rust
terminal.window("Articles");
terminal.text(1, 2, if ok { "Changed:" } else { "Still the old one:" });
terminal.text(3, 2, &name);
keyboard::wait_key();
```

- `window` empties the panel, which the form had taken.
- `text(row, column, text)`: text in the panel, in the colour for text; the rest of the row is emptied.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `Terminal::open(name)` | switches to the terminal |
| `terminal.form(title, fields)` | the form in the panel; `true` for OK |
| `ui::field`, `ui::checked`, `ui::choice` | the fields, as on the desk |
| `terminal.window(title)` | an empty panel |
| `terminal.text(row, column, text)` | text in the panel |
| `keyboard::wait_key()` | waits for a key |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Try this

- **More fields**: the terminal has room for 16. Add `let mut shelf = 1u8;` and `ui::field("Shelf", &mut shelf)`,
  and a few more.
- **Both looks in one program**: [A shop on two drives](../shop/README.md) writes its forms once, for `impl Screen`,
  and chooses the look with one constant.
- **A long label**: `ui::field("Number of the shelf", &mut shelf)`. Where is it cut off?
- **In 80 columns**: `Terminal::open_wide("STOCK 1.0")` instead of `open`. How long can a field be now?
