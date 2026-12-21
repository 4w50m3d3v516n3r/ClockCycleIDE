# A terminal

A program's main panel in the look of the big computers of the time: the menus in an action bar at the top, a panel
with the shop's figures, a command line, and the function keys at the bottom. People choose with a function key, from
the menus, or by typing a command.

![What it shows](picture.png)

**What you learn here:** what the terminal's parts are and which function writes into which, three ways to choose
one thing, and how the same menus as on the desk work in another look.

## The other look

The SDK's `ui` has two looks for the same kind of program: the **desk** ([A desk with menus](../desk/README.md)) and
this **terminal**. The menus, forms and lists are the same in both; a program uses one of them at a time. The terminal
is the C64's own text screen at `$0400`, with the lower-case letters of its ROM: it costs the program no memory, and
the RAM under the KERNAL stays free for pictures, music and code.

![The terminal with its action bar, the panel's title, the panel's rows, the message row, the command line and the keys](pictures/parts.svg)

The screen has the same parts all the time, from the top:

| Row | Part | Written by |
|---|---|---|
| 0 | the **action bar**: the menus' titles, and the program's name at the right | `choose`, `Terminal::open` |
| 1 | a dashed line | |
| 2 | the **panel's title** | `window` |
| 3 to 21 | the **panel**: its rows 0 to 18 | `text`, `write`, `note`, or a form or list |
| 22 | a row for **messages** | `say` |
| 23 | the **command line**, `Command ===>` | what people type |
| 24 | the **keys** that work now: `F1=Help F3=End ...` | `choose` |

## Three ways to choose

`terminal.choose(MENUS)` waits, as `desk.choose` does, and gives the action of what was chosen. It doesn't matter how:

![The menu "Stock" open, an unknown command with its message, the function keys, and the three colour themes](pictures/ways.svg)

- **The menus**: `←`, cursor up, or RETURN on an empty command line opens the first one. The cursor keys go through it
  and to the others; RETURN or the entry's number chooses, RUN/STOP closes.
- **A command**: people type the first word of an entry and press RETURN: `new`, `CHANGE`, `Print` or `end`. Small or
  capital letters are the same. A word that no entry has gives a message, and nothing happens.
- **A function key**: the key bar shows each entry that has one. Letters can't be an entry's key here: they belong to
  the command line.

The pointer works too, with a joystick in port 2 or a 1351 mouse in port 1: a click at a title, an entry, or at
`F6=Print` in the key bar.

## The program, piece by piece

```rust
const MENUS: &[ui::Menu<Action>] = &[
    ui::Menu::new("Stock", &[
        ui::Entry::new("New article", Key::F(5), Action::New),
        ui::Entry::new("Change ...", Key::F(7), Action::Change),
        ui::Entry::new("End", Key::F(3), Action::End),
    ]),
    ui::Menu::new("Print", &[ui::Entry::new("Print the list", Key::F(6), Action::Print)]),
    ui::Menu::new("Help", &[ui::Entry::new("Help", Key::F(1), Action::Help)]),
];
```

- Three menus, made as on the desk. The order of the menus is the order of the titles in the action bar.
- The key bar shows the keys in their order, F1 first: `F1=Help F3=End F5=New F6=Print F7=Change`. It takes the first
  word of each entry.
- The commands are the first words, too: `new`, `change`, `end`, `print` and `help`.

```rust
fn line(terminal: &mut Terminal, row: u8, label: &str, value: &str) {
    terminal.write(row, 1, label, Color::Cyan);
    terminal.write(row, 22, value, Color::White);
}
```

- A helper of the program: a label with its dots in column 1, and the value in column 22, as the terminals of the big
  computers showed them.
- `write(row, column, text, colour)`: text in a colour of your choice, written over what is there; the rest of the
  row stays. `text(row, column, text)` would empty the rest of the row.

```rust
let mut terminal = Terminal::open("STOCK 1.0");
terminal.window("Inventory - Main Panel");
line(&mut terminal, 1, "Shop . . . . . . . .", "Commodore Corner");
```

- `Terminal::open(name)` switches the screen to the terminal, with the name at the right of the action bar.
- `window(title)` empties the panel and gives it this title.
- Row 1 of the panel is the screen's row 4.

```rust
terminal.note(6, 1, "Choose with a function key, from the");
terminal.write(9, 3, "NEW     a new article", Color::Yellow);
```

- `note`: as `write`, in the theme's colour for hints, green.
- `Color::Yellow`: a colour of the program's own, for what people can type.

```rust
match terminal.choose(MENUS) {
    Action::Help => terminal.message("Help", "Each panel says what you can do. F3 or END always goes back."),
    Action::End => break,
    Action::New | Action::Change | Action::Print => terminal.say("Not in this example."),
}
```

- `message(title, text)`: a box in the middle of the screen until RETURN, the space bar, RUN/STOP or `←`. Afterwards
  everything looks as before.
- `say(text)`: a message in row 22 at once, without waiting. It stays until the next one, or until the panel changes.
- `break` leaves the loop, and `start` ends: BASIC comes back.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `Terminal::open(name)` | switches to the terminal, with the name in the action bar |
| `terminal.window(title)` | an empty panel with this title |
| `terminal.write(row, column, text, colour)` | text in a colour, over what is there |
| `terminal.note(row, column, text)` | a hint, in the theme's colour for notes |
| `terminal.choose(menus)` | waits for a choice: function key, menu or command |
| `terminal.message(title, text)` | a box with a text and "OK" |
| `terminal.say(text)` | a message below the panel, without waiting |
| `ui::Menu::new`, `ui::Entry::new` | the menus, as on the desk |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$0400`–`$07E7` | the terminal: the C64's text screen |
| `$D800`–`$DBE7` | a colour for each character |
| `$0380`–`$03FF` | the pointer's two sprites, in the tape buffer; the VIC shows them as sprites 0 and 1 |

The VIC takes the letters from the ROM's lower-case set; SHIFT and C= don't switch to the other set while the terminal
is open.

## Try this

- **Green on black**: `terminal.set_theme(ui::Theme::GREEN);` after `open`, or `ui::Theme::AMBER`.
- **A new command**: a menu "Find" with an entry `Entry::new("Find ...", Key::F(2), Action::Find)`. What does the key
  bar show, and which word is the command?
- **A message**: `terminal.say("Saved.")` for `Action::Print`. When does it go away?
- **80 columns**: [80 columns](../terminal-wide/README.md) shows the same panel twice as wide.
