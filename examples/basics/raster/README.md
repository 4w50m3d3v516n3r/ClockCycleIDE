# Raster interrupts

One screen in three parts, each with its own border and background, and two bars of colour that swing
up and down and stand still to the dot.

![What it shows](picture.png)

**What you learn here:** what a raster interrupt is, how a copper list gives one screen several
colours, why the numbers 51 and 8 come back in every line number, how the bars keep the list's rules
while they move, and what "stable" means for an interrupt.

## Why it works

The VIC draws the picture line by line, 312 lines 50 times a second on a European C64, and it knows
which line it is at. It can interrupt the processor when it reaches a line you choose: a **raster
interrupt**. The interrupt changes a colour, and from that line on the picture has the new one. The
border and the background have one colour each for the whole screen; with interrupts they have one
for each part.

`Copper` is a list of such changes, sorted by line (the name comes from the Amiga's chip that does the
same). The C64 works through it in every picture, by itself, while the program does something else.

![The picture in three parts, with the five entries of the list at their lines and the two bars swinging](pictures/zones.svg)

## The lines in the program

Every line number in the program is worked out from rows of text, because the text says where a part
begins: row 0 of the screen is line 51 (lines 0 to 50 are the border above it), and each row is 8
lines high. The example `bars` explains this with a drawing.

| Constant | Worked out | Line | Why |
|---|---|---|---|
| `MIDDLE` | 51 + 7 × 8 | 107 | the middle part begins with row 7 |
| `BOTTOM` | 51 + 18 × 8 | 195 | the bottom part begins with row 18 |
| `GOLD_AT` | `MIDDLE` + 14 | 121 | the gold bar at the top of its swing |
| `ICE_AT` | `GOLD_AT` + 13 + 14 | 148 | 14 lines after the gold bar's 13 |
| `LAST` | | 295 | below what a TV shows: the top part's colours come back for the next picture |

## The swing and the rules

A copper list has rules: its entries go down the picture in order, from one entry to the next there
are at least 8 lines, and before a bar at least 10, counted from the end of the entry before. An
interrupt needs those lines to get ready. `Copper::new` checks the rules while the program is compiled,
and `set` while it runs.

