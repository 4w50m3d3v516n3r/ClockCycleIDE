# Coin cave

A small game made with every editor of the IDE. The title is a PETSCII picture from the image editor, the
cave comes from the map editor, the ship, the coins and the bang from the sprite editor, and the tune and
the sounds from the tracker. Fly through the cave with the joystick in port 2, up and down, and collect
the coins. Without a joystick the ship steers by itself.

![What it shows](picture.png)

**What you learn here:** how the parts from four editors come together in one program, how sprites move
with a scrolling map, how a map's flags and objects become the game's rock and coins, how a simple
autopilot finds its way, and how a game fits its work into the 19,656 cycles of a frame.

## Four editors, four functions

![The four files, the names the program gets from them, and the loop of title, play and result](pictures/parts.svg)

The game is three parts in a loop: `title()`, `play()`, `result()`. `start()` starts the tune once, before
the loop: it plays on through all three. All the work is in `play()`, and it is a race against the clock.

## The cave

![The whole cave with the coins and the autopilot's flight, and a part of it larger: the rock and how the autopilot looks ahead](pictures/cave.svg)

**The cave** is a map 120 tiles wide. `scroll_to` moves it one dot in each picture. The coins are
objects in the map editor, of the kind `COIN` with a field `value`; the IDE turns them into
`CAVE_COIN`, a list with their places and values. **The rock** is a flag of the characters: in the map
editor the rock's characters have `SOLID`, and `CAVE.flags_at(x, y)` asks for it.

**The ship** stays at the same place of the screen while the cave moves under it. `view.place` puts a
sprite at a place of the map; the coins move with the map that way. Only two coins are ever on the
screen, so two sprites do for all of them: coin number `i` takes sprite `i % 2`.

**The autopilot** looks at the column 56 dots ahead of the ship, finds the way between the rock above and
below, and steers towards its middle, 2 dots a frame at most. The joystick, if there is one, wins.

![The ship's dots, and the three places that are tested against the rock](pictures/ship.svg)

## 19,656 cycles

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
a dot in 2.25 pictures. So the work is shared out:

![Sixteen frames: what the loop does in each, by x](pictures/frames.svg)

- In the picture where the map moves by a whole character, the loop does nothing else (`STEP`).
- The coins and the rock take turns: coins in odd pictures, rock in even ones. A coin is a dot behind
  the map for one picture; nobody sees it.
- The loop looks only at the coins near the screen: they are sorted by `x` in the map, `first` is the
  next one.
- `i % 2` instead of `i % 3`: the 6502 can't divide, and a division costs hundreds of cycles.
- The autopilot asks the map once per column, not in every picture.

How to measure: the border colour. Write `vic::BORDER.write(Color::Red)` before a part and another
colour after it; the stripe in the border is how many lines the part takes, 63 cycles each.

## The program, piece by piece

```rust
const SHIP_X: u16 = 48;
const LOWEST: u16 = 192 - 21;
const SHOWN: usize = 2;
const STEP: u16 = 0;
```

- `SHIP_X`: the ship's place on the screen, 48 dots from the left edge. In the map it is `x + SHIP_X`.
- `LOWEST`: the cave is 192 dots high (12 tiles of 16), the ship 21: its lowest place is 171.
- `SHOWN`: coins on the screen at most. They are 256 dots apart in the map, and the screen shows 304.
- `STEP`: in the frames where `x % 8` is this, the map moves by a whole character.

```rust
fn start() {
    music::TITLE.play();
    loop {
        title();
        let (coins, through) = play();
        result(coins, through);
    }
}
```

The tune once, then title, flight and result for ever. `play()` gives two things at once, a *tuple*: the
points and whether the ship came through.

```rust
let mut view = CAVE.show(0, 0);
Shapes::free_all();
let mut ship = SHIP.load().figure(Sprite::S0);
let coin = COIN.load();
let mut coins = [coin.figure(Sprite::S1), coin.figure(Sprite::S2)];
let mut bang = BANG.load().figure(Sprite::S3);
```

- `CAVE.show(0, 0)`: the cave's characters, two screens, its top left corner on the screen.
- `Shapes::free_all()`: the shapes of the last flight are forgotten, and these take their place.
- Four sprites: the ship on 0, two coins on 1 and 2 with the same shapes, the bang on 3.

```rust
let stick = joystick::port2();
if x % 8 == 4 {
    goal = autopilot(x + SHIP_X);
}
let dy = if stick.up() {
    -2
} else if stick.down() {
    2
} else {
    (goal as i16 - y as i16).clamp(-2, 2)
};
y = (y as i16 + dy).clamp(0, LOWEST as i16) as u16;
```

- The autopilot once every 8 frames, in a frame without a character step.
- The joystick moves 2 dots up or down; without it the ship goes towards `goal`, 2 dots at most.
- `as i16`: `y` has no sign, but `y + dy` can be below 0 for a moment. `clamp` keeps the ship inside.

```rust
x += 1;
view.scroll_to(x, 0);
if x % 8 == STEP {
    continue;
}
```

One dot further, and wait for the next picture. In a step frame `continue` starts the next round at once.

```rust
let solid = |px: u16, py: u16| CAVE.flags_at(px, py) & flags::SOLID != 0;
if solid(ship_x + 23, y + 10) || solid(ship_x + 8, y + 3) || solid(ship_x + 8, y + 17) {
```

- `solid` is a *closure*: a small function written where it is needed. It asks the map whether the
  character at a dot has the flag `SOLID`.
- `& flags::SOLID != 0`: a character can have several flags, one bit each; this looks at one.
- The ship's nose and two dots above and below its wings. Then the crash, the bang, and `play()` ends.

```rust
fn coins_near<const N: usize>(view: &Scroller<N>, coins: &mut [Figure; SHOWN], ship: &Figure, (x, y): (u16, u16), first: &mut usize, taken: &mut [bool]) -> u8 {
```

- `<const N: usize>`: the function works for a `Scroller` of any number of tiles.
- `&mut`: it changes the coins' sprites, `first` and `taken` for the caller.
- It skips the coins behind the screen, shows the next two, and gives the points of one the ship touches;
  `touches` only when the two are near, because comparing dots costs time.

```rust
fn print_number(n: u8) {
    let digits = [b'0' + n / 100, b'0' + n / 10 % 10, b'0' + n % 10];
    let first = digits.iter().position(|&d| d != b'0').unwrap_or(2);
    screen::print(core::str::from_utf8(&digits[first..]).unwrap_or("?"));
}
```

The points without `println!`: hundreds, tens and ones as characters, without the zeros in front.
Rust's own formatting of numbers would need 4 KB, which the program doesn't have (see below).

## The SDK's and the IDE's functions in this example

| Name | What it does here |
|---|---|
| `assets::title::PICTURE.show()` | the PETSCII title |
| `CAVE.show(x, y)`, `view.scroll_to`, `view.place`, `view.leave` | the map, its scrolling, sprites on it, back to text |
| `CAVE.flags_at(x, y)`, `flags::SOLID` | what the map editor says about a place |
| `CAVE.width()` | the cave's width in dots: 1920 |
| `CAVE_COIN` | the map's objects of the kind `COIN`: `x`, `y`, `value` |
| `SHIP.load().figure(Sprite::S0)` | a sprite with the editor's shapes |
| `show`, `hide`, `set_frame`, `animate`, `touches`, `actor().is_shown()` | a figure |
| `Shapes::free_all()` | room for the shapes of the next flight |
| `music::TITLE.play()`, `music::COIN.play()`, `music::BOOM.play()` | the tune, an effect |
| `joystick::port2()`, `keyboard::key()`, `keyboard::clear()` | the joystick and the keys |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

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

## Try this

- **A longer cave**: make it longer in the map editor, and put more coins into it: keep them 256 dots apart.
- **A rich coin**: give a coin the value 10 in the map editor.
- **Faster**: let the cave scroll 2 dots per picture. What has to change in `STEP`, and in the turns of
  the coins and the rock?
- **A second level**: a second map in `cave.tiles.ron`, and `play()` with it after the first.
- **Measure**: colour the border red before `coins_near` and black after it. How many lines is the stripe?
