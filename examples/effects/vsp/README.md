# VSP: variable screen position

The whole screen slides to the left, smoothly and without end, and not a byte of it is copied: the VIC is told to
begin the screen further on in its memory.

![What it shows](picture.png)

**What you learn here:** how the VIC begins a row of text and counts its characters; how a bad line that starts in
the middle of a line moves the whole screen; how that and the fine scrolling make a scroll of single dots without
copying; and why VSP is for demos and not for a program whose data must survive.

## How it works

The VIC begins a row of text in a *bad line*, a line whose lowest three bits equal the vertical scrolling
(`$D011`): there it reads the row's 40 characters. `fx::vsp` makes the line just above the first row a bad line
**in its middle**, in the right one of 40 cycles. The VIC begins to read late, gets fewer than 40 characters before
the line ends, and the next row begins where it stopped: the whole screen begins 0 to 39 characters further on.
This is "DMA delay". The fine scrolling (`$D016`) moves it by single dots in between.

![A usual bad line and the VSP line in cycles, and the screen's 1,024 bytes with the rows that show them](pictures/delay.svg)

Every row flows into the one above: where a row ends, the beginning of the next one shows. So here all 25 rows
hold the same 40 characters and colours, and the step from 39 back to 0 looks like one more step.
[AGSP](../agsp/README.md) adds line crunch and scrolls a world of its own.

> [!WARNING]
> **On some C64s VSP corrupts memory**: in each page the bytes at `$xx07`, `$xx0F`, ... `$xxFF` can take bits of
> each other. Here only the screen would suffer. Use it in a demo, not in a program whose data must survive.

## Timing

```text
line  40 ─── the interrupt: the routine waits for its cycle with the timer
line  50 ─── the VSP line: $D011 written in cycle 53 − chars, the line shows black
line  51 ▓▓▓ the rows, beginning chars characters further on
line 251 ─── main program: chars and the fine scrolling for the next picture
```

![The frieze sliding one dot a picture, the lines of a picture, and the fragile bytes of a page](pictures/motion.svg)

From line 40 to line 50 the processor is the routine's; sprites must keep out of these lines. The rest of the
picture is the main program's, and it needs only two writes.

## The program, piece by piece

```rust
const SCREEN: u16 = 0x8400;
const CHARS: u16 = 0x9800;
```

- The screen in the VIC's bank 2. Where the VIC begins no row, it shows the bank's last byte, `$BFFF`: the program
  puts a 0 there.
- `$9800`: in banks 0 and 2 the VIC sees the character ROM at `$1000` to `$1FFF` and `$9000` to `$9FFF`; its second half,
  from `$9800`, has small letters.

```rust
const FRIEZE: [u8; 40] = screen::codes(" Not a byte moves * VSP * DMA delay *   ", 0);
```

What every row shows: 40 characters. `screen::codes` turns the text into screen codes while compiling.

```rust
for j in 0..1024u16 {
    mem::ram_write(SCREEN + j, FRIEZE[(j % 40) as usize]);
    unsafe { ((0xD800 + j) as *mut u8).write_volatile(RAINBOW[(j % 40 / 5) as usize] as u8) };
}
```

- All 1,024 bytes, not 1,000: when the screen begins 39 characters further on, the VIC reads up to byte 1,038, and
  its counter goes round at 1,024.
- The colour RAM the same way: it is read with the same counter, so the colours move with the characters.

```rust
vic::CONTROL2.modify(|c| c - vic::Control2::COLS40);
LIST.start();
```

38 columns: the border hides the columns where the fine scrolling moves characters in and out. `LIST.start()`
starts the raster table and the timer the routine waits with.

```rust
vic::wait_line(251);
LIST.set(0, fx::vsp(chars));
vic::set_scroll_x(fine);
if fine == 0 {
    fine = 7;
    chars = if chars == 39 { 0 } else { chars + 1 };
} else {
    fine -= 1;
}
```

- Below the screen: both change for the next picture together, or one picture would show them torn.
- `LIST.set(0, fx::vsp(chars))`: the table's entry 0 with the new place.
- One dot a picture to the left: the fine scrolling goes 7, 6, ... 0; then the screen begins a character further on
  and the scrolling is 7 again. After 40 characters it is 0 again: 320 pictures, 6.4 seconds.

## Rust or assembly

| Part | In | Why |
|---|---|---|
| the write in the middle of the line | the SDK's assembly (`c64-fx`, `asm/vsp.s`) | the right one of 40 cycles |
| where the screen begins, the fine scrolling | Rust | once per picture, below the screen |

After the SDK's picture test `fx_vsp`. More in the SDK: `docs/effects/vsp.md`.

## The SDK's functions in this example

| Name | What it does here |
|---|---|
| `fx::vsp(chars)` | the raster entry: the screen begins `chars` characters further on |
| `Copper::new`, `LIST.start()`, `LIST.set(index, entry)` | the raster table: checked while compiling, started, changed |
| `screen::codes(text, 0)` | a text as screen codes, while compiling |
| `mem::ram_write(address, value)` | a byte of the screen |
| `VideoLayout::text(screen, set).apply()` | the VIC's bank, the screen and the characters |
| `vic::CONTROL2`, `Control2::COLS40` | 38 columns |
| `vic::set_scroll_x(dots)` | the fine scrolling, 0 to 7 |
| `vic::wait_line(line)` | waits until the beam reaches that line |

In the editor, rest the mouse on a name to see its description, or press F12 to go to it.

## Try this

- **Rows that differ**: write another text into row 5, and watch its beginning show at the end of row 4.
- **Faster**: two dots a picture instead of one.
- **The dark side**: in VICE, `-VICIIvspbug` emulates a C64 on which VSP may corrupt memory; with `-seed 2` it did in
  the SDK's tests. Watch VICE's log.
