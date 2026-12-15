+++
id = "envelope"
title = "The SID's voices"
sdk = "0.1"
requires = ["frames"]
minutes = 20
+++

The SID makes the C64's sound: three *voices*, each a tone of its own. A voice has a frequency, how high
it sounds; a waveform, how it sounds; and an *envelope*, how loud it is from moment to moment.

## A note

Four calls play a note: the volume of all voices, the envelope, and the note itself.

```rust
    sid::set_volume(15);
    sid::set_envelope(Voice::V3, 0, 9, 0, 0);
    sid::start_note(Voice::V3, 7000, VoiceControl::SAWTOOTH);
```

7000 is the frequency: the higher, the higher the note. A voice's frequency is 16 bits in two registers,
the low byte first: voice 1's in $D400 and $D401.

```quiz
ask = "value"
question = "sid::set_freq(Voice::V1, 0x1D45) writes two bytes. Which one goes to $D401?"
code = "sid::set_freq(Voice::V1, 0x1D45)"
answer = 0x1D
why = "$D401 holds the high byte: $1D, which is 29. $45 goes to $D400."
```

## Attack, decay, sustain, release

`set_envelope(voice, attack, decay, sustain, release)` takes four numbers from 0 to 15:

- **attack**: how fast the note gets loud, from 2 ms (0) to 8 s (15);
- **decay**: how fast it then falls to the sustain level;
- **sustain**: how loud it stays while the note is held, 0 is silent and 15 as loud as it gets;
- **release**: how fast it fades out when the note ends.

Attack 0, decay 9 and sustain 0 sound plucked, like a guitar: loud at once, and gone in less than a
second. Sustain 15 sounds like an organ: it stays as long as the note is held.

## Listen to it

The SID tells how loud voice 3 is at this moment: its envelope, 0 to 255, in $D41C. This program shows it as
a bar. Open it as a project and watch the plucked note fade.

```rust program
#![no_std]
#![no_main]

use c64::prelude::*;
use sid::VoiceControl;

c64::main!(start);

fn start() {
    screen::clear();
    sid::set_volume(15);
    sid::set_envelope(Voice::V3, 0, 9, 0, 0);
    loop {
        sid::start_note(Voice::V3, 7000, VoiceControl::SAWTOOTH);
        for _ in 0..100 {
            vic::wait_frames(1);
            let loud = sid::ENV3.read() / 8;
            screen::move_to(0, 10);
            for column in 0..32 {
                print!("{}", if column < loud { '=' } else { ' ' });
            }
        }
        sid::end_note(Voice::V3, VoiceControl::SAWTOOTH);
    }
}
```

## Your turn

The note is plucked: after a second it is silent, although it is still held. Make it **stay loud** as
long as it is held, like an organ, with the same attack and decay.

```exercise
hints = [
    "The sustain level is the fourth number of set_envelope.",
    "sid::set_envelope(Voice::V3, 0, 9, 15, 0): sustain 15 is as loud as it gets.",
]
```
