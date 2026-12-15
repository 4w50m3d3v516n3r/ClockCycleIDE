# Music and sound effects

A tune from the tracker plays; the keys 1, 2 and 3 play a coin, a jump and a crash on top of it. Open
`assets/music.song.ron` in the tracker to hear and change them.

![What it shows](picture.png)

## Why it works

The **SID** is the C64's sound chip: three voices, each with a waveform, a pitch and an **envelope** that
says how loud it is over time (attack, decay, sustain, release). A player program changes its registers
50 times a second, in an interrupt, while your program does something else.

The IDE puts its own player into the program with the song: `TITLE.play()` copies both to `$A000` and
starts it. A sound effect takes voice 3 while it sounds, and then the tune has it back. That is why the
crash has a higher priority than the coin: a coin doesn't cut off a crash.

The bar shows how loud voice 3 is now: the SID lets the processor read only that one envelope
(`sid::ENV3`). At the start the program plays the crash once, so the bar shows something before you
press a key.

## Memory

| Address | What |
|---|---|
| `$A000`–... | the player and the song, under the BASIC ROM; the program must end below |
| `$A009` | where an effect's number goes; the player looks there in each picture |
| `$D400`–`$D41C` | the SID's registers |

## The SDK and the IDE

| What | Does |
|---|---|
| `TITLE.play()` | the song with its player; plays by itself from then on |
| `COIN.play()` | an effect on voice 3 |
| `sid::ENV3.read()` | how loud voice 3 is, 0 to 255 |
| the tracker | patterns, instruments, effects; it plays them on your PC |

## Try this

- Make the coin higher in the tracker, and listen.
- Play the jump with the joystick's fire button.
- Give the tune a third voice, and watch the bar move with it.
