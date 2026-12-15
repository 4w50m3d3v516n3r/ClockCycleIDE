# Character sets, tiles and maps

A meadow from the map editor: first one screen of it, then the whole map scrolls by, one dot in each
picture, to the right and back. Open `assets/world.tiles.ron` to see and change it.

![What it shows](picture.png)

## Why it works

The screen is 40 × 25 **characters**, each 8 × 8 dots. Your own character set replaces the letters with
pieces of grass, earth and sky. A **tile** is 2 × 2 characters, and the map says which tile goes where:
the meadow is 100 tiles wide and 12 high, 1200 bytes for a landscape of 1600 × 192 dots.

Scrolling by one dot is a register of the VIC: it moves the whole screen 0 to 7 dots to the side. After
8 dots everything must move by a whole character: 1000 characters and their 1000 colours. That is too
much for one picture, so there are **two screens**. While you see one, the SDK draws the other one
already moved, a part in each picture; at the eighth dot the VIC switches to it. Only the colours have
to be moved at once, because the colour RAM exists only once: right after the beam has left the map.

`scroll_to` waits for the next picture. A loop that calls it once per round runs 50 times a second.

## Memory

| Address | What |
|---|---|
| `$C000`–`$C3E7`, `$C400`–`$C7E7` | the two screens |
| `$D800`–`$DFFF` | the character set, 256 characters of 8 bytes, under the chips |
| `$D800`–`$DBE7` (I/O) | the colour RAM: one colour for each place |
| in the program | the tiles, and the map: one byte for each tile |

## The SDK and the IDE

| What | Does |
|---|---|
| `MEADOW.show(x, y)` | the map on the screen, `x`, `y` in its top left corner; gives a `Scroller` |
| `view.scroll_to(x, y)` | moves it; waits for the next picture |
| `MEADOW.width()`, `flags_at(x, y)` | its size; the flags of a place, such as `flags::SOLID` |
| `view.place(&mut figure, x, y)` | a sprite at a place of the map (the game example uses it) |

## Try this

- Scroll by 2 dots per picture: the SDK manages up to 4 to the side on a European C64.
- Draw a hill in the map editor and run it again.
- Scroll up and down too: the map would have to be higher than 12 tiles.
