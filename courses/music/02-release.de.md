+++
id = "release"
title = "Noten, die enden"
sdk = "0.1"
requires = ["envelope"]
minutes = 15
+++

Eine Note klingt, solange sie gehalten wird: Ihr *Gate* ist an. `sid::end_note` schaltet das Gate aus, und die
Hüllkurve beginnt ihr *Release*: Die Note klingt aus, schnell oder langsam, wie die Release-Zahl sagt. Eine Note
kann erst wieder beginnen, nachdem ihr Gate aus war: Eine Melodie ist Start, Warten, Ende, Start …

```rust
    sid::end_note(Voice::V3, VoiceControl::SAWTOOTH);
```

## Finde den Fehler

Dieses Programm soll eine Note spielen, aber es ist nichts zu hören.

```quiz
ask = "line"
question = "Welche Zeile macht es still?"
code = """
sid::set_volume(15);
sid::set_envelope(Voice::V1, 0, 0, 0, 0);
sid::start_note(Voice::V1, 7000, VoiceControl::SAWTOOTH);
vic::wait_frames(50);
sid::end_note(Voice::V1, VoiceControl::SAWTOOTH);"""
answer = 2
why = "Decay 0 und Sustain 0: Die Note fällt 6 ms nach ihrem Beginn in die Stille. Ein Sustain über 0 oder ein langsameres Decay lässt sie klingen."
```

## Du bist dran

Die Note wird für immer gehalten. Lass sie **nach einer halben Sekunde enden**, 25 Frames, und schnell ausklingen: ein Release
von 6, etwa eine Fünftelsekunde. Danach darf das Programm für immer warten.

```exercise
hints = [
    "vic::wait_frames(25); und dann sid::end_note(Voice::V3, VoiceControl::SAWTOOTH);",
    "Das Release ist die letzte Zahl von set_envelope: sid::set_envelope(Voice::V3, 0, 9, 15, 6).",
]
```
