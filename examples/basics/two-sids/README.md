# Two SIDs, twice a frame

The tune from the tracker plays six voices: 1 to 3 on the C64's SID, 4 to 6 on a second one at `$D420`. Its
player runs twice in each frame. A bar for each SID shows how loud its voice 3 is. Open
`assets/music.song.ron` in the tracker: **Second SID** and **Speed** are in the song's settings.

![What it shows](picture.png)

**What you learn here:** where a second SID sits in memory and why `$D420` works, how the program reads a
register that the SDK has no name for, what multispeed is and who calls the player how often, and how
two clocks, frames and calls, are counted.

## A second SID

Many C64s have one today, on a board such as SIDFX or ARM2SID, or in an Ultimate, and VICE has it when the
IDE starts it for this project. It is a whole SID: three more voices and a filter of its own. The player
writes voices 4 to 6 there.

![The first SID's 29 registers, the second SID's, and the SID's 32 places from $D400 to $D7FF](pictures/sids.svg)

The C64's SID only looks at the lowest 5 bits of its address, so it answers at `$D400`, `$D420`, `$D440`
and so on up to `$D7E0`: 32 copies of the same chip. A second SID takes one of these places (or one at
`$DE00`). Without one, `$D420` to `$D43F` are only another view of the first: the second bar shows the
first SID's voice 3.

## Twice a frame

**Multispeed** gives finer vibrato, slides and tables: everything the player does in a call happens twice as
often. The rows count calls, so this song's tempo is 12 instead of 6, and they last as long. Sound effects
still step once a frame.

![Three frames: the raster interrupt once, the player twice, the effects once in each](pictures/speed.svg)

The SDK's `SidTune` plays a tune from CIA 1's timer. The player's `init` sets the timer to half a frame, and
the SID file that the IDE writes for such a song says that the tune sets the timer itself. The SDK keeps it,
and counts each call on the music's clock: `sound::music_time()` runs twice as fast as the frames.

## The program, piece by piece

```rust
const ENV6: RO<u8> = unsafe { RO::at(0xD43C) };
```

- The SDK has `sid::ENV3` for the first SID's voice 3 envelope (`$D41C`), but no name for the second SID's.
  `RO::at(0xD43C)` makes one: a register at that address that the program may only read (`RO`, read only).
- `0xD43C` is `$D41C + $20`: the same register in the second SID.
- `unsafe`: Rust can't check that something is at that address; the comment above it says why it is all
  right (`SAFETY`).

```rust
extern "C" fn nothing() {}
static TICK: [Raster; 1] = [Raster::new(251, nothing)];
```

A raster table with one entry at line 251, below the picture, whose function does nothing. The SDK counts
`irq::frames()` only while a raster table runs: this one is only for that.

```rust
fn bar(row: u8, loud: u8) {
    for i in 0..32u8 {
        let place = screen::cell(4 + i, row);
        mem::ram_write(SCREEN + place, if i < loud / 8 { 160 } else { b' ' });
        color_ram::write(place, if i < 20 { Color::Green } else if i < 28 { Color::Yellow } else { Color::Red });
    }
}
```

The bar of the example *music*, as a function, for two rows: `loud / 8` squares of 32, green, then yellow
from 20, red from 28.

```rust
TITLE.play();
irq::set_rasters(&TICK);
let (calls, frames) = (sound::music_time(), irq::frames());
```

- `TITLE.play()`: the player and the song to `$A000`; the player's `init` sets the timer, and from now on
  the SDK calls the player twice a frame.
- `irq::set_rasters(&TICK)`: the raster table runs, and the SDK counts frames.
- Both clocks are noted now, to count from here.

```rust
vic::wait_frames(1);
bar(12, sid::ENV3.read());
bar(16, ENV6.read());
let n = irq::frames().wrapping_sub(frames);
if n >= 50 {
    screen::move_to(1, 20);
    print!("Calls of the player in a frame: {}", sound::music_time().wrapping_sub(calls) / n);
}
```

- Once per picture, both bars.
- `n`: frames since the start. After 50 (a second) the program prints calls divided by frames: 2.
- `wrapping_sub`: both clocks start at 0 again after 65,535; the difference stays right across that.

## The SDK's and the IDE's functions in this example

| Name | What it does here |
|---|---|
| `TITLE.play()` | the song with its player; the SDK calls it as often as the timer says |
| `sid::ENV3.read()` | how loud voice 3 is, 0 to 255 |
| `RO::at(0xD43C)` | a read-only register at an address: the second SID's voice 3 envelope |
| `Raster::new(line, function)`, `irq::set_rasters` | a raster table: a function at a line in each frame |
| `irq::frames()` | frames, while a raster table runs |
| `sound::music_time()` | calls of the player |
| `screen::cell`, `mem::ram_write`, `color_ram::write` | the bars |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$A000`–... | the player and the song, under the BASIC ROM; the program must end below |
| `$D400`–`$D41C` | the first SID's registers |
| `$D420`–`$D43C` | the second SID's |
| `$DC04`–`$DC05` | CIA 1's timer A: 9827, an interrupt every 9828 cycles, half a frame |

## Try this

- **Faster**: set **Speed** to 4 times a frame in the tracker, and the tempo to 24. What does the program
  print now?
- **Another place**: move the second SID to `$D500` in the tracker, and change `ENV6` to `0xD51C`. VICE
  follows when you start the program again.
- **Swap the voices**: give voice 6 the lead and voice 3 the drum: the bars change places.
- **Without a second SID**: set **Second SID** to *None* (the tracker takes voices 4 to 6 away; Ctrl+Z brings
  them back). What do the bars show, and why?
