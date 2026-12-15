# cc64-viewer

ClockCycleIDE's program that shows a picture by itself (**Image > Export…**, "C64 program that shows the picture"). It ends up in the
files you give away, so it is under the MIT license or the Apache License 2.0, as you like (`LICENSE-MIT`, `LICENSE-APACHE`). The rest of
the IDE is GPL.

The IDE assembles `viewer.s` for `$0801` with the picture's colours as constants (`crates/cc-formats/src/viewer.rs`), adds a block of 8
instructions for each line from 52 to 247 for FLI and AFLI, and puts the picture's bytes behind it where the graphics chip reads them:

| Address | |
|---|---|
| `$0801` | `10 SYS2061`, then the program |
| `$3C00` | colour RAM, copied to `$D800` |
| `$4000` | screen 0; FLI and AFLI: 8 screens, one for each line of a row. PETSCII: the codes, copied to `$0400` |
| `$6000` | the bitmap |

Bitmaps are shown from the graphics chip's bank 1. A key starts the C64 anew.

FLI and AFLI run in a raster interrupt that is exact to the cycle (PAL; on NTSC the picture keeps the colours of screen 0). Its two waits
were measured in VICE's x64sc, not counted: `CC_VIEWER_CALIBRATE=1 cargo test -p cc-formats --test viewer -- --nocapture` tries those
around them and says which show the picture in every frame. The test without it compares every dot of each mode with the picture, in
several frames.
