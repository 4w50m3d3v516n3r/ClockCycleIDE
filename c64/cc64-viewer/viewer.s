; A picture from ClockCycleIDE's image editor as a program of its own: LOAD and RUN show it, a key ends it with a reset.
;
; MIT or Apache-2.0, as the player. The IDE assembles it for $0801 with these from outside:
;   mode        0 hires, 1 multicolor, 2 PETSCII, 3 FLI, 4 AFLI
;   border      the border's colour
;   background  the background's colour; FLI: line 0's
;   chars       PETSCII: $15 for capitals and graphics, $17 for small letters
;   bg197, bg198, bg199   FLI: the backgrounds of the last three lines
; and puts the FLI lines at `lines` (see below), then pads the program to $3C00 for the data:
;   $3C00  colour RAM, 1 KB (FLI, multicolor, PETSCII)
;   $4000  screen 0; FLI and AFLI: 8 screens, one for each line of a row ($4000, $4400 ... $5C00). PETSCII: the codes
;   $6000  the bitmap
;
; Bitmaps are shown from the VIC's bank 1. PETSCII is copied to the text screen at $0400.
;
; FLI and AFLI (PAL only; on NTSC the picture has the colours of screen 0 in each line): a raster interrupt at line 44 makes a second one at line 45, which comes during NOPs: then
; only one cycle is unknown, and a look at $D012 at the end of line 45 takes it away. From then on every cycle is known.
; Line 51 is the first row's bad line, as always: the VIC holds the processor from cycle 11 to 53 (cycle 0 is the first
; in which $D012 shows the line), and the first FLI line's code begins in cycle 54. From line 52 to 247 each line
; makes a bad line of its own: it selects its screen ($D018), its background ($D021), and in cycle 13 it sets YSCROLL to
; the line's lowest bits. The VIC then reads the line's 40 colours from the new screen, and holds the processor up to
; cycle 53 again: so the lines time themselves. 19 cycles from 54 to the write of $D011:
;
;       lda #background : sta $d021 : lda #screen : sta $d018 : nop : bit $ea : lda #$38|(line&7) : sta $d011
;
; The VIC reads the first 3 colours of each line before the processor lets go of the bus: they are $FF, light grey on
; the left 24 dots (the FLI bug). Lines 248 to 250 can't be bad lines: they keep the colours of line 247.

zp_a    = $fb
zp_x    = $fc
zp_y    = $fd
from    = $fb
to      = $fd

COLORS  = $3c00
SCREENS = $4000
FIRST_IRQ = 44

; 10 SYS2061
        .word link, 10
        .byte $9e, "2061", 0
link:   .word 0

start:  sei
        lda #$7f                ; no interrupts of the CIAs
        sta $dc0d
        sta $dd0d
        lda $dc0d
        lda $dd0d
        lda #0
        sta $d015               ; no sprites
        sta $d01a
        lda #border
        sta $d020
        lda #background
        sta $d021
        lda #mode
        cmp #2
        bne copy_colors
        ; PETSCII: the codes to $0400
        lda #<SCREENS
        sta from
        lda #>SCREENS
        sta from+1
        lda #$00
        sta to
        lda #$04
        sta to+1
        jsr copy_kb
copy_colors:
        lda #<COLORS
        sta from
        lda #>COLORS
        sta from+1
        lda #$00
        sta to
        lda #$d8
        sta to+1
        jsr copy_kb

        lda #mode
        cmp #2
        bne bitmap
        lda #chars
        sta $d018
        lda #$1b
        sta $d011
        lda #$c8
        sta $d016
        jmp wait

bitmap: lda $dd00               ; the VIC's bank 1: $4000 to $7FFF
        and #$fc
        ora #$02
        sta $dd00
        lda #$08                ; screen at $4000, bitmap at $6000
        sta $d018
        lda #$3b
        sta $d011
        lda #mode
        and #1                  ; multicolor and FLI
        beq hires
        lda #$d8
        sta $d016
        jmp fli_on
hires:  lda #$c8
        sta $d016
