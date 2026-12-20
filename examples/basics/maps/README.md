# Character sets, tiles and maps

A meadow from the map editor: first one screen of it, then the whole map scrolls by, one dot in each
picture, to the right and back. Open `assets/world.tiles.ron` to see and change it.

![What it shows](picture.png)

**What you learn here:** how a world much bigger than the screen fits into memory as characters,
tiles and a map, how the C64 scrolls smoothly by one dot, why it needs two screens for that, and how
the program moves the map with one call in each picture.

## Characters, tiles and a map

The screen is 40 × 25 **characters**, each 8 × 8 dots. Your own character set replaces the letters with
pieces of grass, earth and sky. A **tile** is 2 × 2 characters in one colour, and the **map** says which
tile goes where, one byte for each.

![The nine characters, the six tiles made of them, and a piece of the map as numbers and as it looks](pictures/layers.svg)

The meadow is 100 tiles wide and 12 high: 1200 bytes for a landscape of 1600 × 192 dots. As a bitmap it
would be 38,400 bytes, more than half of the C64's memory.

![The whole map, five screens wide, and the part of it that the screen shows](pictures/whole.svg)

## Scrolling by one dot

The VIC can move the whole screen 0 to 7 dots to the side with a register (`$D016`, its lowest three
bits), and it costs nothing: the bytes in memory stay where they are. After 8 dots everything must move
by a whole character: 1000 characters and their 1000 colours. That is too much for one picture, so
there are **two screens**. While you see one, the SDK writes the other one already moved, a part in
each picture; at the eighth dot the VIC switches to it.

![Ten pictures one dot apart: the fine scroll counts down, and at the eighth dot the other screen is shown](pictures/scroll.svg)

Only the colours have to move at once, because the colour RAM exists only once. A tile has one colour,
so only every second column changes, and the SDK moves them right after the beam has left the map.

While it scrolls, the VIC shows only 38 of the 40 columns: the hidden one is where new characters
appear. So the screen shows 304 dots of the map, and the program stops at `x = 1600 - 304`.

## The program, piece by piece

```rust
mod assets;
use assets::world::MEADOW;
```

- `mod assets;`: `src/assets.rs`, which the IDE writes from `assets/` each time it builds. Don't change
  it by hand: the next build writes it again.
- `assets::world`: everything from `world.tiles.ron`. `MEADOW` is the map of that name; the file could
  hold more maps with the same characters and tiles.

```rust
const SHOWN: u16 = 38 * 8;
```

How many dots of the map the screen shows across: 38 columns of 8 dots, 304.

```rust
let mut view = MEADOW.show(0, 0);
for _ in 0..100 {
    view.scroll_to(0, 0);
}
```

- `MEADOW.show(0, 0)` copies the characters where the VIC sees them, sets the background, draws the map
  with its dot (0, 0) in the screen's top left corner, and gives a `Scroller`, which moves it from
  now on.
- `scroll_to` waits for the next picture: 100 calls in a row are two seconds without moving.

```rust
let end = MEADOW.width() - SHOWN;
let (mut x, mut forward) = (0u16, true);
```

- `MEADOW.width()`: 1600, the map's width in dots. `end` is 1296: there the map's right edge is the
  screen's.
- `x` is the map's dot in the screen's top left corner; `u16`, because it goes up to 1296. `forward`
  says whether the map is moving to the right.

```rust
loop {
    if forward {
        x += 1;
        forward = x < end;
    } else {
        x -= 1;
        forward = x == 0;
    }
    view.scroll_to(x, 0);
}
```

- One dot in each picture: `x` counts up to `end`, then `forward` becomes `false`, and it counts down to
  0, where `forward` becomes `true` again.
- `scroll_to(x, 0)` moves the map and waits for the next picture: the loop runs 50 times a second. Call
  it at once in each round: the SDK prepares the next step while it waits, and a loop that does much
  before it leaves it less time.

## The SDK's and the IDE's functions in this example

| Name | What it does here |
|---|---|
| `MEADOW.show(x, y)` | the map on the screen, `x`, `y` in its top left corner; gives a `Scroller` |
| `view.scroll_to(x, y)` | moves it; waits for the next picture. Up to 4 dots to the side in each picture on a European C64 |
| `MEADOW.width()`, `height()` | its size in dots |
| `MEADOW.flags_at(x, y)` | the flags of a place, such as `flags::SOLID` (the game example uses it) |
| `view.place(&mut figure, x, y)` | a sprite at a place of the map (the game example uses it) |
| `view.leave()` | back to the normal text screen |

They are in `src/assets.rs`, which the IDE writes, and use the SDK's `tiles::View`. In the editor, rest the
mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$C000`–`$C3E7`, `$C400`–`$C7E7` | the two screens |
| `$D800`–`$DFFF` | the character set, 256 characters of 8 bytes, under the chips |
| `$D800`–`$DBE7` (I/O) | the colour RAM: one colour for each place |
| `$D016` bits 0–2 | the fine scroll, 0 to 7 dots |
| `$D018` | which screen the VIC shows |
| in the program | the tiles, and the map: one byte for each tile |

## Try this

- **Faster**: `x += 2` and `x -= 2` (and the `end` must be even). The SDK manages up to 4 dots to the side
  on a European C64.
- **Draw a hill** in the map editor and run it again.
- **A new tile**: draw two characters in the map editor, make a tile of them, and put it into the map.
- **Up and down**: the map would have to be higher than 12 tiles. Make it 20 high in the editor and use
  `scroll_to(x, y)` with a `y` too.
