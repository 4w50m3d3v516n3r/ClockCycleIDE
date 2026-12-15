+++
id = "release"
title = "Notes that end"
sdk = "0.1"
requires = ["envelope"]
minutes = 15
+++

A note sounds as long as it is held: its *gate* is on. `sid::end_note` switches the gate off, and the
envelope begins its *release*: the note fades out, fast or slowly, as the release number says. A note
can only start again after its gate was off: a melody is start, wait, end, start ...

```rust
    sid::end_note(Voice::V3, VoiceControl::SAWTOOTH);
```

## Spot the bug

This program should play a note, but there is nothing to hear.

```quiz
ask = "line"
question = "Which line makes it silent?"
code = """
sid::set_volume(15);
sid::set_envelope(Voice::V1, 0, 0, 0, 0);
sid::start_note(Voice::V1, 7000, VoiceControl::SAWTOOTH);
vic::wait_frames(50);
sid::end_note(Voice::V1, VoiceControl::SAWTOOTH);"""
answer = 2
why = "Decay 0 and sustain 0: the note falls to silence 6 ms after it began. A sustain above 0, or a slower decay, makes it sound."
```

## Your turn

The note is held for ever. Make it **end after half a second**, 25 frames, and fade out quickly: a release
of 6, about a fifth of a second. After that the program may wait for ever.

```exercise
hints = [
    "vic::wait_frames(25); and then sid::end_note(Voice::V3, VoiceControl::SAWTOOTH);",
    "The release is the last number of set_envelope: sid::set_envelope(Voice::V3, 0, 9, 15, 6).",
]
```
