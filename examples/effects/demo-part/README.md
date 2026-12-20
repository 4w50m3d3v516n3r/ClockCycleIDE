# Demo part

Music, raster bars that swing over the whole screen, a logo in running colours, and a scroller at the
bottom. Everything at once, 50 times a second.

![What it shows](picture.png)

**What you learn here:** how several effects share one picture, how a copper list holds bars and fine
scrolling together, why its entries need room between them, and how a song from the tracker plays beside
all of it.

## How it works

Three things share each picture:

- **The music** runs in the SDK's background interrupt, 50 times a second, beside the raster list.
- **The copper list**: two bars, and the fine scrolling for the scroller's row, on and off.
- **The main program**, once per picture below the scroller: the bars' new lines, the scroller's next
  dots, and the logo's colours, one column further every second picture.

![The whole picture: the logo, the two bars swinging, the scroller and the line where the main program works](pictures/frame.svg)

The bars move against each other, but they never cross: the copper needs 10 lines before a bar. So the
gold bar swings in the upper half (line 110 to 146), the sea bar in the lower one (205 up to 169).

![Lines 100 to 250 in all 64 pictures of the swing: the bars come within 10 lines of each other](pictures/swing.svg)

## Timing

```text
line  67 ─── the logo, rows 2 to 6: colours from the colour RAM
line 110 ═══ gold bar, + 0 to 36
line 205 ═══ sea bar,  − 0 to 36
line 233 ─── $D016: the scroller's fine scrolling
line 235 ─── row 23: the scroller
line 245 ─── $D016: 0
line 251 ─── the main program: next lines, next dots, the logo's colours (63 blocks)
         ─── the music: once per picture, in its interrupt
```

The main program has until line 251 comes again: if it needs longer, the loop misses a picture, and bars, logo
and scroller stutter. Measured in VICE, with the interrupts that come in between, one round takes 186 to 213 of
the 312 lines. The first version gave all 160 cells of the logo's 32 × 5 their colour: that took most of a
picture, and in every fourth one, where the scroller moves its row by a whole character, it took more. The loop
missed one picture in four.

## The program, piece by piece

```rust
const ROW: u8 = 23;
const ROW_LINE: u16 = 51 + ROW as u16 * 8;
const GOLD_TOP: u16 = 110;
const SEA_BOTTOM: u16 = 205;
```

- The scroller in row 23, lines 235 to 242, as in the example *scroller*.
- `GOLD_TOP` and `SEA_BOTTOM`: where the bars begin when they are furthest apart.

```rust
static SWING: [u8; 64] = [
    0, 0, 0, 1, 1, 2, 3, 4, 5, 7, 8, 10, 11, 13, 14, 16, 18, 20, 22, 23, 25, 26, 28, 29, 31, 32, 33, 34, 35, 35, 36, 36,
    36, 36, 36, 35, 35, 34, 33, 32, 31, 29, 28, 26, 25, 23, 22, 20, 18, 16, 14, 13, 11, 10, 8, 7, 5, 4, 3, 2, 1, 1, 0, 0,
];
```

0 to 36 lines and back, slow at both ends. 36 is the most: the gold bar then ends at line 158, the sea bar
begins at 169, 10 lines between. With 37 they would be 8 apart, and `LIST.set` would stop the program.

```rust
static LIST: Copper<4> = Copper::new([
    copper::bar(GOLD_TOP, &GOLD),
    copper::bar(SEA_BOTTOM, &SEA),
    copper::scroll_x(ROW_LINE - 2, 7),
    copper::scroll_x(ROW_LINE + 10, 0),
]);
```

- `copper::bar(line, &colors)`: a bar across the whole picture, one colour for each line. `GOLD` and `SEA` have
  13 each. The processor can do nothing else while a bar is drawn.
- The two `scroll_x` entries give row 23 its own fine scrolling, as in the example *scroller*.
- The entries in the order of their lines: `Copper::new` checks that while the program is compiled.

```rust
static CELLS: [(u8, u16); BLOCKS] = {
    let mut cells = [(0u8, 0u16); BLOCKS];
    let (mut i, mut row) = (0, 0);
    while row < LOGO.len() {
        let text = LOGO[row].as_bytes();
        let mut column = 0;
        while column < text.len() {
            if text[column] == b'#' {
                cells[i] = (column as u8, screen::cell(4 + column as u8, 2 + row as u8));
                i += 1;
            }
            column += 1;
        }
        row += 1;
    }
    cells
};
```

