# Music and sound effects

A tune from the tracker plays; keys 1, 2 and 3 play a coin, a jump and a crash on top of it. Open
`assets/music.song.ron` in the tracker to hear and change them.

![What it shows](picture.png)

**What you learn here:** what the SID's voices and envelopes are, how a tune from the tracker gets into
the program and plays by itself, how a sound effect borrows a voice and gives it back, what an effect's
priority does, and how the program can see how loud a voice is.

## The SID and its player

The **SID** is the C64's sound chip: three voices, each with a waveform, a pitch and an **envelope** that
says how loud it is over time. A **player** program changes its registers 50 times a second, in an
interrupt, while your program does something else.

The IDE puts its own player into the program with the song: `TITLE.play()` copies both to `$A000` and
starts it. From then on the tune plays by itself.

The tune in the tracker has three voices: voice 1 plays the lead (pattern 00, twice, then two half tones
lower), voice 2 the bass (pattern 01), voice 3 a drum (pattern 02). A row lasts 6 pictures (tempo 6).

## Effects on voice 3

A sound effect is a short list of steps in the tracker, one for each picture: waveform, pitch, pulse.
It takes voice 3 while it sounds, and then the tune has it back. Meanwhile the drum's notes are not heard.

![Four seconds of the three voices, with the jump, the crash and two coins on voice 3, one of them refused](pictures/voices.svg)

Each effect has a **priority**. One that plays is cut off only by one with the same or a higher priority:
the crash has 2, the coin and the jump 1, so a coin doesn't cut off a crash. A coin pressed during the
crash isn't played at all.

## How loud is voice 3?

Each voice has an **envelope** with four numbers from 0 to 15:

| Part | What it does | In the tracker |
|---|---|---|
| attack | how fast it gets loud when the note begins (the gate goes on) | `attack_decay`, upper digit |
| decay | how fast it then falls to the sustain level | `attack_decay`, lower digit |
| sustain | how loud it stays while the note is held: 0 to 15 of full | `sustain_release`, upper digit |
| release | how fast it fades when the note ends (the gate goes off) | `sustain_release`, lower digit |

![The envelopes of the coin, the jump and the crash, picture by picture, and the bar for the first picture](pictures/loudness.svg)

The SID lets the processor read only one envelope: voice 3's, at `$D41C` (`sid::ENV3`). The program reads
it in each picture and draws a bar as long as the voice is loud. At the start it plays the crash once,
so the bar shows something before you press a key.

## The program, piece by piece

```rust
mod assets;
use assets::music::{BOOM, COIN, JUMP, TITLE};
```

`src/assets.rs`, which the IDE writes from `assets/` each time it builds: the player, the song and its
tables, and a constant for the tune and each effect, by the names they have in the tracker.

```rust
const SCREEN: u16 = 0x0400;
const BAR_ROW: u8 = 16;
```

Where the text screen is in memory, and the row of the bar.

```rust
TITLE.play();
BOOM.play();
```

- `TITLE.play()`: the player and the song to `$A000`, and the tune starts. The program, with its
  variables, must end below `$A000`.
- `BOOM.play()`: the crash, once. An effect writes its number to `$A009`, where the player looks for it
  in each picture.

```rust
vic::wait_frames(1);
match keyboard::key() {
    Some(Key::Char('1')) => COIN.play(),
    Some(Key::Char('2')) => JUMP.play(),
    Some(Key::Char('3')) => BOOM.play(),
    _ => {}
}
```

- Once per picture. `keyboard::key()` gives the next key from the keyboard's buffer, or `None`.
- `Key::Char('1')`: the key 1. `_ => {}` does nothing for all other keys and for none.

```rust
let loud = sid::ENV3.read() / 8;
for i in 0..32u8 {
    let place = screen::cell(4 + i, BAR_ROW);
    mem::ram_write(SCREEN + place, if i < loud { 160 } else { b' ' });
    color_ram::write(place, if i < 20 { Color::Green } else if i < 28 { Color::Yellow } else { Color::Red });
}
```

- `sid::ENV3.read()`: voice 3's envelope, 0 to 255. Divided by 8: 0 to 31 squares.
- `screen::cell(column, row)`: the place on the screen, `row × 40 + column`. The bar begins in column 4.
- `160` is the screen code of a full square (a reversed space); `b' '` is an empty place.
- The colour RAM gives each square its colour: green, then yellow from 20, red from 28. It is written
  every time, also for empty places: simple, and fast enough.

## The SDK's and the IDE's functions in this example

| Name | What it does here |
|---|---|
| `TITLE.play()` | the song with its player to `$A000`; plays by itself from then on |
| `COIN.play()`, `JUMP.play()`, `BOOM.play()` | an effect on voice 3 |
| `sid::ENV3.read()` | how loud voice 3 is, 0 to 255 |
| `keyboard::key()` | the next key, or `None` |
| `screen::cell` | the place of a column and row |
| `mem::ram_write` | writes a byte into memory |
| `color_ram::write` | the colour of a place |
| `vic::wait_frames` | waits for the next picture |

`play` for the tune and the effects is in `src/assets.rs`; it uses the SDK's `SidTune`. In the editor, rest
the mouse on a name to see its description, or press F12 to go to it.

## Memory

| Address | What |
|---|---|
| `$A000`–... | the player and the song, under the BASIC ROM; the program must end below |
| `$A009` | where an effect's number goes; the player looks there in each picture |
| `$D400`–`$D41C` | the SID's registers; `$D41C` is voice 3's envelope |
| `$0400`, `$D800` | the screen and its colours, for the bar |

## Try this

- **A higher coin**: change the coin's pitch in the tracker (`41B4` and `57B4`), and listen.
- **The fire button**: play the jump with the joystick's fire button (`joystick::port2().fire()`, see the
  example *input*).
- **A longer crash**: give BOOM a larger release (`sustain_release: 0x08`). How does the bar change?
- **A coin over the crash**: give COIN priority 2. What happens when you press 3 and then 1?
- **The bar for the tune**: press no key and watch the drum on voice 3.
