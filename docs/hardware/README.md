# The C64's hardware

What a program for the C64 has to know about its chips: where they are, what their registers do, and how
long things take. Numbers with `$` are hexadecimal. The IDE's help, beside the manual and the SDK's
reference; the examples in the gallery show most of it at work.

## Contents

- [Time](#time)
- [Memory](#memory)
- [The processor](#the-processor)
- [The VIC: graphics](#the-vic-graphics)
- [The SID: sound](#the-sid-sound)
- [The CIAs: keyboard, joysticks, timers](#the-cias-keyboard-joysticks-timers)
- [Interrupts](#interrupts)
- [The disk drive](#the-disk-drive)

## Time

Everything on the C64 happens in the processor's clock cycles, and the VIC draws the picture line by line
in the same clock.

| | PAL (Europe) | NTSC (America) |
|---|---|---|
| Clock | 985,248 Hz | 1,022,727 Hz |
| Cycles in a line | 63 | 65 |
| Lines in a picture | 312 | 263 |
| Cycles in a picture | 19,656 | 17,095 |
| Pictures per second | 50.125 | 59.826 |

The text area has 25 rows of 8 lines: lines 51 to 250. With 24 rows (`$D011` bit 3 off) it is lines 55
to 246. Above and below is the border, and the lines the VIC doesn't show at all.

**Bad lines.** In the first line of each text row the VIC reads the row's 40 characters and colours, and
stops the processor for 40 to 43 cycles of the line's 63. Code that has to do something in every line has
only about 20 cycles there. **Sprites** cost too: about 2 cycles for each sprite in a line, and some more
around them.

## Memory

| Address | What |
|---|---|
| `$0000`–`$0001` | the processor's port: which ROMs are seen (below) |
| `$0002`–`$00FF` | the zero page: faster and shorter to reach |
| `$0100`–`$01FF` | the processor's stack |
| `$0200`–`$03FF` | BASIC's and the KERNAL's variables; the vectors `$0314` (IRQ) and `$0318` (NMI) |
| `$0400`–`$07E7` | the screen: 1000 characters, 40 × 25 |
| `$07F8`–`$07FF` | the 8 sprites' shape numbers (at the end of the screen) |
| `$0801` | where a BASIC program and the SDK's programs begin |
| `$A000`–`$BFFF` | BASIC's ROM, RAM below it |
| `$C000`–`$CFFF` | RAM |
| `$D000`–`$D3FF` | the VIC (its 47 registers repeat every 64 bytes) |
| `$D400`–`$D7FF` | the SID (its 29 registers repeat every 32 bytes) |
| `$D800`–`$DBFF` | the colour RAM: 1000 colours of 4 bits, one for each character |
| `$DC00`–`$DCFF` | CIA 1 |
| `$DD00`–`$DDFF` | CIA 2 |
| `$DE00`–`$DFFF` | for cartridges |
| `$E000`–`$FFFF` | the KERNAL's ROM, RAM below it |
| `$FFFA`, `$FFFC`, `$FFFE` | the addresses of the NMI, of the start, of the IRQ |

All 64 KB are RAM. ROMs and chips lie over parts of it, as `$01` says. Writes always go to the RAM below a
ROM; a read gets the ROM.

| `$01` | `$A000` | `$D000` | `$E000` |
|---|---|---|---|
| `$37` (at the start) | BASIC | chips | KERNAL |
| `$36` | RAM | chips | KERNAL |
| `$35` | RAM | chips | RAM |
| `$34` | RAM | RAM | RAM |
| `$33` | BASIC | character ROM | KERNAL |

## The processor

The 6510: a 6502 with the port at `$00`/`$01`. Registers A, X and Y of 8 bits, the stack pointer S, the
flags P, the program counter of 16 bits.

An instruction takes 2 to 7 cycles. Some take one more when an index crosses a page (`lda table,x` with
the address and X in different pages of 256 bytes); a branch takes one more when it jumps, and another one
when it jumps to another page. The editor shows the cycles of each line of a `.s` file in its margin (View
> Cycle Counts), and the status bar the sum of the selected lines.

| Often used | Cycles |
|---|---|
| `lda #1`, `inx`, `nop`, `clc` | 2 |
| `lda $12`, `sta $12` (zero page) | 3 |
| `lda $1234`, `sta $1234` | 4 |
| `lda $1234,x` | 4, 5 across a page |
| `sta $1234,x` | 5 |
| `lda ($12),y` | 5, 6 across a page |
| `inc $1234` | 6 |
| `jsr`, `rts` | 6 each |
| `bne` | 2, 3 when it jumps |

## The VIC: graphics

The VIC sees 16 KB at a time, one of 4 **banks**; bits 0 and 1 of `$DD00` choose it, inverted: `%11` is
`$0000`, `%10` `$4000`, `%01` `$8000`, `%00` `$C000`. In the banks at `$0000` and `$8000` it sees the
character ROM at `$1000`–`$1FFF` instead of the RAM. `$D018` says where in the bank: bits 4 to 7 the
screen (in steps of 1 KB), bits 1 to 3 the characters (in steps of 2 KB); for a bitmap bit 3, the first or
the second 8 KB.

| Register | What |
|---|---|
| `$D000`–`$D00F` | X and Y of sprites 0 to 7 |
| `$D010` | bit 8 of each sprite's X |
| `$D011` | bit 7: bit 8 of the raster line; 6: extended colours; 5: bitmap; 4: screen on; 3: 25 rows; 0–2: vertical fine scrolling |
| `$D012` | the raster line (read); the line of the raster interrupt (write) |
| `$D015` | sprites on |
| `$D016` | bit 4: multicolor; 3: 40 columns; 0–2: horizontal fine scrolling |
| `$D017`, `$D01D` | sprites twice as high, twice as wide |
| `$D018` | where screen and characters are |
| `$D019` | which interrupt came: write 1 to a bit to say it is handled |
| `$D01A` | which interrupts may come: bit 0 raster, 1 sprite–background, 2 sprite–sprite |
| `$D01B` | sprites behind the foreground |
| `$D01C` | multicolor sprites |
| `$D01E`, `$D01F` | sprites that touched another sprite, the foreground |
| `$D020` | the border's colour |
| `$D021`–`$D024` | background colours 0 to 3 |
| `$D025`, `$D026` | the sprites' two shared colours |
| `$D027`–`$D02E` | the colour of each sprite |

**Modes.**

| Mode | `$D011` bit 5 | `$D016` bit 4 | Each block of 8 × 8 dots |
|---|---|---|---|
| Text | 0 | 0 | one colour from the colour RAM and the background |
| Multicolor text | 0 | 1 | 4 × 8 wide dots: three shared colours and one of its own (colour RAM values 8 to 15) |
| Hires bitmap | 1 | 0 | two colours from the screen |
| Multicolor bitmap | 1 | 1 | 4 × 8 wide dots: two colours from the screen, one from the colour RAM, the background |

**Sprites** are 24 × 21 dots, 63 bytes. Their shape number at the end of the screen (`$07F8` for the screen
at `$0400`) times 64 is where their shape lies in the bank. A sprite's position counts from the picture's
left edge, not the text's: X 24 and Y 50 is the first dot of the text area.

**Colours.**

| | | | |
|---|---|---|---|
| 0 black | 4 purple | 8 orange | 12 grey |
| 1 white | 5 green | 9 brown | 13 light green |
| 2 red | 6 blue | 10 light red | 14 light blue |
| 3 cyan | 7 yellow | 11 dark grey | 15 light grey |

**Tricks** with the VIC (the effects in the gallery):

- **The border** begins where the VIC compares in line 251 (25 rows) or 247 (24 rows). Switch to 24 rows
  between the two, and it never begins: sprites can be seen above and below the text.
- **A new text row** begins in a line whose lowest 3 bits are those of the vertical fine scrolling.
  Change it in time, and there is no new row (FLD), or a new one in every line (FLI).
- **Raster bars**: another colour in `$D020`/`$D021` in the same cycle of each line.

## The SID: sound

Three voices, each with a waveform, a volume curve (ADSR) and a frequency; one filter. All registers but the
last four can only be written.

| Register | Voice 1 | Voice 2 | Voice 3 | What |
|---|---|---|---|---|
| frequency | `$D400`/`01` | `$D407`/`08` | `$D40E`/`0F` | low, high byte |
| pulse width | `$D402`/`03` | `$D409`/`0A` | `$D410`/`11` | 12 bits |
| control | `$D404` | `$D40B` | `$D412` | bit 0 gate, 1 sync, 2 ring, 3 test; 4 triangle, 5 sawtooth, 6 pulse, 7 noise |
| attack, decay | `$D405` | `$D40C` | `$D413` | 4 bits each |
| sustain, release | `$D406` | `$D40D` | `$D414` | 4 bits each |

| Register | What |
|---|---|
| `$D415`, `$D416` | the filter's frequency: 11 bits, the lowest 3 in `$D415` |
| `$D417` | bits 4 to 7 resonance; bits 0 to 2 which voices go through the filter |
| `$D418` | bits 0 to 3 the volume; 4 low pass, 5 band pass, 6 high pass; 7 voice 3 silent |
| `$D41B`, `$D41C` | voice 3's wave and volume, to read |

A note sounds while its gate bit is on: attack and decay first, then the sustain level until the gate goes
off, then the release. The frequency register is the note's frequency in Hz × 17.03 on a PAL C64
(16,777,216 ÷ 985,248). The two SID chips, 6581 and 8580, sound different, mostly the filter.

## The CIAs: keyboard, joysticks, timers

| | CIA 1 | CIA 2 |
|---|---|---|
| Port A | `$DC00`: keyboard columns out, joystick in port 2 | `$DD00`: VIC bank (bits 0, 1), serial bus to the drive |
| Port B | `$DC01`: keyboard rows in, joystick in port 1 | `$DD01`: user port |
| Timer A, B | `$DC04`–`$DC07` | `$DD04`–`$DD07` |
| Interrupt | `$DC0D`, to the IRQ | `$DD0D`, to the NMI |

**Joysticks:** bit 0 up, 1 down, 2 left, 3 right, 4 fire; a bit is 0 while it is pressed.

The KERNAL lets CIA 1's timer A interrupt 60 times a second to read the keyboard into its buffer at
`$0277`, with the number of keys in `$C6`.

## Interrupts

- **IRQ** from the VIC (raster line, sprites) and from CIA 1. The processor finishes its instruction, which
  takes up to 7 more cycles, and needs 7 for the interrupt itself. So an IRQ starts 0 to 7 cycles late, a
  different number each time: code that must be exact to the cycle waits that out first (a *stable
  raster*). The SDK does that in `c64-irq`.
- **NMI** from CIA 2 and the RESTORE key. `SEI` doesn't keep it away.
- `SEI` keeps IRQs away, `CLI` lets them in. A handler of the VIC writes `$D019` before it ends, or it
  comes again at once.

## The disk drive

The 1541 is a computer of its own, with a 6502 of its own, at the end of a slow serial cable: with the
KERNAL about 400 bytes a second; fast loaders reach 10 times that and more. A disk has 35 tracks with 664
free blocks of 256 bytes (254 of them data). A `.d64` file is such a disk, 174,848 bytes.
