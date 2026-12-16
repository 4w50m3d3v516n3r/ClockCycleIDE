; A song from ClockCycleIDE's tracker as a program of its own: RUN starts it. It puts the player and the song to $A000
; (under BASIC's ROM, which it switches off), shows the title, and a raster interrupt calls the player each frame. With
; multispeed the KERNAL's interrupt of CIA 1 calls it: the player's init has set its timer.
; Keys 1 to 9 choose the tune. The border shows how long the player takes.
;
; MIT or Apache-2.0, as the player. The IDE assembles it with these from outside:
;   song_len   bytes of the player with the song, which follow this program at `data`
;   songs      how many tunes
;   songspeed  calls of the player in each frame
; and puts the text to show at `text`, up to `text_end`.

chrout  = $ffd2
getin   = $ffe4
player  = $a000
from    = $fb
to      = $fd

; 10 SYS2061
        .word link, 10
        .byte $9e, "2061", 0
link:   .word 0

start:  sei
        lda #$36                ; RAM at $A000 to $BFFF, the I/O and the KERNAL stay
        sta $01
        lda #<data
        sta from
        lda #>data
        sta from+1
        lda #<player
        sta to
        lda #>player
        sta to+1
        ldy #0
        ldx #song_len >> 8      ; whole pages
        beq cp_rest
cp_page:
        lda (from),y
        sta (to),y
        iny
        bne cp_page
        inc from+1
        inc to+1
        dex
        bne cp_page
cp_rest:
        cpy #song_len & 255
        beq cp_done
        lda (from),y
        sta (to),y
        iny
        jmp cp_rest
cp_done:
        lda #0
        sta $d020
        sta $d021
        ldx #0
show:   lda text,x
        jsr chrout
        inx
        cpx #text_end - text
        bne show

        lda #0
        jsr player              ; the first tune
        lda #<irq
        sta $0314
        lda #>irq
        sta $0315
        lda #songspeed
        cmp #2
        bcs go                  ; multispeed: CIA 1's timer, as init set it
        lda #$7f                ; no interrupts of CIA 1: the raster's instead
        sta $dc0d
        lda $dc0d
        lda #$1b
        sta $d011
        lda #$30
        sta $d012
        lda #1
        sta $d01a
        sta $d019
go:     cli

keys:   jsr getin
        beq keys
        sec
        sbc #$31                ; "1"
        cmp #songs
        bcs keys
        sei
        jsr player
        cli
        jmp keys

irq:    lda #1
        sta $d019
        inc $d020
        jsr player+3
        dec $d020
        jmp $ea31               ; the KERNAL's: the clock and the keyboard