The logo's blocks, made while compiling: each `#` of `LOGO` with its column in the logo (0 to 31) and its cell on
the screen (rows 2 to 6, from column 4). `BLOCKS` counts them the same way: 63. Only they need a colour: on a
space no colour shows. `LOGO` is a `const`, so that the compiler can read it here.

```rust
for &(_, cell) in CELLS.iter() {
    mem::ram_write(0x0400 + cell, 160);
    color_ram::write(cell, LightGray);
}
for column in 0..40u8 {
    color_ram::write(screen::cell(column, ROW), if column < 3 || column > 36 { DarkGray } else { White });
}
let mut scroller = screen::Scroller::new(TEXT, ROW);
assets::music::TITLE.play();
irq::set_kernal_tick(false);
LIST.start();
```

- The logo: a full square (code 160) on each block.
- The scroller's row: dark gray in the first and last 3 columns, white between.
- `TITLE.play()`: the song `TITLE` from `assets/music.song.ron`. It plays by itself from now on.
- `irq::set_kernal_tick(false)`: the KERNAL's 60 Hz tick (keyboard, clock) would take time from the loop, and
  nothing here reads the keyboard.
- `LIST.start()`: the copper list runs in every picture from now on.

```rust
let mut time = 0usize;
loop {
    vic::wait_line(ROW_LINE + 16);
    time = (time + 1) % 64;
    let s = SWING[time] as u16;
    LIST.set(0, copper::bar(GOLD_TOP + s, &GOLD));
    LIST.set(1, copper::bar(SEA_BOTTOM - s, &SEA));
    LIST.set(2, copper::scroll_x(ROW_LINE - 2, scroller.advance(2)));
    for &(column, cell) in CELLS.iter() {
        color_ram::write(cell, RUN[(column as usize + time / 2) % 16]);
    }
}
```

- `wait_line(251)`: below the scroller; everything changed now counts for the next picture.
- `time` counts 0 to 63 and again. (Counting on forever would go wrong: on the C64 a `usize` has 16 bits,
  and after 22 minutes `time + 1` would stop the program.)
- The gold bar `s` lines down, the sea bar `s` lines up, the scroller 2 dots further.
- The logo: a block in column `c` gets colour `(c + time / 2) % 16` of `RUN`. Every second picture each
  column takes the colour its right neighbour had: the colours run to the left. 63 bytes of colour RAM in every
  picture.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| bars, fine scrolling | the SDK's assembly | colours and scrolling in exact cycles of their lines |
| the music player | assembly (`c64/cc64-player`, built with the song) | 50 times a second, as short as possible, in an interrupt |
| moving, the scroller's characters, the logo's colours | Rust | once per picture, after line 251 |

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `copper::bar(line, &colors)` | an entry: a bar of one colour per line, across the whole picture |
| `copper::scroll_x(line, dots)` | an entry: the screen moved by 0 to 7 dots from this line on |
| `Copper::new`, `start`, `set` | the list of changes, see the example *bars* |
| `screen::Scroller::new`, `advance` | the scroller, see the example *scroller* |
| `assets::music::TITLE.play()` | a song from the tracker, generated from `assets/music.song.ron` |
| `vic::wait_line` | waits until the VIC draws a certain line |
| `color_ram::write`, `screen::cell`, `mem::ram_write` | the logo and the colours |
| `irq::set_kernal_tick(false)` | no KERNAL tick: more time for the loop |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$0400`–`$07E7` | the screen: the logo in rows 2 to 6, the scroller in row 23 |
| `$D800`–`$DBE7` | the colour RAM: the logo's running colours |
| `$A000` | the music player with the song |
| `$D020`, `$D021` | border and background: the bars change them line by line |

## Try this

- **Your own tune**: open `assets/music.song.ron` in the tracker.
- **A third bar**: where is there room for it? Mind the 10 lines before each bar.
- **A bouncing logo**: let it bounce with `fx::fld`, as in the example *fld*.
- **Faster colours**: `time` instead of `time / 2`, and `RUN` moves one column in every picture.
- **Too much for a picture**: give all 160 cells their colour again, with `for column in 0..32u8` and
  `for row in 2..7u8`, and watch the scroller: every fourth picture it stops for a moment.
