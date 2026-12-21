# A desk with menus

A desk as GEOS had one: a bar of menus at the top, a window with the articles of a small shop, and a question
before something gets lost. Open a menu with RETURN, choose with the cursor keys, or press F1 to F7 at once.

![What it shows](picture.png)

**What you learn here:** how a program with menus waits for people and gets back what they chose, why the menus
are constants of your own type, how a window gets its rows, and how to ask before something is deleted.

## A desk, not a text screen

The SDK's `ui` has two looks for programs that work with records and forms: this **desk**, and a **terminal** (see
[A terminal](../terminal/README.md) and [A shop on two drives](../shop/README.md)). The desk is a picture of 320 × 200 dots in the VIC's bitmap
mode, black on white, with letters of different widths as in a book. The program doesn't draw any of it: it says
what is in the menus and in the window's rows, and `ui` draws.

![The desk with its menu bar, the program's name, the window and its rows, and where the desk lies in memory](pictures/parts.svg)

The picture lies where it costs the program nothing: its dots in the RAM under the KERNAL, its colours in the RAM
under the I/O chips. While a menu or a box is open, what it covers is kept from `$D400` to `$DFFF` and put back when
it closes. The text screen at `$0400` isn't seen meanwhile: a database can use it ([Stock in a database](../stock/README.md)).

## Menus, and what they give back

A menu is a title and its entries; an entry is a text, a key and an **action**: what your program does when it is
chosen. The actions are a type of your own, here an `enum`. `desk.choose(MENUS)` waits until somebody chooses, and
gives back the action of that entry. A `match` then does what it says.

![The loop with choose(), three ways to choose an entry, and the question of confirm() with "Cancel" chosen at first](pictures/choose.svg)

There are three ways to choose:

- **The keyboard**: RETURN, cursor down or `←` opens the first menu; the cursor keys go through it and to the other
  menus, RETURN chooses, RUN/STOP closes it.
- **The entry's key**, here F1 to F7, also while the menus are closed. Function keys are best for this: letters
  are for typing.
- **The pointer**: a joystick in port 2 or a 1351 mouse in port 1. It appears as soon as it moves; fire or the left
  button clicks.

Only the menus run while `choose` waits: the program goes on when something is chosen.

## A question before something gets lost

`desk.confirm(title, text, yes)` shows a box with two buttons, `yes` and "Cancel", and gives `true` only for `yes`.
"Cancel" is chosen at first, so RETURN pressed once too often deletes nothing. `desk.message(title, text)` has one
button, "OK": for what people must read before they go on.

## The program, piece by piece

```rust
#[derive(Clone, Copy)]
enum Action {
    Fill,
    Delete,
    About,
    End,
}
```

What somebody can choose. `Clone, Copy`: `choose` gives back a copy of the chosen entry's action.

```rust
const MENUS: &[Menu<Action>] = &[
    Menu::new("Stock", &[Entry::new("Delete the last ...", Key::F(1), Action::Delete), Entry::new("Fill it up again", Key::F(3), Action::Fill)]),
    Menu::new("Program", &[Entry::new("About ...", Key::F(5), Action::About), Entry::new("End", Key::F(7), Action::End)]),
];
```

- Two menus, each with two entries. `Entry::new(text, key, action)`.
- `const`: the menus are part of the program, as the SDK wants them. With `let` it doesn't compile: the entries
  must stay as long as the program runs.
- `Key::F(1)`: the function key F1. "..." in a text says, as usual, that a question comes before it is done.

```rust
const ARTICLES: [&str; 6] = ["Floppy disks, box of ten", "Joystick, two buttons", "Datasette 1530", "Printer ribbon MPS 801", "Disk drive 1541-II", "Colour monitor 1702"];
```

The shop's articles, one for each row of the window.

```rust
let mut count = ARTICLES.len();
let mut desk = Desk::open("Inventory");
desk.window("Articles");
```

- `count`: how many of them are still there.
- `Desk::open(name)` switches from the text screen to the desk, with the program's name at the right of the bar.
- `desk.window(title)` draws the window, empty. It is always at the same place, with room for 14 rows.

```rust
for (i, article) in ARTICLES.into_iter().enumerate() {
    desk.text(i as u8 + 1, 8, if i < count { article } else { "" });
}
```

- `desk.text(row, x, text)`: text in row 1 to 6, 8 dots from the window's left edge. It replaces what was in the row.
- `""` for the rows behind the last article: that empties them.

```rust
match desk.choose(MENUS) {
    Action::Delete if count == 0 => desk.message("Delete", "There is nothing left."),
    Action::Delete => {
        if desk.confirm("Delete", "Really delete the last article? Your customers may miss it.", "Delete") {
            count -= 1;
        }
    }
    Action::Fill => count = ARTICLES.len(),
    Action::About => desk.message("About", "A desk for the C64, written in Rust."),
    Action::End => return,
}
```

- `Action::Delete if count == 0`: a `match` arm with a condition. It comes first, so an empty window only gets a
  message.
- `return` ends `start`, and with it the program: the C64 goes back to BASIC.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `Desk::open(name)` | switches to the desk, with the program's name in the bar |
| `desk.window(title)` | an empty window with this title |
| `desk.text(row, x, text)` | text in a row of the window, `x` dots from its left edge |
| `Menu::new(title, entries)`, `Entry::new(text, key, action)` | the menus, as constants |
| `desk.choose(menus)` | waits until somebody chooses, and gives the entry's action |
| `desk.confirm(title, text, yes)` | a question: `true` for `yes`, `false` for "Cancel" |
| `desk.message(title, text)` | a box with a text and "OK" |
| `Key::F(n)` | a function key, for an entry |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$0400`–`$07FF` | the text screen: not seen while the desk is open |
| `$D000`–`$D3E7` | the desk's colours, in the RAM under the I/O chips |
| `$D400`–`$DFFF` | 3 KB for what an open menu or box covers |
| `$E000`–`$FF3F` | the desk's dots, in the RAM under the KERNAL |
| `$FF40`–`$FFBF` | the pointer's two sprites, behind the dots; the VIC shows them as sprites 0 and 1 |

## Try this

- **A third menu**: `Menu::new("Help", &[Entry::new("Keys ...", Key::F(8), Action::About)])`. Where does its title
  go?
- **A message of your own**: what fits into a box? Try a long text: up to 5 lines are shown, about 190 letters.
- **Restore one**: an entry "Bring one back" that adds 1 to `count`, but never more than `ARTICLES.len()`.
- **Without the confirm**: delete at once. Then press F1 three times. Is the question worth it?
