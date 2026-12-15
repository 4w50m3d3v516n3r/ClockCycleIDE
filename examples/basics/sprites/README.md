# Sprites

Two birds fly across the screen and flap their wings, a ball falls and bounces, and where the ball meets
a bird there is a bang. The shapes come from the sprite editor: open `assets/game.sprites.ron`.

![What it shows](picture.png)

## Why it works

A **sprite** is a picture of 24 × 21 dots that the VIC draws on top of the screen, wherever its
position registers say. Moving it costs the processor nothing but two numbers: the screen below stays
as it is. The VIC has eight of them.

Each sprite has a **shape**: 63 bytes, 3 for each of 21 rows. A bird flaps its wings because the
program switches between three shapes, one after the other and back (`PingPong` in the editor). How
many pictures each shape stays is the editor's *hold*; `animate()` counts them for you.

`touches` compares the shapes dot by dot, not only the boxes around them: the ball must really touch
a bird. The VIC can tell that too (sprite collision register), but only once per picture and for all
sprites at once; the program's own test says which two.

The ball moves in quarters of a dot. A speed of 5 quarters per picture is slower than 2 dots and faster
than 1: whole dots couldn't do that.

## Memory

| Address | What |
|---|---|
| `$C000`–`$C3E7` | the text screen: the SDK moves it here, beside the shapes |
| `$D000`–`$D7FF` | the shapes, under the chips, where the VIC sees them; 32 fit |
| `$D800`–`$DFFF` | a copy of the characters |
| `$D000`–`$D02E` | the VIC's registers: positions, colours, which sprites are on |

The VIC sees 16 KB at a time. The SDK chooses the last 16 KB for sprites, so that the program keeps the
memory below.

## The SDK and the IDE

| What | Does |
|---|---|
| `BIRD.load()` | the shapes into memory; once, also for two birds |
| `.figure(Sprite::S0)` | a figure on one of the eight sprites |
| `show_at`, `move_to`, `move_by`, `x()`, `y()` | its place, from the screen's top left corner |
| `animate()` | the next shape, as the editor plays it |
| `set_frame`, `touches`, `hide` | one shape, the test, off |

The IDE writes `src/assets.rs` from the files in `assets/`, each time it builds.

## Try this

- Draw a fourth frame for the bird in the sprite editor, and watch it in the program.
- Let the ball bounce off the birds instead of making a bang.
- Make the ball twice as wide in the editor (*wide*): does `touches` still fit?
