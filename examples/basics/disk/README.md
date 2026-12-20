# Disk I/O

Three levels are files on the disk; the program loads them one after the other and draws them. The high
score is a file on the disk too: it is read at the start, and a new one is saved and read back.

![What it shows](picture.png)

**What you learn here:** how files get from the PC onto the program's disk, how the program loads them,
why a text's bytes are not the screen's codes, how a number becomes two bytes and back, and how a file is
replaced safely.

## From the PC to the disk

A C64 doesn't load from its own memory but from the **1541**, a disk drive with a processor of its own,
over a slow serial cable. The KERNAL in ROM knows how to talk to it: open a file by its name, read bytes,
close it. `file::load` does all three.

![A level's way: the text file on the PC, the disk the build makes, file::load in the program, and the three levels on the screen](pictures/journey.svg)

The build makes a disk image with the program and the files from `levels/`. `example.toml` lists them, and
the IDE writes them into the project's `Cargo.toml`:

```toml
[package.metadata.c64]
disk-name = "levels"

[[package.metadata.c64.files]]
path = "levels/level1.txt"
name = "level1"
type = "data"
```

- `disk-name`: the disk's name, up to 16 characters.
- `path`: the file on the PC, seen from `Cargo.toml`. `name`: its name on the disk.
- `type = "data"`: a file for `file::load`. On the disk it is a PRG file that begins with two bytes of an
  address; `file::load` leaves them out again.

**Debug > Start Without Debugging** (Ctrl+F5) puts the disk into drive 8, not only the program into
memory, so the files are there. The drive's light is on while it loads: that takes a few seconds, as on a
real C64.

## From the text's bytes to the screen

![What draw() makes of each byte of a level: its screen code and colour](pictures/codes.svg)

The levels are text: rows of 12 characters, each row ending with `\n`. `draw` puts each character on the
screen, but the screen memory doesn't take the PC's character codes: it takes the C64's **screen codes**,
so `@` (64) becomes 0, and a wall becomes 160, a full square.

## The high score

![The score as two bytes, the three steps of file::replace, and reading it at the next start](pictures/score.svg)

A `u16` is two bytes. `to_le_bytes` gives them with the low one first, as the 6502 keeps numbers, and
`from_le_bytes` makes the number again.

Saving is `file::replace`: a disk can't have two files with the same name, so the old high score goes
first, but only when the new one fits. The second start of the program finds it.

## The program, piece by piece

```rust
static LEVELS: [&str; 3] = ["level1", "level2", "level3"];
const BEST: &str = "best";
const SCREEN: u16 = 0x0400;
```

The files' names on the disk, and where the text screen is in memory.

```rust
let mut two = [0u8; 2];
let best = match file::load(BEST, &mut two) {
    Ok(2) => u16::from_le_bytes(two),
    _ => 0,
};
```

- `file::load(name, &mut bytes)` reads the file into `bytes` and gives how many came, or an error.
- `Ok(2)`: exactly two bytes. Everything else, also "no such file" on a new disk, gives 0.

```rust
for (n, name) in LEVELS.iter().enumerate() {
    let mut level = [0u8; 200];
    let length = match file::load(name, &mut level) {
        Ok(l) => l,
        Err(e) => {
            println!("{name}: {e}");
            continue;
        }
    };
    let coins = draw(&level[..length], 1 + n as u8 * 13, 4);
    score += coins as u16 * 10;
}
```

- `enumerate()` gives each name with its number `n`: 0, 1, 2.
- `[0u8; 200]`: room for a level. A file that is bigger gives `TooBig`.
- `Err(e)`: `{e}` prints what went wrong, as text; `continue` goes on with the next level.
- `&level[..length]`: only the bytes that came. Level `n` is drawn at column `1 + n × 13`, row 4.
- 10 points for each coin.

```rust
if score > best {
    match file::replace(BEST, &score.to_le_bytes()) {
        Ok(()) => println!("Saved."),
        Err(e) => println!("Not saved: {e}"),
    }
```

Only a new high score is saved; then it is read back from the disk, to be sure.

```rust
fn draw(text: &[u8], column: u8, row: u8) -> u8 {
    let (mut x, mut y, mut coins) = (0u8, 0u8, 0u8);
    for &c in text {
        if c == b'\n' {
            (x, y) = (0, y + 1);
            continue;
        }
        let (code, color) = match c {
            b'#' => (160, Color::Brown),
            b'*' => {
                coins += 1;
                (b'*', Color::Yellow)
            }
            b'@' => (0, Color::White),
            _ => (b' ', Color::Black),
        };
        if x < 12 && row + y < 25 {
            let place = screen::cell(column + x, row + y);
            mem::ram_write(SCREEN + place, code);
            color_ram::write(place, color);
        }
        x += 1;
    }
    coins
}
```

- `x`, `y`: the place in the level. `\n` starts the next row.
- `match` gives each character its screen code and colour, and counts the coins.
- `x < 12 && row + y < 25`: only what fits, so a wrong file can't write past the screen.
- `screen::cell(column, row)` is the place, `row × 40 + column`; the code goes to `$0400 + place`, the
  colour to the colour RAM.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `file::load(name, &mut bytes)` | reads a file; how many bytes, or an error |
| `file::replace(name, &bytes)` | writes a file, in place of the old one, if it fits |
| `file::Error` | what went wrong, as text: no drive, no disk, no such file, the disk is full, too big |
| `u16::from_le_bytes`, `to_le_bytes` | a number from two bytes and back (Rust's own) |
| `screen::cell`, `mem::ram_write`, `color_ram::write` | a character on the screen |
| `[package.metadata.c64]` in `Cargo.toml` | the disk's name and files |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| in the program | 200 bytes for a level, 2 for the high score: the files are loaded there |
| `$0400`–`$07E7` | the text screen, where the levels are drawn |
| on the disk | 35 tracks of 17 to 21 blocks of 256 bytes: 664 blocks free on an empty disk |

## Try this

- **A fourth level**: draw `levels/level4.txt`, add it to `Cargo.toml` and to `LEVELS` (`[&str; 4]`), and
  give `draw` a place for it: four levels of 12 don't fit beside each other.
- **A broken level**: rename `level2` in `LEVELS` to `level9`. What does the program say?
- **The time instead of the points**: save `irq::frames()` or a counter of your own.
- **Three best scores**: keep them in one file of 6 bytes.
