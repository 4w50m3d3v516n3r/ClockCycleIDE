# VSP: variable screen position

The whole screen slides to the left, smoothly and without end, and not a byte of it is copied: the VIC is told to
begin the screen further on in its memory.

![What it shows](picture.png)

## How it works

The VIC begins a row of text in a *bad line*, a line whose lowest three bits equal the vertical scrolling
(`$D011`): there it reads the row's 40 characters. `fx::vsp` makes the line just above the first row a bad line
**in its middle**, in the right one of 40 cycles. The VIC begins to read late, gets fewer than 40 characters before
the line ends, and the next row begins where it stopped: the whole screen begins 0 to 39 characters further on.
This is "DMA delay". The fine scrolling (`$D016`) moves it by single dots in between.

Every row flows into the one above: where a row ends, the beginning of the next one shows. So here all 25 rows
hold the same 40 characters and colours, and the step from 39 back to 0 looks like one more step.
[AGSP](../agsp/README.md) adds line crunch and scrolls a world of its own.

**On some C64s VSP corrupts memory**: in each page the bytes at `$xx07`, `$xx0F`, ... `$xxFF` can take bits of each
other. Here only the screen would suffer. Use it in a demo, not in a program whose data must survive.

## Timing

```text
line  40 ─── the interrupt: the routine waits for its cycle with the timer
line  50 ─── the VSP line: $D011 written in cycle 53 − chars, the line shows black
line  51 ▓▓▓ the rows, beginning chars characters further on
line 251 ─── main program: chars and the fine scrolling for the next picture
```

## The code

```rust
static LIST: Copper<1> = Copper::new([fx::vsp(0)]);

        vic::wait_line(251);
        LIST.set(0, fx::vsp(chars));
        vic::set_scroll_x(fine);
```

Copying the screen and its colours for each step would take about 20,000 cycles, more than a picture: here it is
two writes.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the write in the middle of the line | the SDK's assembly (`c64-fx`, `asm/vsp.s`) | the right one of 40 cycles |
| where the screen begins, the fine scrolling | Rust | once per picture, below the screen |

After the SDK's picture test `fx_vsp`. More in the SDK: `docs/effects/vsp.md`.

## Try this

- Rows that differ: write another text into row 5, and watch its beginning show at the end of row 4.
- Two dots a picture instead of one.
- In VICE, `-VICIIvspbug` emulates a C64 on which VSP corrupts memory.
