# Two SIDs, twice a frame

The tune from the tracker plays six voices: 1 to 3 on the C64's SID, 4 to 6 on a second one at `$D420`. Its
player runs twice in each frame. A bar for each SID shows how loud its voice 3 is. Open
`assets/music.song.ron` in the tracker: **Second SID** and **Speed** are in the song's settings.

![What it shows](picture.png)

## Why it works

**A second SID.** Many C64s have one today, on a board such as SIDFX or ARM2SID, or in an Ultimate, and VICE has it when the
IDE starts it for this project. It sits where the C64 has room for it, at `$D420`, `$D500` or `$DE00`, and
it is a whole SID: three more voices and a filter of its own. The player writes voices 4 to 6 there. Without
a second SID, `$D420` to `$D43F` are only another view of the first one: the second bar would be the first.

**Twice a frame** (multispeed) gives finer vibrato, slides and tables: everything the player does in a call
happens twice as often. The rows count calls, so this song's tempo is 12 instead of 6. Sound effects still
step once a frame.

The SDK's `SidTune` plays a tune from CIA 1's timer. The player's `init` sets the timer to half a frame, and
the SID file that the IDE writes for such a song says that the tune sets the timer itself. The SDK keeps it,
and counts each call on the music's clock: `sound::music_time()` runs twice as fast as the frames.

```rust
    TITLE.play();
    irq::set_rasters(&TICK);
        bar(16, ENV6.read());
            print!("Calls of the player in a frame: {}", sound::music_time().wrapping_sub(calls) / n);
```

## Memory

| Address | What |
|---|---|
| `$A000`–... | the player and the song, under the BASIC ROM; the program must end below |
| `$D400`–`$D41C` | the first SID's registers |
| `$D420`–`$D43C` | the second SID's |
| `$DC04`–`$DC05` | CIA 1's timer A: half a frame, 9,827 cycles |

## The SDK and the IDE

| What | Does |
|---|---|
| `TITLE.play()` | the song with its player; the SDK calls it as often as the timer says |
| `sid::ENV3.read()` | how loud voice 3 is, 0 to 255 |
| `RO::at(0xD43C)` | the same for the second SID |
| `irq::frames()` | frames, while a raster table runs |
| `sound::music_time()` | calls of the player |
| the tracker | six columns with a second SID; it plays both on your PC |

## Try this

- Set **Speed** to 4 times a frame in the tracker, and the tempo to 24.
- Move the second SID to `$D500`: VICE follows when you start the program again.
- Give voice 6 the lead and voice 3 the drum: the bars change places.
