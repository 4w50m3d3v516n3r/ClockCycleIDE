; ClockCycleIDE's music player for the C64.
;
; SPDX-License-Identifier: MIT OR Apache-2.0
; It ends up in your programs, so you may use it as you like (LICENSE-MIT, LICENSE-APACHE beside this file).
;
; The IDE assembles it together with a song's tables (labels below that this file doesn't define), for $A000.
; The SDK's SidTune plays it: init at the start, play 3 bytes later, once per frame. With multispeed (songspeed > 1)
; init sets CIA 1's timer A to a part of a frame, and the SDK (or a SID player) calls play that often.
;
;   $A000  init: A = song from 0. A song that isn't there, like $FF: silence, and the player waits for notes and effects.
;   $A003  play: once per frame.
;   $A006  effect: A = the sound effect from 1.
;   $A009  a sound effect from 1 that a program wants: the next play starts it. Programs that can't JSR write here.
;   $A00A  a note from 1 to play at once with the instrument in $A00B on the voice in $A00C; $FF ends it.
;
; Zero page: $FB to $FD, which the SDK leaves to tunes.
;
; Two constants come from outside, before the first pass: voices (3, or 6 with a second SID) and sid2, the second
; SID's address. Voices 4 to 6 are written there through ptr; their filter is the second SID's.
;
; Everything that goes to the SID is written with STA $D4xx,Y (also absolute), so the SDK's with_effects() finds it.
;
; A pattern's bytes: $00-$5F a note, $60 key off, $61-$7E a rest of 1 to 30 rows, $7F +++ (the gate on again),
; $80-$BF an instrument before a note, $C0-$CF a command and its value, $FF the end.

ptr     = $fb           ; and $fc: a pointer into orderlists, patterns and effects
tmp     = $fd

        jmp init
        jmp play
        jmp effect
req_fx: .byte 0
req_jam: .byte 0
jam_ins: .byte 0
jam_voice: .byte 0

sidoff: .byte 0, 7, 14, 0, 7, 14
vsid:   .byte 0, 0, 0, 1, 1, 1      ; the SID of each voice

; --- init ----------------------------------------------------------------------------------------------------
init:   pha
        lda #0
        ldx #state_mid-state    ; in two parts of up to 255 bytes
in_clr: sta state-1,x
        dex
        bne in_clr
        ldx #state_end-state_mid
in_clr2:
        sta state_mid-1,x
        dex
        bne in_clr2
        lda #15
        sta volume
        lda #1                  ; sound effects step in the first call of each frame
        sta fx_calls
        lda #songspeed
        cmp #2
        bcc in_once
        lda #<ciatimer          ; multispeed: CIA 1's timer A, which calls play, runs so many times as fast
        sta $dc04
        lda #>ciatimer
        sta $dc05
        lda #$11                ; load it and start it
        sta $dc0e
in_once:
        lda #9                  ; funktempo as in GoatTracker, until command E or the tune's groove says otherwise
        sta groove
        lda #6
        sta groove+1
        lda #2
        sta groove_len
        lda #$ff
        ldx #voices-1
in_gate:
        sta gatemask,x
        dex
        bpl in_gate
        pla
        cmp #songs
        bcs in_done             ; no such song: silence
        tay
        lda songtempo,y
        ldx #voices-1
in_tempo:
        sta v_tempo,x
        dex
        bpl in_tempo
        tya                     ; the tune's groove: its rows' frames in turn, if it has one
        pha
        ldx songgroove,y
        lda grooves,x           ; how many, 0 for none
        beq in_nogroove
        sta groove_len
        sta tmp
        ldy #0
in_g:   inx
        lda grooves,x
        sta groove,y
        iny
        dec tmp
        bne in_g
        lda #1
        ldx #voices-1
in_funk:
        sta v_funk,x
        dex
        bpl in_funk
in_nogroove:
        pla
        tay
        ldx #0
in_v:   lda songorder_lo,y
        sta v_olo,x
        lda songorder_hi,y
        sta v_ohi,x
        lda #0                  ; each orderlist from its beginning
        sta v_opos,x
        lda #1
        sta v_on,x
        txa
        pha
        tya
        pha
        jsr next_pattern
        pla
        clc
        adc #songs              ; the next voice's orderlist: the tables have one entry per song and voice
        tay
        pla
        tax
        inx
        cpx #voices
        bne in_v
in_done:
        rts

; --- next_pattern: X = voice. Reads the orderlist from v_opos on until a pattern. -----------------------------
next_pattern:
        lda v_olo,x
        sta ptr
        lda v_ohi,x
        sta ptr+1
        lda #64                 ; jumps without a pattern between them must end
        sta tmp
np_read:
        dec tmp
        beq np_stop
        ldy v_opos,x
        lda (ptr),y
        bmi np_special
        tay                     ; a pattern
np_pattern:
        lda patt_lo,y
        sta v_plo,x
        lda patt_hi,y
        sta v_phi,x
        inc v_opos,x
        rts
np_special:
        cmp #$c0
        bcc np_transpose
        cmp #$fe
        beq np_stop
        bcs np_jump
        sbc #$3f                ; $C0 to $FD: the patterns from 128 (the carry is clear)
        tay
        jmp np_pattern
np_transpose:
        sec                     ; $80 to $BF: transpose by A - $A0
        sbc #$a0
        sta v_trans,x
        inc v_opos,x
        jmp np_read
np_jump:
        iny                     ; $FF, place
        lda (ptr),y
        sta v_opos,x
        jmp np_read
np_stop:
        lda #0
        sta v_on,x
        lda #$fe
        sta gatemask,x
        rts

; --- play ----------------------------------------------------------------------------------------------------
play:   lda req_fx
        beq pl_jam
        ldy #0
        sty req_fx
        jsr effect
pl_jam: lda req_jam
        beq pl_tick
        jsr jam
; Each voice has its own tempo, as in GoatTracker. First the rows of all voices that have one now, then their new
; counters: a tempo that a row sets counts already for the rows of this frame.
pl_tick:
        ldx #0
pl_rows:
        lda #0
        sta v_still,x
        lda v_tick,x
        bne pl_nrow
        inc v_still,x           ; a row: slides and vibrato wait, as in GoatTracker
        lda v_on,x
        beq pl_nrow
        jsr row
pl_nrow:
        inx
        cpx #voices
        bne pl_rows
        ldx #voices-1
pl_count:
        lda v_tick,x
        bne pl_dec
        lda v_funk,x            ; a groove: the value at this place, from 1, then the next, in turn
        beq pl_tempo
        tay
        lda groove-1,y
        sta tmp
        iny
        tya
        cmp groove_len
        bcc pl_gnext
        beq pl_gnext
        lda #1
pl_gnext:
        sta v_funk,x
        lda tmp
        jmp pl_set
pl_tempo:
        lda v_tempo,x
pl_set: sta v_tick,x
pl_dec: dec v_tick,x            ; what is left after this frame
        dex
        bpl pl_count
pl_frame:
        ldx #0
pl_voice:
        lda v_on,x
        beq pl_nohr
        jsr hard_restart
pl_nohr:
        jsr voice
        inx
        cpx #voices
        bne pl_voice
        ldx #1                  ; each SID's filter; the second one's table is empty without it
pl_filter:
        jsr filter
        dex
        bpl pl_filter
        dec fx_calls            ; with multispeed, sound effects only in one call of each frame
        bne pl_write
        lda #songspeed
        sta fx_calls
        jsr effect_frame
pl_write:
        jmp write

; --- row: X = voice, its next row ----------------------------------------------------------------------------
row:    lda v_rest,x
        beq rw_read
        dec v_rest,x
        rts
rw_read:
        lda v_plo,x
        sta ptr
        lda v_phi,x
        sta ptr+1
        ldy #0
        sty rw_cmd
        sty rw_ins
rw_next:
        lda (ptr),y
        iny
        sty rw_len              ; the routines below need Y
        cmp #$60
        bcc rw_note
        beq rw_off
        cmp #$7f
        beq rw_gate
        cmp #$80
        bcc rw_rest
        cmp #$c0
        bcs rw_command
        and #$3f                ; an instrument
        sta rw_ins
        jmp rw_next
rw_command:
        and #$0f
        sta rw_cmd
        lda (ptr),y
        iny
        sta rw_par
        jmp rw_cmdnext
rw_cmdnext:
        lda rw_cmd
        ora #$80                ; there is a command, even command 0
        sta rw_cmd
        jmp rw_next
rw_rest:
        sec
        sbc #$61
        sta v_rest,x
        jsr rw_commands
        jmp rw_done
rw_off: lda #$fe
        sta gatemask,x
        jsr rw_commands
        jmp rw_done
rw_gate:
        lda #$ff                ; +++: the gate on again, the note and its tables go on
        sta gatemask,x
        jsr rw_commands
        jmp rw_done
rw_note:
        clc
        adc v_trans,x
        sta tmp
        lda rw_ins
        beq rw_same
        sta v_ins,x
rw_same:
        lda rw_cmd
        cmp #$83                ; tone portamento: no new note, the frequency glides there
        bne rw_new
        lda tmp
        sta v_note,x
        jsr target
        jsr rw_commands
        jmp rw_done
rw_new: lda tmp
        jsr start_note
        lda #0
        sta v_cmd,x
        jsr rw_commands
rw_done:
        lda rw_len              ; the pointer behind the row
        clc
        adc ptr
        sta v_plo,x
        lda ptr+1
        adc #0
        sta v_phi,x
        sta ptr+1
        lda v_plo,x
        sta ptr
        ldy #0
        lda (ptr),y
        cmp #$ff
        bne rw_end
        jsr next_pattern        ; the end of the pattern: the next one now, so that hard restart can look ahead
rw_end: rts

; The command of the row, if there is one.
rw_commands:
        lda rw_cmd
        bpl rc_none
        and #$0f
        sta tmp
        lda rw_par
        jsr command
rc_none:
        rts

; --- command: X = voice, tmp = the command, rw_par its value ----------------------------------------------------
command:
        ldy tmp
        lda cmd_lo,y
        sta cm_jump+1
        lda cmd_hi,y
        sta cm_jump+2
        lda rw_par
cm_jump:
        jmp $ffff

cmd_lo: .byte <c_none, <c_slide, <c_slide, <c_porta, <c_vibrato, <c_ad, <c_sr, <c_wave
        .byte <c_pulse, <c_cutoff, <c_resonance, <c_type, <c_volume, <c_tables, <c_funk, <c_tempo
cmd_hi: .byte >c_none, >c_slide, >c_slide, >c_porta, >c_vibrato, >c_ad, >c_sr, >c_wave
        .byte >c_pulse, >c_cutoff, >c_resonance, >c_type, >c_volume, >c_tables, >c_funk, >c_tempo

c_none: lda #0
        sta v_cmd,x
        rts
; 1 up, 2 down: A * 4 per frame
c_slide:
        jsr speed
        lda tmp
        sta v_cmd,x
        rts
c_porta:
        jsr speed
        lda #3
        sta v_cmd,x
        lda rw_par
        bne cp_glide
        lda v_tlo,x             ; 0: at once, a tied note
        sta v_flo,x
        lda v_thi,x
        sta v_fhi,x
        lda #0
        sta v_cmd,x
cp_glide:
        rts
; 4: speed in the high nibble, depth in the low one
c_vibrato:
        pha
        lsr
        lsr
        lsr
        lsr
        sta v_vspeed,x
        pla
        and #$0f
        jsr vib_step
        lda #0
        sta v_vdelay,x
        lda #4
        sta v_cmd,x
        rts
c_ad:   sta v_ad,x
        rts
c_sr:   sta v_sr,x
        rts
c_wave: sta v_wave,x
        lda #0
        sta v_wptr,x
        rts
c_pulse:
        pha
        lsr
        lsr
        lsr
        lsr
        sta v_pwhi,x
        pla
        asl
        asl
        asl
        asl
        sta v_pwlo,x
        lda #0
        sta v_pptr,x
        rts
; The filter of the voice's SID.
c_cutoff:
        ldy vsid,x
        sta f_cut,y
        lda #0
        sta f_ptr,y
        rts
c_resonance:
        ldy vsid,x
        sta f_res,y
        rts
c_type: ldy vsid,x
        and #$70
        sta f_type,y
        rts
c_volume:
        and #$0f
        sta volume
        rts
; F: tempo, frames for each row. $80 added: only for this voice. 0: funktempo again.
c_tempo:
        tay
        bmi ct_one
        ldy #voices-1
ct_all: jsr ct_set
        dey
        bpl ct_all
        rts
ct_one: txa
        tay
ct_set: lda rw_par
        and #$7f
        sta v_tempo,y
        lda #0
        sta v_funk,y
        lda v_tempo,y
        bne cs_done
        lda #1
        sta v_funk,y
cs_done:
        rts
; D: the tables of instrument XY go on from their beginning, those it has; the note stays.
c_tables:
        tay
        lda i_wave,y
        beq ct_nowave
        sta v_wptr,x
        lda i_wpage,y
        sta v_wpage,x
        lda #0
        sta v_wtime,x
ct_nowave:
        lda i_pulse,y
        beq ct_nopulse
        sta v_pptr,x
        lda #0
        sta v_ptime,x
ct_nopulse:
        lda i_filter,y
        beq ct_done
        pha                     ; the filter of the voice's SID
        lda vsid,x
        tay
        pla
        sta f_ptr,y
        lda #0
        sta f_time,y
ct_done:
        rts
; E: funktempo for all voices, rows of X frames and of Y frames in turn, from this row on. 0 for X or Y: 16;
; E00: the last ones again.
c_funk: cmp #0
        beq cf_on
        pha
        lsr
        lsr
        lsr
        lsr
        bne cf_a
        lda #16
cf_a:   sta groove
        pla
        and #$0f
        bne cf_b
        lda #16
cf_b:   sta groove+1
        lda #2
        sta groove_len
cf_on:  lda #1
        ldy #voices-1
cf_all: sta v_funk,y
        dey
        bpl cf_all
        rts

; A * 4 into v_slo, v_shi
speed:  lda rw_par
        asl
        sta v_slo,x
        lda #0
        rol
        sta v_shi,x
        asl v_slo,x
        rol v_shi,x
        rts

; The frequency of v_note into v_tlo, v_thi
target: ldy v_note,x
        cpy #96
        bcc tg_ok
        ldy #95
tg_ok:  lda freq_lo,y
        sta v_tlo,x
        lda freq_hi,y
        sta v_thi,x
        rts

; --- start_note: X = voice, A = note. The instrument v_ins begins. --------------------------------------------
start_note:
        sta v_note,x
        jsr target
        lda v_tlo,x
        sta v_flo,x
        lda v_thi,x
        sta v_fhi,x
        ldy v_ins,x
        lda i_ad,y
        sta v_ad,x
        lda i_sr,y
        sta v_sr,x
        lda i_wave,y
        sta v_wptr,x
        lda i_wpage,y
        sta v_wpage,x
        lda #0
        sta v_wtime,x
        lda i_pulse,y
        beq sn_nopulse
        sta v_pptr,x
        lda #0
        sta v_ptime,x
sn_nopulse:
        lda i_filter,y
        beq sn_nofilter
        pha                     ; the filter of the voice's SID
        lda vsid,x
        tay
        pla
        sta f_ptr,y
        lda #0
        sta f_time,y
        ldy v_ins,x
sn_nofilter:
        lda i_vdelay,y
        sta v_vdelay,x
        lda i_vspeed,y
        sta v_vspeed,x
        lda i_vdepth,y
        jsr vib_step
        lda #$ff
        sta gatemask,x
        ldy v_ins,x
        lda i_first,y           ; a first frame before the wave table: usually test bit and gate
        beq sn_done
        cmp #$ff
        bne sn_wave
        lda v_wave,x            ; $FF: the waveform stays, with the gate on
        ora #1
sn_wave:
        sta v_wave,x
        lda #1
        sta v_first,x
sn_done:
        rts

; The step of vibrato for depth A and the note's frequency: A * (high byte + 1) / 2
vib_step:
        sta tmp
        lda #0
        sta v_vlo,x
        sta v_vhi,x
        lda tmp
        beq vs_done
vs_add: lda v_thi,x
        sec                     ; + 1
        adc v_vlo,x
        sta v_vlo,x
        bcc vs_nc
        inc v_vhi,x
vs_nc:  dec tmp
        bne vs_add
        lsr v_vhi,x
        ror v_vlo,x
vs_done:
        lda v_vspeed,x
        lsr
        sec
        sbc #1
        sta v_vphase,x          ; it begins in the middle: half the frames of a way up, then down
        lda #0
        sta v_vdir,x
        rts

; --- hard_restart: X = voice. A few frames before a new note the gate goes off, and with hard restart the
; envelope's values too, so that the next note begins at once and the same each time.
hard_restart:
        ldy v_ins,x
        lda i_gate,y
        and #$0f
        beq hr_no
        sec                     ; tick is what is left after this frame
        sbc #1
        cmp v_tick,x
        bne hr_no
        lda v_rest,x
        bne hr_no
        lda v_plo,x
        sta ptr
        lda v_phi,x
        sta ptr+1
        ldy #0
hr_look:
        lda (ptr),y
        iny
        cmp #$60
        bcc hr_yes
        cmp #$80
        bcc hr_no               ; key off, rest
        cmp #$c0
        bcc hr_look             ; an instrument
        cmp #$ff
        beq hr_no
        and #$0f
        cmp #3
        beq hr_no               ; tone portamento
        iny
        jmp hr_look
hr_yes: lda #$fe
        sta gatemask,x
        ldy v_ins,x
        lda i_gate,y
        bpl hr_no
        lda #hr_ad
        sta v_ad,x
        lda #hr_sr
        sta v_sr,x
hr_no:  rts

; --- voice: X = voice, one frame of its tables and commands -------------------------------------------------
voice:  lda v_first,x
        beq vo_table
        lda #0                  ; the note's first frame: the tables wait
        sta v_first,x
        rts
vo_nowave:
        jmp vo_pulse
vo_table:
        ldy v_wptr,x
        beq vo_nowave
        lda v_wpage,x           ; the wave table has two pages; an instrument's steps are in one of them
        bne vo_page2
        lda wave_w,y
        cmp #$ff
        bne vo_got1
        lda wave_n,y            ; a jump; 0: the end
        sta v_wptr,x
        tay
        beq vo_nowave
        lda wave_w,y
vo_got1:
        sta tmp
        lda wave_n,y
        jmp vo_got
vo_page2:
        lda wave_w2,y
        cmp #$ff
        bne vo_got2
        lda wave_n2,y
        sta v_wptr,x
        tay
        beq vo_nowave
        lda wave_w2,y
vo_got2:
        sta tmp
        lda wave_n2,y
vo_got:
        sta w_n                 ; the step's pitch
        lda tmp                 ; and its waveform
vo_wave:
        cmp #$10
        bcs vo_newwave
        cmp v_wtime,x           ; 0 to 15: wait so many frames, then the pitch without a new waveform
        beq vo_waited
        inc v_wtime,x
        jmp vo_pulse
vo_waited:
        lda #0
        sta v_wtime,x
        jmp vo_keep
vo_newwave:
        cmp #$e0
        bcc vo_store
        and #$0f                ; $E0 to $EF: the waveforms 0 to F, the test bit and the gate alone
vo_store:
        sta v_wave,x
vo_keep:
        lda w_n
        cmp #$80
        beq vo_wnext            ; the frequency stays
        bcs vo_abs
        cmp #$60
        bcc vo_up
        ora #$80
vo_up:  clc
        adc v_note,x
        jmp vo_note
vo_abs: and #$7f
vo_note:
        tay
        cpy #96
        bcc vo_nok
        ldy #0                  ; below the lowest note
        cmp #$c0
        bcs vo_nok
        ldy #95
vo_nok: lda freq_lo,y
        sta v_flo,x
        lda freq_hi,y
        sta v_fhi,x
        lda #1                  ; a pitch from the wave table: no slide or vibrato in this frame
        sta v_still,x
vo_wnext:
        inc v_wptr,x
vo_pulse:
        ldy v_pptr,x
        beq vo_cmd
        lda pulse_k,y
        cmp #$ff
        bne vo_pk
        lda pulse_a,y
        sta v_pptr,x
        sta v_ptime,x           ; 0
        tay
        beq vo_cmd
        lda #0
        sta v_ptime,x
vo_pk:  lda pulse_k,y
        bpl vo_pmod
        lda pulse_a,y           ; set
        sta v_pwhi,x
        lda pulse_b,y
        sta v_pwlo,x
        inc v_pptr,x
        jmp vo_cmd
vo_pmod:
        lda v_ptime,x
        bne vo_prun
        lda pulse_k,y
        sta v_ptime,x
vo_prun:
        lda pulse_a,y
        bpl vo_pplus
        clc
        adc v_pwlo,x
        sta v_pwlo,x
        lda v_pwhi,x
        adc #$ff
        and #$0f
        sta v_pwhi,x
        jmp vo_pdone
vo_pplus:
        clc
        adc v_pwlo,x
        sta v_pwlo,x
        lda v_pwhi,x
        adc #0
        and #$0f
        sta v_pwhi,x
vo_pdone:
        dec v_ptime,x
        bne vo_cmd
        inc v_pptr,x
vo_cmd: lda v_still,x
        beq vo_go
        rts
vo_go:  lda v_cmd,x
        cmp #1
        beq vo_up1
        cmp #2
        beq vo_down
        cmp #3
        beq vo_porta
        cmp #4
        beq vo_vibj
        lda v_vdelay,x          ; the instrument's vibrato after its delay
        beq vo_vibj
        dec v_vdelay,x
        rts
vo_vibj:
        jmp vo_vib
vo_up1: lda v_flo,x
        clc
        adc v_slo,x
        sta v_flo,x
        lda v_fhi,x
        adc v_shi,x
        sta v_fhi,x
        rts
vo_down:
        lda v_flo,x
        sec
        sbc v_slo,x
        sta v_flo,x
        lda v_fhi,x
        sbc v_shi,x
        sta v_fhi,x
        rts
vo_porta:
        lda v_flo,x             ; frequency - target
        sec
        sbc v_tlo,x
        sta tmp
        lda v_fhi,x
        sbc v_thi,x
        bcs vp_down             ; above it: down
        lda v_flo,x
        clc
        adc v_slo,x
        sta v_flo,x
        lda v_fhi,x
        adc v_shi,x
        sta v_fhi,x
        cmp v_thi,x             ; past it?
        bcc vp_on
        bne vp_there
        lda v_flo,x
        cmp v_tlo,x
        bcs vp_there
vp_on:  rts
vp_down:
        lda v_flo,x
        sec
        sbc v_slo,x
        sta v_flo,x
        lda v_fhi,x
        sbc v_shi,x
        sta v_fhi,x
        bcc vp_there
        cmp v_thi,x
        bcc vp_there
        bne vp_on
        lda v_flo,x
        cmp v_tlo,x
        bcc vp_there
        rts
vp_there:
        lda v_tlo,x
        sta v_flo,x
        lda v_thi,x
        sta v_fhi,x
        lda #0
        sta v_cmd,x
        rts
vo_vib: lda v_vspeed,x
        beq vv_done
        lda v_vdir,x
        bne vv_down
        lda v_flo,x
        clc
        adc v_vlo,x
        sta v_flo,x
        lda v_fhi,x
        adc v_vhi,x
        sta v_fhi,x
        jmp vv_count
vv_down:
        lda v_flo,x
        sec
        sbc v_vlo,x
        sta v_flo,x
        lda v_fhi,x
        sbc v_vhi,x
        sta v_fhi,x
vv_count:
        dec v_vphase,x
        bpl vv_done
        lda v_vspeed,x
        sta v_vphase,x
        dec v_vphase,x
        lda v_vdir,x
        eor #1
        sta v_vdir,x
vv_done:
        rts

; --- filter: X = the SID, one frame of its filter's table ----------------------------------------------------------
filter: ldy f_ptr,x
        beq fi_done
        lda filter_k,y
        cmp #$ff
        bne fi_k
        lda filter_a,y
        sta f_ptr,x
        tay
        beq fi_done
        lda #0
        sta f_time,x
fi_k:   lda filter_k,y
        beq fi_cut
        bpl fi_mod
        and #$70                ; set: type, cutoff, resonance and voices
        sta f_type,x
        lda filter_a,y
        sta f_cut,x
        lda filter_b,y
        sta f_res,x
        inc f_ptr,x
fi_done:
        rts
fi_cut: lda filter_a,y           ; only the cutoff
        sta f_cut,x
        inc f_ptr,x
        rts
fi_mod: lda f_time,x
        bne fi_run
        lda filter_k,y
        sta f_time,x
fi_run: lda f_cut,x
        clc
        adc filter_a,y
        sta f_cut,x
        dec f_time,x
        bne fi_done
        inc f_ptr,x
        rts

; --- jam: a note from outside, to try an instrument ----------------------------------------------------------
jam:    ldx jam_voice
        cpx #voices
        bcc jm_ok
        ldx #0
jm_ok:  lda #0
        sta v_on,x              ; the song leaves this voice alone now
        sta v_cmd,x
        lda req_jam
        cmp #$ff
        bne jm_note
        lda #$fe
        sta gatemask,x
        jmp jm_done
jm_note:
        lda jam_ins
        sta v_ins,x
        lda req_jam
        sec
        sbc #1
        jsr start_note
jm_done:
        lda #0
        sta req_jam
        rts

; --- effect: A = effect from 1. It plays if none plays, or if it is as important as the one that does. -------
effect: cmp #effects+1
        bcs ef_no
        tay
        beq ef_no
        dey
        lda fx_active
        beq ef_go
        lda fx_prio,y
        cmp fx_prio_now
        bcc ef_no
ef_go:  lda fx_lo,y
        sta fx_plo
        lda fx_hi,y
        sta fx_phi
        lda fx_prio,y
        sta fx_prio_now
        lda fx_voice,y
        sta fx_v
        lda fx_ad,y
        sta fx_adv
        lda fx_sr,y
        sta fx_srv
        lda #2                  ; 2: the first frame silences the voice, 1: it plays
        sta fx_active
ef_no:  rts

effect_frame:
        lda fx_active
        cmp #1
        bne ff_out
        lda fx_plo
        sta ptr
        lda fx_phi
        sta ptr+1
        ldy #0
        lda (ptr),y
        cmp #$ff
        bne ff_step
        lda #0                  ; the end: the music gets its voice back
        sta fx_active
        rts
ff_step:
        sta fx_wave
        iny
        lda (ptr),y
        sta fx_flo
        iny
        lda (ptr),y
        sta fx_fhi
        iny
        lda (ptr),y
        beq ff_samepw
        sta fx_pwhi
ff_samepw:
        lda ptr
        clc
        adc #4
        sta fx_plo
        bcc ff_out
        inc fx_phi
ff_out: rts

; --- write: everything to the SID --------------------------------------------------------------------------------
write:  ldx #0
wr_v:   ldy sidoff,x
        lda fx_active
        beq wr_music
        cpx fx_v
        bne wr_music
        cmp #2
        beq wr_silence
        lda fx_adv
        sta $d405,y
        lda fx_srv
        sta $d406,y
        lda #0
        sta $d402,y
        lda fx_pwhi
        sta $d403,y
        lda fx_flo
        sta $d400,y
        lda fx_fhi
        sta $d401,y
        lda fx_wave
        sta $d404,y
        jmp wr_next
wr_silence:
        lda #0
        sta $d405,y
        sta $d406,y
        sta $d404,y
        lda #1
        sta fx_active
        jmp wr_next
wr_music:
        lda v_ad,x
        sta $d405,y
        lda v_sr,x
        sta $d406,y
        lda v_pwlo,x
        sta $d402,y
        lda v_pwhi,x
        sta $d403,y
        lda v_flo,x
        sta $d400,y
        lda v_fhi,x
        sta $d401,y
        lda v_wave,x            ; the waveform as the tables give it, with its gate bit
        and gatemask,x
        sta $d404,y
wr_next:
        inx
        cpx #3
        beq wr_filter
        jmp wr_v
wr_filter:
        lda #0
        sta $d415
        lda f_cut
        sta $d416
        lda f_res
        sta $d417
        lda f_type
        ora volume
        sta $d418
        lda #voices
        cmp #6
        beq wr_second
        rts
; The second SID through ptr, in the same order; sound effects only play on the first.
wr_second:
        lda #>sid2
        sta ptr+1
        ldx #3
w2_v:   lda #<sid2              ; a multiple of $20: the voice's offset fits beside it
        ora sidoff,x
        sta ptr
        ldy #5
        lda v_ad,x
        sta (ptr),y
        iny
        lda v_sr,x
        sta (ptr),y
        ldy #2
        lda v_pwlo,x
        sta (ptr),y
        iny
        lda v_pwhi,x
        sta (ptr),y
        ldy #0
        lda v_flo,x
        sta (ptr),y
        iny
        lda v_fhi,x
        sta (ptr),y
        ldy #4
        lda v_wave,x
        and gatemask,x
        sta (ptr),y
        inx
        cpx #6
        bne w2_v
        lda #<sid2
        sta ptr
        ldy #$15
        lda #0
        sta (ptr),y
        iny
        lda f_cut+1
        sta (ptr),y
        iny
        lda f_res+1
        sta (ptr),y
        iny
        lda f_type+1
        ora volume
        sta (ptr),y
        rts

; --- what the player keeps: init clears it all -----------------------------------------------------------------
w_n:    .byte 0
rw_len: .byte 0
rw_cmd: .byte 0
rw_par: .byte 0
rw_ins: .byte 0
state:
volume: .byte 0
f_ptr:  .fill 2                 ; for each SID
f_time: .fill 2
f_cut:  .fill 2
f_res:  .fill 2
f_type: .fill 2
fx_active: .byte 0
fx_calls: .byte 0
fx_plo: .byte 0
fx_phi: .byte 0
fx_prio_now: .byte 0
fx_v:   .byte 0
fx_adv: .byte 0
fx_srv: .byte 0
fx_wave: .byte 0
fx_flo: .byte 0
fx_fhi: .byte 0
fx_pwhi: .byte 0
groove: .fill 8
groove_len: .byte 0
state_mid:                      ; for each voice
gatemask: .fill voices
v_on:   .fill voices
v_olo:  .fill voices
v_ohi:  .fill voices
v_opos: .fill voices
v_plo:  .fill voices
v_phi:  .fill voices
v_trans: .fill voices
v_rest: .fill voices
v_note: .fill voices
v_ins:  .fill voices
v_flo:  .fill voices
v_fhi:  .fill voices
v_tlo:  .fill voices
v_thi:  .fill voices
v_slo:  .fill voices
v_shi:  .fill voices
v_wave: .fill voices
v_ad:   .fill voices
v_sr:   .fill voices
v_pwlo: .fill voices
v_pwhi: .fill voices
v_wptr: .fill voices
v_pptr: .fill voices
v_ptime: .fill voices
v_cmd:  .fill voices
v_vdelay: .fill voices
v_vspeed: .fill voices
v_vphase: .fill voices
v_vdir: .fill voices
v_vlo:  .fill voices
v_vhi:  .fill voices
v_first: .fill voices
v_wtime: .fill voices
v_wpage: .fill voices
v_tick: .fill voices
v_tempo: .fill voices
v_funk: .fill voices
v_still: .fill voices
state_end:
