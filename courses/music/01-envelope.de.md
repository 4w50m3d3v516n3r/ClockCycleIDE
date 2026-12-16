+++
id = "envelope"
title = "Die Stimmen des SID"
sdk = "0.1"
requires = ["frames"]
minutes = 20
+++

Der SID macht den Klang des C64: drei *Stimmen*, jede ein eigener Ton. Eine Stimme hat eine Frequenz, wie hoch
sie klingt; eine Wellenform, wie sie klingt; und eine *Hüllkurve*, wie laut sie von Moment zu Moment ist.

## Eine Note

Vier Aufrufe spielen eine Note: die Lautstärke aller Stimmen, die Hüllkurve und die Note selbst.

```rust
    sid::set_volume(15);
    sid::set_envelope(Voice::V3, 0, 9, 0, 0);
    sid::start_note(Voice::V3, 7000, VoiceControl::SAWTOOTH);
```

7000 ist die Frequenz: je höher, desto höher die Note. Die Frequenz einer Stimme hat 16 Bits in zwei Registern,
das niedrige Byte zuerst: die von Stimme 1 in $D400 und $D401.

```quiz
ask = "value"
question = "sid::set_freq(Voice::V1, 0x1D45) schreibt zwei Bytes. Welches kommt nach $D401?"
code = "sid::set_freq(Voice::V1, 0x1D45)"
answer = 0x1D
why = "$D401 enthält das hohe Byte: $1D, also 29. $45 kommt nach $D400."
```

## Attack, Decay, Sustain, Release

`set_envelope(voice, attack, decay, sustain, release)` nimmt vier Zahlen von 0 bis 15:

- **Attack**: wie schnell die Note laut wird, von 2 ms (0) bis 8 s (15);
- **Decay**: wie schnell sie danach auf die Sustain-Lautstärke fällt;
- **Sustain**: wie laut sie bleibt, solange die Note gehalten wird; 0 ist still und 15 so laut wie möglich;
- **Release**: wie schnell sie ausklingt, wenn die Note endet.

Attack 0, Decay 9 und Sustain 0 klingen gezupft, wie eine Gitarre: sofort laut und in weniger als einer
Sekunde weg. Sustain 15 klingt wie eine Orgel: Er bleibt, solange die Note gehalten wird.

## Hör es dir an

Der SID verrät, wie laut Stimme 3 gerade ist: ihre Hüllkurve, 0 bis 255, in $D41C. Dieses Programm zeigt sie als
Balken. Öffne es als Projekt und sieh zu, wie die gezupfte Note verklingt.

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

## Du bist dran

Die Note ist gezupft: Nach einer Sekunde ist sie still, obwohl sie noch gehalten wird. Lass sie **laut bleiben**,
solange sie gehalten wird, wie eine Orgel, mit demselben Attack und Decay.

```exercise
hints = [
    "Die Sustain-Lautstärke ist die vierte Zahl von set_envelope.",
    "sid::set_envelope(Voice::V3, 0, 9, 15, 0): Sustain 15 ist so laut wie möglich.",
]
```
