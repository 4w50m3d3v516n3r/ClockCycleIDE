# Keyboard and joystick

A square that the joystick in port 2 moves, or the cursor keys; fire or the space bar gives it another
colour. Letters you type appear below.

![What it shows](picture.png)

**What you learn here:** how a game asks the joystick and the keyboard, why it does so once per
picture, how fire counts only once per press, and how the square stays inside its field.

## The field

The square moves in a field of columns 1 to 38 and rows 5 to 18. Four constants name its edges, and
everything else is worked out from them: the frame one place outside, the limits of each step.

![The screen: the frame, the field inside it with its four constants, the square at (20, 11), and the row for typed letters](pictures/field.svg)

## Once per picture

The program runs in a loop that waits for each new picture: `vic::wait_frames(1)` returns 50 times a
second on a European C64, 60 times on an American one. In each round it asks what is pressed **now**.
That is how games read their controls: not "tell me when a key comes", but "what is down at this
moment". The square moves at most one place per picture: 50 places a second while the stick is held.

![One round of the loop; the joystick's five switches in $DC00; and fire, held for four pictures, which gives a new colour only once](pictures/round.svg)

The joystick is five switches, read through the **CIA 1** chip at `$DC00`: up, down, left, right and
fire. A pressed switch connects its wire to 0 volts, so it reads as a 0 bit; `joystick::port2()` turns
that round and gives all five at once, as `true` for pressed.

**Fire counts once.** The program keeps what fire was in the last round (`fire_before`) and reacts only
when it changes from up to down. Without that, the colour would race through all 15 while you hold
the button, a new one in every picture.

**The keyboard is a queue.** It is a matrix of 8 × 8 wires, also on CIA 1. The KERNAL looks at it 60
times a second in its interrupt and puts each new key into a buffer of 10. `keyboard::key()` takes the
next one out, as a `Key`: `Key::Left`, `Key::Char('a')` and so on, or `None` if there is none. So no key
gets lost when the program is busy for a moment, unlike the joystick, which is only what it is now.

## The program, piece by piece

```rust
const SQUARE: u8 = 160;
const EMPTY: u8 = b' ';
const LEFT: u8 = 1;
const RIGHT: u8 = 38;
const TOP: u8 = 5;
const BOTTOM: u8 = 18;
const TYPED_ROW: u8 = 21;
```

- `SQUARE` is character 160, a full square (a space in reverse); `EMPTY` is a space, `b' '` the byte of
  the letter, 32.
- `LEFT`, `RIGHT`, `TOP`, `BOTTOM`: the first and last column and row where the square may be.
- `TYPED_ROW`: the row where typed letters appear.

```rust
fn put(column: u8, row: u8, code: u8, color: Color) {
    let place = screen::cell(column, row);
    mem::ram_write(SCREEN + place, code);
    color_ram::write(place, color);
}
```

A small function of the program's own: one character in one colour at one place. `screen::cell` gives
the place's number (row × 40 + column), which is the same in screen memory (`$0400` on) and colour
memory (`$D800` on). The example `hello` explains the two memories with a drawing.

```rust
for column in LEFT - 1..=RIGHT + 1 {
    put(column, TOP - 1, SQUARE, Color::DarkGray);
    put(column, BOTTOM + 1, SQUARE, Color::DarkGray);
}
```

The frame: two rows of grey squares, from column 0 to 39, above and below the field. `..=` includes
the last number. A second loop draws the two columns at the sides.

```rust
let (mut x, mut y, mut color) = (20u8, 11u8, 7u8);
let mut typed = 0u8;
let mut fire_before = false;
```

- `x`, `y`: the square's place, in the middle of the field. `color`: its colour's number, 7 (yellow).
- `typed`: how many letters were typed so far.
- `fire_before`: whether fire was down in the last picture.

```rust
vic::wait_frames(1);
let stick = joystick::port2();
let (mut left, mut right, mut up, mut down) = (stick.left(), stick.right(), stick.up(), stick.down());
let mut next_color = stick.fire() && !fire_before;
fire_before = stick.fire();
```

- Wait for the next picture, then read the joystick once and keep its four directions.
- `next_color` is true only if fire is down now **and** wasn't before: the moment it was pressed.

```rust
match keyboard::key() {
    Some(Key::Left) => left = true,
    Some(Key::Right) => right = true,
    Some(Key::Up) => up = true,
    Some(Key::Down) => down = true,
    Some(Key::Char(' ')) => next_color = true,
    Some(Key::Char(c)) if typed < 27 => {
        screen::move_to(12 + typed, TYPED_ROW);
        print!("{c}");
        typed += 1;
    }
    _ => {}
}
```

- `match` compares the key with each line, top to bottom, and takes the first that fits.
- The cursor keys set the same directions as the joystick; the space bar is fire.
- `Some(Key::Char(c)) if typed < 27`: any other letter, as long as there is room. Columns 12 to 38 are
  27 places; `c` is the letter, printed at column `12 + typed`.
- `_ => {}`: anything else (no key, another key, a full row) does nothing.

```rust
put(x, y, EMPTY, Color::Black);
if left && x > LEFT {
    x -= 1;
}
...
if next_color {
    color = color % 15 + 1;
}
put(x, y, SQUARE, Color::from_nibble(color));
```

- Rub the square out, take the step, draw it again: that is how things move on a text screen.
- `x > LEFT`: a step to the left only if the field goes on there. The same for the other three
  directions. So `x` and `y` never leave the field, and `x -= 1` can never go below 0.
- `color % 15 + 1`: the next colour from 1 to 15, then 1 again. Black (0) is left out: a black square on
  a black background can't be seen.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `vic::wait_frames` | waits for the next picture (or several) |
| `joystick::port2` | the joystick in port 2 now: `.up()`, `.down()`, `.left()`, `.right()`, `.fire()` |
| `keyboard::key` | the next key from the keyboard's buffer, or `None` |
| `Key` | what a key is: `Key::Left`, `Key::Char('a')`, `Key::Return` … |
| `screen::cell`, `mem::ram_write`, `color_ram::write` | a character and its colour at a place |
| `screen::move_to`, `print!`, `println!` | text at the cursor |

In the editor, rest the mouse on a name to see the SDK's own description, or press F12 to go to it.
**Help > SDK Reference** has all of them.

## Memory

| Address | What |
|---|---|
| `$0400`–`$07E7` | the text screen; the square is character 160 |
| `$D800`–`$DBE7` | the colour of each place |
| `$DC00`, `$DC01` | CIA 1: the joystick in port 2, the keyboard's rows |
| `$0277`–`$0280`, `$C6` | the KERNAL's keyboard buffer and how many keys are in it |

## Port 1 or port 2

Games for one player use **port 2**. Port 1 shares its wires with the keyboard: a joystick there types
letters, and some keys look like the joystick. In VICE without a real joystick, choose keys of the PC
for port 2 in **Settings > Input devices > Joystick**.

## Try this

- **A trail**: don't rub the square out at its old place. What does the field look like after a while?
- **Faster**: two places per picture. What must change in the four `if`s so the square still stays
  inside?
- **Two players**: `joystick::port1()` reads the other port. Give it a second square in another colour.
- **Backspace**: `Key::Delete` is the C64's DEL key. Let it take the last typed letter away.
- **Slower**: `vic::wait_frames(2)` waits two pictures. What changes, and what does the keyboard do
  when you type fast?
