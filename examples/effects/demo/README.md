# A demo

Three parts and one tune: colour bars in the border, a scroll text on a wave, and the end. The parts change on the
music's clock, and each one fades to black before the next begins. What makes a demo feel finished is the joins.

![What it shows](picture.png)

## How it works

`c64::demo` runs a list of parts. A part has up to five steps, after the "effect linking framework" of Spindle, a
well-known framework of the demo scene:

| Step | When | What it may do |
|---|---|---|
| `prepare` | while the part before still shows | build tables, fill memory that the part on the screen doesn't use; no VIC registers |
| `start` | at the switch, with interrupts blocked | VIC registers, colours, the raster table: everything the part before may have left |
| `run` | again and again while the part shows | draw in the main program (here: the wave) |
| `fade` | after the part's end, until it returns true | darker colours, step by step (`demo::darker`) |

Each part shows `Until` something: `Until::Music(200)` is the tune's moment 200, 4 seconds in. The music keeps its
own clock (`sound::music_time`), which counts on while a part prepares or draws, so nothing comes late.

The wave's font and character set are prepared while the bars show with the screen off: when the wave starts, it
only switches the VIC over.

## Timing

```text
moment    0 ─── the tune begins; part 1: 16 bars of 12 lines in the border, the screen off
             ░░░ part 2 prepares: the font, the band, the colours
moment  200 ─── the bars fade, 4 steps of 8 pictures; part 2 starts: the wave
moment 1000 ─── the wave fades while it goes on; part 3 starts: the end, for ever
```

## The code

```rust
    demo::run(
        &mut [
            demo::Step::new(&mut Bars, Until::Music(200)),
            demo::Step::new(&mut wave, Until::Music(1000)),
            demo::Step::new(&mut End, Until::Done),
        ],
        None,
    );
```

## Memory

Memory is what a demo runs out of first. The tune lies at `$A000` to `$BFFF`; the program must end below it, so it
is built with `small = true`. The wave's screen, font and character set are in the VIC's last bank, `$C000` to
`$CFFF`, and the program's stack begins below it: `c64::main!(start, stack_top = 0xC000)`.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the order of the parts, the joins | Rust (`c64::demo`) | a few decisions a picture |
| the bars | Rust, in raster interrupts | a colour every 12 lines needs no exact cycle |
| the wave | the SDK's assembly (`fx::Dycp`, `fx::sample`) | see the example DYCP |
| the music and its clock | the player in 6502 assembly | 50 times a second, whatever the parts do |

After the SDK's example `little_demo`, without its loading from the disk. More in the SDK: `docs/effects/demo.md`.

## Try this

- `Until::Space` for the wave: it shows until somebody presses space.
- A fourth part: the plasma or the cube of the other examples, as a `Part` with `run`.
- Another tune: open `assets/music.song.ron` in the tracker, and move the moments to its beats.
