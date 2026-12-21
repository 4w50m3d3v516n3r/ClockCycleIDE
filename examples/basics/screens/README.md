# REU and GeoRAM

Four screens, each drawn once and put away into a RAM expansion: then the program only brings them back, one
every second. A whole screen with its colours comes back faster than the beam draws a tenth of a picture.

![What it shows](picture.png)

**What you learn here:** what an REU and a GeoRAM are, how the program finds one and gets a part of it by name,
how bytes go in and out, why the colours need a call of their own, and how VICE gets an expansion.

## More memory, outside the C64

64 KB is all a C64 has: the program, its data and the screen share them. An **expansion** plugs into the port
at the back and adds much more. The processor can't see that memory directly: bytes are copied in and out.

- An **REU** (RAM Expansion Unit) has a chip of its own that copies: it takes the bus from the processor and moves
  one byte in every cycle. Commodore's had 128, 256 or 512 KB; clones and the Ultimate cartridges have up to 16 MB.
- A **GeoRAM** shows one page of its memory, 256 bytes, at `$DE00`–`$DEFF`; two registers choose which page. The
  processor copies, about 16 cycles a byte: slower than an REU, thousands of times faster than a disk.

The SDK's `expansion` has one API for both. This program runs with either.

![The C64's memory and the expansion's: the catalogue in its first page, the part named "screens" with four screens of 2 KB, and what stash and fetch copy](pictures/expansion.svg)

## The expansion in VICE

`project.toml` gives VICE an REU of 512 KB:

```toml
[vice]
model = "pal"
expansion = "reu"
expansion-size = 512
```

Start Debugging (F5) and Start Without Debugging (Ctrl+F5) start VICE with it. Write `"georam"` instead, and the same program says "kept in the GeoRAM".
Without these lines, VICE has no expansion, and the program says so and ends.

## Shared by name

Other parts of a program may want the expansion too: the SDK's `ui` keeps what its boxes cover there, a RAM
disk its files. So nobody just takes it. The first page of the expansion is a **catalogue**: `claim("screens", 8192)`
looks for 8 KB that nobody has, writes the name and the place into the catalogue, and gives a `Region`, the part
that belongs to the program. Asked again with the same name, it gives the same part, also after a reset: as long
as the power stays on, the bytes stay there too.

## How long it takes

| | to start | a byte | a screen of 1,000 bytes |
|---|---|---|---|
| REU | about 720 cycles | 1.1 cycles | about 2,000 cycles, a tenth of a picture |
| GeoRAM | about 1,460 cycles | 16 cycles | about 17,000 cycles, most of a picture |

The program waits until the beam is below the picture (`vic::wait_line(vic::LAST_LINE + 1)`) before it copies: with
an REU, both copies are done before the next picture begins, and nobody sees half a screen.

## The program, piece by piece

```rust
const SCREEN: u32 = 2048;
const COLORS: [(Color, Color); 4] = [(Color::Blue, Color::LightBlue), (Color::Brown, Color::Yellow), (Color::Green, Color::LightGreen), (Color::Red, Color::LightRed)];
```

- Each screen gets 2 KB of the expansion: its 1,000 characters at the beginning, its 1,000 colours 1 KB further on.
- `COLORS`: the dark and the light colour of each of the four screens.

```rust
let Some(mut found) = expansion::find() else {
    println!("No REU or GeoRAM here.");
    println!("In VICE: -reu -reusize 512");
    return;
};
```

- `expansion::find()` looks for an REU, and if there is none, for a GeoRAM: `Some(Expansion)` or `None`. It writes a
  few test bytes and puts back what was there.
- `let ... else`: without an expansion the program says what VICE needs, and ends.

```rust
let Ok(screens) = found.claim("screens", 4 * SCREEN) else {
    println!("The expansion is full.");
    return;
};
```

`claim` gives the part of 8 KB named "screens", or an error: the expansion is full, it already has 15 names, or
"screens" was claimed with another length.

```rust
for n in 0..4u8 {
    draw(n, &found);
    screens.stash(n as u32 * SCREEN, 0x0400, 1000);
    screens.stash_io(n as u32 * SCREEN + 1024, color_ram::BASE, 1000);
}
```

