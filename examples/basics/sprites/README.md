# Sprites

Two birds fly across the screen and flap their wings, a ball falls and bounces, and where the ball
meets a bird there is a bang. All four are drawn in the IDE's sprite editor.

![What it shows](picture.png)

**What you learn here:** what a sprite is, where it is (places in dots), how a figure from the sprite
editor gets into the program and plays its animation, how a ball falls and bounces with whole numbers,
and how to find out that two sprites touch.

## Sprites

A **sprite** is a picture of 24 × 21 dots that the VIC draws on top of the screen, wherever its
position registers say. Moving it costs the processor nothing but two numbers: the screen below stays
as it is. The VIC has eight of them, `Sprite::S0` to `S7`; where two overlap, the one with the lower
number is in front.

Places count in **dots** from the screen's top left corner: `x` from 0 to 319, `y` from 0 to 199.
The place of a sprite is its own top left corner. It can be outside the screen too: under the border
it can't be seen, and that is how the birds fly in and out.

![The screen in dots, the three figures with their corners, and the edges FLOOR and WALL that the ball turns at](pictures/places.svg)

## From the sprite editor into the program

The three sprites are in `assets/game.sprites.ron`. Open it in the IDE and the sprite editor shows
them; change a dot, save, and the next build has it. The IDE writes `src/assets.rs` from the files in
`assets/` each time it builds, and `mod assets;` makes it part of the program. There each sprite is a
constant by the name it has in the editor: `BIRD`, `BALL`, `BANG`.

Each sprite has its **frames** (shapes), how long each one stays (**hold**, in pictures) and the order
they play in (**play**): `Loop` from the first to the last and again, `PingPong` forwards and back,
`Once` to the last and then stop. `animate()` does what the editor shows.

![The frames of BIRD, BALL and BANG, as drawn in the editor, with their hold and play](pictures/frames.svg)

The multicolour sprites (the bird and the bang) have dots twice as wide and four colours: the
background, the sprite's own colour, and two colours that all multicolour sprites share. That is
why the editor draws them with 12 dots across.

## A ball with whole numbers

The C64's processor has no fractions, and a fall that is one dot faster each picture would be over in
a moment. So the ball counts in **quarters of a dot**: a speed of 5 is 1¼ dots per picture, and gravity
adds a quarter dot of speed in every picture.