![SWING's 32 numbers, and the list at both ends of the swing, keeping the rules](pictures/swing.svg)

The bars move together, by `SWING`: 0 to 24 lines and back, slowly at the ends where the numbers change
by 1, fast in the middle where they change by 2. So the room between the bars never changes, and it is
enough to check both ends of the swing: at the top, 13 lines between `MIDDLE` and the gold bar; at the
bottom, 10 between the ice bar's end (line 184) and `BOTTOM`.

## Standing still to the dot

For a bar to stand still, each change must come in the same **clock cycle** of its line in every
picture, or its edge jumps by a few dots. An interrupt can't start in the middle of an instruction, so
it begins up to 7 cycles late, differently each time; one cycle is 8 dots of the picture. The SDK
makes it **stable**: it measures the delay with a timer and waits the rest out.

![A colour change in four pictures: with an interrupt alone in a different cycle each time, with the stable start always in the same one](pictures/stable.svg)

## The program, piece by piece

```rust
static GOLD: [Color; 13] = [Brown, Brown, Orange, Orange, Yellow, Yellow, White, Yellow, Yellow, Orange, Orange, Brown, Brown];
```

A bar's colours, one for each line: 13 lines. Each colour twice makes it 2 lines high; dark at the
edges and white in the middle makes the bar look round. `ICE` is the same in blue.

```rust
static ZONES: Copper<5> = Copper::new([
    copper::border_and_background(MIDDLE, Black, Black),
    copper::bar(GOLD_AT, &GOLD),
    copper::bar(ICE_AT, &ICE),
    copper::border_and_background(BOTTOM, DarkGray, Black),
    copper::border_and_background(LAST, LightBlue, Blue),
]);
```

- `Copper<5>`: five entries, from the top of the picture down.
- `border_and_background(line, border, background)`: from `line` on, these two colours, until the next
  entry changes them.
- `bar(line, colours)`: from `line` on, each line its own colour, for border and background; then both
  are as before.
- The last entry, at line 295, sets the top part's colours for the **next** picture: the list begins
  again at the top, and what was set last holds there.

```rust
static SWING: [u8; 32] = [0, 0, 1, 2, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 22, 23, 24, 23, 22, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 2, 1, 0];
```

How far below the top of the swing the bars are, in 32 steps. `u8`: small numbers, one byte each.

```rust
vic::BORDER.write(LightBlue);
vic::BACKGROUND0.write(Blue);
...
println!(" {BOTTOM} on. The bars above stand still");
ZONES.start();
```

- The top part's colours for the first picture: after that, the list's last entry sets them.
- `{BOTTOM}` in `println!` prints the constant's value: 195.
- `ZONES.start()`: from now on the list runs in every picture. The first time it measures the C64 for a
  tenth of a second, for the stable start.

```rust
let mut time = 0usize;
loop {
    vic::wait_line(BOTTOM + 8);
    time = (time + 1) % 64;
    let swing = SWING[time / 2 % SWING.len()] as u16;
    ZONES.set(1, copper::bar(GOLD_AT + swing, &GOLD));
    ZONES.set(2, copper::bar(ICE_AT + swing, &ICE));
}
```

- `vic::wait_line(BOTTOM + 8)`: line 203, below both bars. The list may change while it runs, but only
  where the beam isn't, or one picture shows half of the change.
- `time` counts the pictures from 0 to 63 and again. `time / 2` makes the bars take a new place every
  second picture, so the whole swing takes 64 pictures, 1.3 seconds. (Counting on forever would go
  wrong: on the C64 a `usize` has 16 bits, and after 22 minutes `time + 1` would stop the program with
  an overflow.)
- `% SWING.len()`: the remainder of the division by 32, so the index stays inside the table.
- `ZONES.set(1, …)` and `set(2, …)` replace the two bar entries with the same colours at lower lines.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `Copper::new` | the list of changes; checks its rules while the program is compiled |
| `copper::border_and_background` | an entry: from a line on, a border colour and a background colour |
| `copper::bar` | an entry: from a line on, a colour for each line, border and background |
| `Copper::start` | the C64 works through the list in every picture from now on |
| `Copper::set` | replaces one entry while the list runs; checks the rules |
| `vic::wait_line` | waits until the VIC draws a certain line |
| `vic::BORDER`, `vic::BACKGROUND0` | the colour registers `$D020` and `$D021` |
| `screen::clear`, `set_text_color`, `move_to`, `println!` | text |

In the editor, rest the mouse on a name to see the SDK's own description, or press F12 to go to it.
**Help > SDK Reference** has all of them.

## Memory

| Address | What |
|---|---|
| `$D012`, `$D011` bit 7 | the line the VIC draws now, and the line for the interrupt |
| `$D019`, `$D01A` | the VIC's interrupt: what happened, what may interrupt |
| CIA 2, timer B | the SDK's clock for the stable interrupts |
| `$D020`, `$D021` | border, background |

## Try this

- **A larger swing**: make the highest number in `SWING` 30. It doesn't fit any more: `set` stops the
  program with a message. Which rule does it break, and by how many lines?
- **A smaller middle part**: move `BOTTOM` up by a row (`51 + 17 * 8`). How much smaller must `SWING`
  get so that the ice bar still fits?
- **A taller bar**: give `GOLD` 21 colours (`[Color; 21]`). What else must change?
- **Without `MIDDLE`**: take the first entry out (`Copper<4>`, and the indices in `set` one less). What
  colour is the screen between the bars now, and why?
- **Faster**: `time` instead of `time / 2`. Then `% 64` can be `% 32`.