- `draw` paints screen `n` the slow way, character by character.
- `stash(at, address, len)` copies `len` bytes of the C64's memory from `address` to the place `at` in the region:
  the 1,000 characters from `$0400`. Commodore's BASIC 7 called this STASH.
- `stash_io` does the same for the colour RAM at `$D800` (`color_ram::BASE`). It is a chip, not memory: `stash`
  always reads the RAM, also where chips are, and would get the RAM below them.

```rust
let mut n = 0;
loop {
    vic::wait_line(vic::LAST_LINE + 1);
    screens.fetch(n * SCREEN, 0x0400, 1000);
    screens.fetch_io(n * SCREEN + 1024, color_ram::BASE, 1000);
    vic::wait_frames(50);
    n = (n + 1) % 4;
}
```

- `fetch` and `fetch_io` copy the other way: from the expansion into the screen and the colour RAM.
- `vic::wait_frames(50)`: one second on a PAL C64. `% 4` goes from screen 4 back to screen 1.

```rust
fn draw(n: u8, found: &expansion::Expansion) {
    screen::clear();
    let (dark, light) = COLORS[n as usize];
    for row in 0..25u8 {
        let mut stripe = [0xA0u8; 40];
        for (column, code) in stripe.iter_mut().enumerate() {
            if (column as u8 + row + 2 * n) % 8 < 4 {
                *code = 0xE0;
            }
        }
        screen::draw_block(0, row, 40, &stripe, |code| if code == 0xE0 { light } else { dark });
    }
```

- Each row is 40 screen codes: `$A0` and `$E0` both look like a full square. The program uses the two codes only to
  tell the colours apart.
- `(column + row + 2 × n) % 8 < 4`: four squares light, four dark, one place further in each row: diagonal stripes.
  `2 × n` moves them on each screen.
- `screen::draw_block(column, row, width, codes, colour)` writes the codes, and the colour that the function gives
  for each.

```rust
let kind = match found.kind() {
    expansion::Kind::Reu => "REU",
    expansion::Kind::GeoRam => "GeoRAM",
};
println!("kept in the {kind}");
screen::move_to(8, 13);
println!("of {} KB", found.size() / 1024);
```

`kind()` says which expansion was found, `size()` how many bytes it has: 524,288 for 512 KB.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `expansion::find()` | an REU or a GeoRAM, or `None` |
| `Expansion::claim(name, len)` | a part of the expansion that belongs to the program, by name |
| `Expansion::kind()`, `size()` | which one, and how big |
| `Region::stash(at, address, len)` | from the C64's RAM into the expansion |
| `Region::fetch(at, address, len)` | from the expansion into the C64's RAM |
| `stash_io`, `fetch_io` | the same for the colour RAM and the chips, as the processor sees them |
| `screen::draw_block` | a row of screen codes with their colours |
| `vic::wait_line`, `vic::wait_frames` | waits for a line of the beam, or for whole pictures |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$0400`–`$07E7` | the text screen: what `fetch` brings back |
| `$D800`–`$DBE7` | the colour RAM: what `fetch_io` brings back |
| `$DF00`–`$DF0A` | the REU's registers (a GeoRAM's are at `$DFFE`, `$DFFF`, its page at `$DE00`) |
| expansion `$00000`–`$000FF` | the catalogue: who has claimed which part |
| expansion, 8 KB | "screens": four times 1,000 characters and 1,000 colours |

## Try this

- **A GeoRAM**: write `expansion = "georam"` into `project.toml`. Look closely: the copy takes longer than a picture,
  and for a moment the beam shows part of the old screen and part of the new one.
- **No expansion**: delete the two lines. What does the program say?
- **Faster**: `vic::wait_frames(5)` instead of 50: ten screens a second, and still no half ones with an REU.
- **Eight screens**: `claim("screens", 8 * SCREEN)` and `% 8`. VICE keeps the expansion's bytes while it is open, so
  its catalogue still has "screens" with 8 KB from the run before, and `claim` gives an error: the program says the
  expansion is full. `found.release("screens");` before the claim frees the name.