![The ball's height over six seconds, computed as the program does it, and the code that does it](pictures/bounce.svg)

On the floor it turns round with 9/10 of its speed, so each jump is lower. When it would be too low to
see, a kick sends it up again, so high that it disappears above the screen for a moment.

## Where the sprites are in memory

![All of memory, the VIC's last 16 KB, and the screen, the shapes and the characters in it](pictures/banks.svg)

Each sprite has a **shape**: 63 bytes, 3 for each of 21 rows. The VIC sees only 16 KB at a time, so
the shapes must lie in the same 16 KB as the screen. The SDK uses the last 16 KB and moves the screen
there; `load()` puts the shapes into it.

## The program, piece by piece

```rust
mod assets;
use assets::game::{BALL, BANG, BIRD};
```

- `mod assets;`: the file `src/assets.rs`, which the IDE writes from `assets/`. Don't change it by
  hand: the next build writes it again.
- `assets::game`: everything from `game.sprites.ron`; `BALL`, `BANG` and `BIRD` are its sprites.

```rust
struct Ball {
    x: i16,
    y: i16,
    dx: i16,
    dy: i16,
}
const FLOOR: i16 = 200 - 21;
const WALL: i16 = 320 - 24;
```

- `Ball` keeps the ball's place (`x`, `y`) and its speed (`dx`, `dy`), all in quarters of a dot.
  `i16` has a sign: a speed upwards is negative.
- `FLOOR`: the lowest place for the ball's corner, so that its 21 dots end at the bottom of the screen.
  `WALL`: the place furthest to the right, so that its 24 dots end at the right edge. Written as
  sums, the numbers say where they come from.

```rust
let birds = BIRD.load();
let mut first = birds.figure(Sprite::S0);
let mut second = birds.figure(Sprite::S1);
let mut ball = BALL.load().figure(Sprite::S2);
let mut bang = BANG.load().figure(Sprite::S3);
```

- `load()` puts a sprite's shapes into memory where the VIC sees them. Once is enough: both birds use
  the same shapes.
- `figure(Sprite::S0)`: a figure on one of the eight sprites. It has its own place and frame, so the
  two birds can fly and flap on their own.

```rust
first.show_at(0, 70);
second.show_at(200, 130);
second.set_frame(2);
let mut b = Ball { x: 150 * 4, y: 30 * 4, dx: 5, dy: 0 };
```

- `show_at(x, y)` places a figure and switches it on. `set_frame(2)` shows the third frame (counting
  from 0), so the two birds don't flap in step.
- The ball starts at dot (150, 30), which is 150 × 4 and 30 × 4 in quarters, still (`dy: 0`) and
  moving to the right by 5 quarters per picture.

```rust
vic::wait_frames(1);
first.move_by(2, 0);
if first.x() > 330 {
    first.move_to(-24, 70);
}
first.animate();
```

- Once per picture: `move_by(2, 0)` moves the first bird 2 dots to the right (the second one goes
  1 dot to the left).
- Past 330 it is behind the right border; `move_to(-24, 70)` puts it just outside the left edge
  (a sprite is 24 dots wide), and it flies in again.
- `animate()` counts the pictures and changes the frame when its hold is over.

```rust
b.dy += 1;
b.x += b.dx;
b.y += b.dy;
if b.y > FLOOR * 4 {
    b.y = FLOOR * 4;
    b.dy = -b.dy * 9 / 10;
    if b.dy > -20 {
        b.dy = -44;
    }
}
```

- Gravity: the speed downwards grows by one quarter dot each picture; then the place moves by the speed.
- Below the floor: back onto it, and the speed turned round (`-b.dy`) and made a little smaller
  (`* 9 / 10`). Multiplying first and dividing after keeps whole numbers exact enough.
- `b.dy > -20`: the jump would be small. A kick of -44 starts a big one.

```rust
if b.x < 0 || b.x > WALL * 4 {
    b.dx = -b.dx;
    b.x = b.x.clamp(0, WALL * 4);
}
ball.move_to(b.x / 4, b.y / 4);
```

- At a wall the ball goes the other way. `clamp(0, WALL * 4)` puts it back inside if it got past.
- `b.x / 4`: from quarters to whole dots for the sprite.

```rust
if !banging && (ball.touches(&first) || ball.touches(&second)) {
    bang.set_frame(0);
    bang.show_at(ball.x(), ball.y());
    banging = true;
}
if banging && !bang.animate() {
    bang.hide();
    banging = false;
}
```

- `touches` compares the two shapes dot by dot, not only the boxes around them: the ball must really
  touch a bird, not the empty corner of its box.
- The bang starts at its first frame where the ball is. `banging` keeps a second bang from starting
  while one plays.
- `BANG` plays `Once`: after its last frame `animate()` gives `false`, and the program hides it.

## The SDK's and the IDE's functions in this example

| Name | What it does here |
|---|---|
| `BIRD.load()` | puts a sprite's shapes into memory where the VIC sees them; once, also for two figures |
| `.figure(Sprite::S0)` | a figure on one of the eight sprites |
| `show_at`, `move_to`, `move_by` | switch on and place, place, move by some dots |
| `x()`, `y()` | the figure's place now |
| `set_frame`, `animate` | show one frame; play the animation as the editor does |
| `touches` | whether a dot of one lies on a dot of the other |
| `hide` | switch it off |
| `vic::wait_frames` | waits for the next picture |

`load`, `figure` and `animate` are in `src/assets.rs`, which the IDE writes; they use the SDK's `Actor`
and `Shapes`. In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$C000`–`$C3E7` | the text screen: the SDK moves it here, beside the shapes |
| `$D000`–`$D7FF` | the shapes, under the chips, where the VIC sees them; 32 fit |
| `$D800`–`$DFFF` | a copy of the characters |
| `$D000`–`$D02E` | the VIC's registers: places, colours, which sprites are on |

## Try this

- **A fourth frame for the bird**: open `assets/game.sprites.ron`, add a frame in the sprite editor,
  save and run.
- **A heavier ball**: `b.dy += 2`. What happens to the bounces, and does the kick still reach the top?
- **No kick**: take the `if b.dy > -20` out. Where does the ball end up?
- **Bounce off the birds** instead of making a bang: turn `b.dy` round when `touches` says yes.
- **A wide ball**: tick *wide* for `BALL` in the editor. What must `WALL` be now? (`touches` isn't
  right for wide sprites: the SDK's documentation says why.)
