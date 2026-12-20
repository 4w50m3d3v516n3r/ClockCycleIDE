# Smooth scroller

One line of text glides from the right to the left, a dot in each picture, while the rest of the
screen stands still. The demo scene's oldest effect.

![What it shows](picture.png)

**What you learn here:** how the VIC moves the screen by single dots, how a copper list gives one row a
movement of its own, how 7 dots of fine scrolling and one step of the characters make an endless glide,
and why the colours don't move with the letters.

## How it works

The VIC can move the whole screen 0 to 7 dots to the right (`$D016`, bits 0 to 2). The scroller's row
gets its own value with a copper list: two lines above it the fine scrolling becomes the scroller's, two
lines below it 0 again. So only this row moves.

![The whole picture, and the lines around the scroller's row larger, with the list's two entries](pictures/frame.svg)

7, 6, 5 ... 0 dots: then the row's characters move one place to the left in memory, the next
character of the text comes in at the right, and the fine scrolling begins at 7 again. That is
`Scroller::advance`: it gives the fine scrolling, and moves the characters when it is time.

![Ten pictures of advance(1): the fine scrolling, the row as it is seen, and its characters in memory](pictures/steps.svg)

The colours don't move with the characters: they belong to the places. That is why the letters get
darker at both edges.

## The program, piece by piece

```rust
const ROW: u8 = 20;
const FIRST_LINE: u16 = 51 + ROW as u16 * 8;
```

The scroller's row, and its first line: row 0 begins at line 51, each row is 8 lines high, so row 20
begins at line 211. The example *bars* explains these numbers with a drawing.

```rust
static LIST: Copper<2> = Copper::new([
    copper::scroll_x(FIRST_LINE - 2, 7),
    copper::scroll_x(FIRST_LINE + 10, 0),
]);
```

- `scroll_x(line, dots)`: from that line on, the screen is moved by `dots` to the right.
- Line 209, two lines above the row: the scroller's value (7 to begin with; the loop changes it).
- Line 221, two lines below the row's end (218): 0 again for the rest of the picture.

```rust
static SHADES: [Color; 8] = [DarkGray, Gray, LightGray, White, White, White, White, White];
for column in 0..40u8 {
    let shade = SHADES[(column.min(39 - column) as usize).min(7)];
    color_ram::write(screen::cell(column, ROW), shade);
}
```

- `column.min(39 - column)`: how far a column is from the nearer edge, 0 to 19.
- `.min(7)`: from 7 on, always the last shade, white.
- The colours go into the colour RAM once; the characters move, the colours stay.

```rust
let mut scroller = screen::Scroller::new(TEXT, ROW);
LIST.start();
```

The scroller in row 20, and the list, which runs in every picture from now on.

```rust
loop {
    vic::wait_line(FIRST_LINE + 16);
    let fine = scroller.advance(1);
    LIST.set(0, copper::scroll_x(FIRST_LINE - 2, fine));
}
```

- `wait_line(227)`: the beam is below the row; a change now counts for the next picture.
- `advance(1)`: one dot further. It counts the fine scrolling down; below 0 it moves the characters
  (`step`) and begins at 7 again.
- `LIST.set(0, …)`: the first entry with the new value.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| `$D016` at the row's lines | the SDK's assembly | within a line; a few cycles late would be all right here, but the copper is exact anyway |
| moving 39 characters | Rust (`Scroller::step`), with the SDK's copy routine | 39 bytes, once in 8 pictures: no hurry |
| the text, the speed | Rust | once per picture |

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `screen::Scroller::new(text, row)` | a scroller in a row; after the end the text begins again |
| `scroller.advance(dots)` | 1 to 8 dots further; gives the fine scrolling, moves the characters when it is time |
| `Copper::new`, `start`, `set` | the list of changes, see the example *bars* |
| `copper::scroll_x(line, dots)` | an entry: the screen moved by 0 to 7 dots from this line on |
| `vic::wait_line` | waits until the VIC draws a certain line |
| `color_ram::write`, `screen::cell` | the colour of a place |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$D016` bits 0–2 | the fine scrolling, 0 to 7 dots |
| `$0400 + 800` to `$0400 + 839` | row 20 of the screen: the characters that move |
| `$D800 + 800` to `$D800 + 839` | its colours, which stay |

## Try this

- **Faster**: `scroller.advance(2)`: twice as fast. Up to 8 works.
- **Other colours**: give `SHADES` blue shades, or one colour for each column of the whole row.
- **A second scroller** in another row, the other way round: it needs its own two entries.
- **In a bar**: put the scroller in a raster bar: `copper::background_bar` behind its row.
