# Coin cave

A small game made with every editor of the IDE. The title is a PETSCII picture from the image editor,
the cave comes from the map editor, the ship, the coins and the bang from the sprite editor, and the
tune and the sounds from the tracker. Fly through the cave with the joystick in port 2, up and down,
and collect the coins. Without a joystick the ship steers by itself.

![What it shows](picture.png)

## Why it works

The game is three parts in a loop: `title()`, `play()`, `result()`. All the work is in `play()`, and it
is a race against the clock.

**The cave** is a map 120 tiles wide. `scroll_to` moves it one dot in each picture. The coins are
objects in the map editor, of the kind `COIN` with a field `value`; the IDE turns them into
`CAVE_COIN`, a list with their places. **The rock** is a flag of the characters: in the map editor the
rock's characters have `SOLID`, and `CAVE.flags_at(x, y)` asks for it at the ship's nose and wings.

**The ship** stays at the same place of the screen while the cave moves under it. `view.place` puts a
sprite at a place of the map; the coins move with the map that way. Only two coins are ever on the
screen, so two sprites do for all of them: coin number `i` takes sprite `i % 2`.

### 19,656 cycles

A European C64 draws a picture in 19,656 clock cycles; for one dot per picture, a round of the loop must
fit into that. Measured in VICE, the parts take:

| Part | Cycles |
|---|---|
| the scrolling: preparing the next screen while it waits | as many as are left |
| placing the ship | about 1,800 |
| placing two coins, touching, turning them | about 4,000 |
| three questions for the rock | about 1,900 |
| the music, in its interrupt | a part of each picture, wherever it comes |

The SDK prepares the next character step only in the time the loop leaves over: a part of the work
needs 120 free raster lines. In the first version all parts ran in every picture, and the cave moved
a dot in 2.25 pictures. What made it fast:

- In the picture where the map moves by a whole character, the loop does nothing else (`STEP`).
- The coins and the rock take turns: coins in odd pictures, rock in even ones. A coin is a dot behind
  the map for one picture; nobody sees it.
- The loop looks only at the coins near the screen: they are sorted by `x` in the map, `first` is the
  next one.
- `i % 2` instead of `i % 3`: the 6502 can't divide, and a division costs hundreds of cycles.
- The autopilot asks the map once per column, not in every picture.

How to measure: the border colour. Write `vic::BORDER.write(Color::Red)` before a part and another
colour after it; the stripe in the border is how many lines the part takes, 63 cycles each.

## Memory

| Address | What |
|---|---|
| `$0801`–`$9FFF` | the program, with the map, the sprites' shapes and the title picture |
| `$A000`–... | the music player and the song |
| `$C000`–`$C7E7` | the cave's two screens |
| `$D000`–`$D7FF` | the sprites' shapes, under the chips |
| `$D800`–`$DFFF` | the cave's characters |
| `$0400`–`$07E7` | the title and the result: the usual text screen |

The program must end below `$A000`, where the music goes. Built normally it is 5 KB too big, so
`example.toml` says `small = true`: in the new project's `project.toml` that is
`[target] small = true`, `cargo c64 build --small`. It leaves out the texts of error messages and puts
repeated code in one place, a third smaller. The price: an error stops the program without saying
why. And the game doesn't use `println!` for its points: Rust's number formatting alone needs 4 KB.

## The SDK and the IDE

| What | Does |
|---|---|
| `assets::title::PICTURE.show()` | the PETSCII title |
| `CAVE.show(x, y)`, `view.scroll_to`, `view.place` | the map, its scrolling, sprites on it |
| `CAVE.flags_at(x, y)`, `flags::SOLID` | what the map editor says about a place |
| `CAVE_COIN` | the map's objects of the kind `COIN` |
| `SHIP.load().figure(Sprite::S0)` | a sprite with the editor's shapes |
| `music::TITLE.play()`, `music::COIN.play()` | the tune, an effect |
| `Shapes::free_all()` | room for the shapes of the next flight |

## Try this

- Make the cave longer in the map editor, and put more coins into it: keep them 256 dots apart.
- Give a coin the value 10 in the map editor.
- Let the cave scroll 2 dots per picture: what has to change in `STEP`?
- Add a second level: a second map in `cave.tiles.ron`, and `play()` with it after the first.
