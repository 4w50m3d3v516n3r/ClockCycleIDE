# cc64-player

ClockCycleIDE's music player for the C64, in 6502 assembly. It ends up in your programs, so it is under the MIT license
or the Apache License 2.0, as you like (`LICENSE-MIT`, `LICENSE-APACHE`). The rest of the IDE is GPL.

The IDE assembles `player.s` together with the tables of a song file (`*.song.ron`) into one program for `$A000`
(`crates/cc-assets/src/song.rs`). The same bytes play in the tracker, where the IDE runs them in its 6502 emulator with
reSID, in the program that the SDK's `SidTune` plays, and in a PSID file (Music, Export as SID).

| Address | |
|---|---|
| `$A000` | init: A = tune from 0. A tune that isn't there: silence, and the player waits for notes and effects |
| `$A003` | play: once per frame |
| `$A006` | effect: A = sound effect from 1 |
| `$A009` | a sound effect from 1 that a program wants; the next play starts it |
| `$A00A` | a note from 1 to play at once, `$FF` ends it; `$A00B` its instrument, `$A00C` its voice from 0 |

`standalone.s` is the start of a C64 program that plays a song by itself (Music, Export as a `.prg`): RUN copies the player and the song
to `$A000`, switches BASIC's ROM off, shows the title, and a raster interrupt calls play each frame. Keys 1 to 9 choose the tune.

A pattern's bytes: `$00`-`$5F` a note, `$60` key off, `$61`-`$7E` a rest of 1 to 30 rows, `$7F` `+++` (the gate on again), `$80`-`$BF` an
instrument before a note, `$C0`-`$CF` a command and its value, `$FF` the end.

Zero page: `$FB` to `$FD`. Everything for the SID is written with `STA $D4xx` (also with `,Y`).

The song's formats, the pattern commands and the tables are in the manual's chapter on music (`docs/manual/`).