fli_on: lda #mode
        cmp #3
        bcc wait
        lda $02a6               ; the KERNAL's mark: 1 on PAL. The waits are for PAL: NTSC shows screen 0 in every line
        beq wait
        lda #$35                ; no ROMs: the interrupt's vectors are at $FFFA to $FFFF
        sta $01
        lda #<nmi
        sta $fffa
        lda #>nmi
        sta $fffb
        lda #<irq1
        sta $fffe
        lda #>irq1
        sta $ffff
        lda #FIRST_IRQ
        sta $d012
        lda #1
        sta $d01a
        sta $d019
        cli

; Until all keys are up, then until one is down; then the C64 starts anew.
wait:   lda #$ff                ; the keyboard's columns out, all at 0; its rows in
        sta $dc02
        lda #0
        sta $dc03
        sta $dc00
up:     lda $dc01
        cmp #$ff
        bne up
; 11 cycles: a frame (19,656) isn't a multiple of it, so the interrupt comes in another place of this loop in each frame.
down:   lda $dc01
        cmp #$ff
        nop
        beq down
        sei
        lda #$37
        sta $01
        lda #0
        sta $d01a
        jmp ($fffc)

; 1 KB from (from) to (to).
copy_kb:
        ldx #4
        ldy #0
copy_page:
        lda (from),y
        sta (to),y
        iny
        bne copy_page
        inc from+1
        inc to+1
        dex
        bne copy_page
        rts

; RESTORE does nothing.
nmi:    rti

; Line 247 from cycle 57 on: the backgrounds of 248 to 250, then all as for line 51 again.
lines_done:
        lda #bg197
        sta $d021               ; cycle 62, in the right border
        lda #249
wait249:
        cmp $d012
        bne wait249
        lda #bg198              ; cycle 6 to 12 of line 249: before its dots (16)
        sta $d021
        lda #250
wait250:
        cmp $d012
        bne wait250
        lda #bg199
        sta $d021
        lda #$3b
        sta $d011
        lda #$08
        sta $d018
        lda #<irq1
        sta $fffe
        lda #>irq1
        sta $ffff
        lda #FIRST_IRQ
        sta $d012
        lda #1
        sta $d019
        lda zp_a
        ldx zp_x
        ldy zp_y
        rti

; On a page of their own: a branch over the end of a page takes a cycle more.
        .align 256
; Line 44: the second interrupt comes in line 45, while NOPs run.
irq1:   sta zp_a
        stx zp_x
        sty zp_y
        lda #<irq2
        sta $fffe
        lda #>irq2
        sta $ffff
        lda #FIRST_IRQ+1
        sta $d012
        lda #1
        sta $d019
        tsx
        cli
        .fill 30, $ea           ; NOP

; Line 45, in one of two cycles: the first interrupt's NOPs are behind, its return address stays.
;
; The two waits are measured in VICE's x64sc (SYNC_* and FIRST_* come from the IDE, `cc-formats/src/viewer.rs`): the
; look at $D012 must fall on the end of line 45 in one of the two cases and not in the other, and the write of $D018
; must be the last cycle before the VIC holds the processor in line 51.
irq2:   txs
        ldx #SYNC_LOOPS
sync_wait:
        dex
        bne sync_wait
        .fill SYNC_NOPS, $ea
        .fill SYNC_BIT, $24     ; BIT $EA: 3 cycles
        .fill SYNC_BIT, $ea
        lda $d012               ; reads in cycle 62 of line 45, or in cycle 0 of line 46: then one cycle less
        cmp #FIRST_IRQ+1
        beq synced
synced: lda #background         ; line 46, the same cycle in each frame: line 51's background, unseen in the border
        sta $d021
        ldx #FIRST_LOOPS
first_wait:
        dex
        bne first_wait
        .fill FIRST_NOPS, $ea
        .fill FIRST_BIT, $24
        .fill FIRST_BIT, $ea
        lda #$08                ; screen 0 for line 51, before the VIC reads it in cycle 14
        sta $d018               ; the next read is the VIC's: the processor waits up to cycle 54

; The IDE puts a block for each line from 52 to 247 here, then `jmp lines_done`.
lines:
