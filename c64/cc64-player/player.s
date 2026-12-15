; ClockCycleIDE's music player for the C64.
;
; SPDX-License-Identifier: MIT OR Apache-2.0
; It ends up in your programs, so you may use it as you like (LICENSE-MIT, LICENSE-APACHE beside this file).
;
; The IDE assembles it together with a song's tables (labels below that this file doesn't define), for $A000.
; The SDK's SidTune plays it: init at the start, play 3 bytes later, once per frame.
;
;   $A000  init: A = song from 0. A song that isn't there, like $FF: silence, and the player waits for notes and effects.
;   $A003  play: once per frame.
;   $A006  effect: A = the sound effect from 1.
;   $A009  a sound effect from 1 that a program wants: the next play starts it. Programs that can't JSR write here.
;   $A00A  a note from 1 to play at once with the instrument in $A00B on the voice in $A00C; $FF ends it.
;
; Zero page: $FB to $FD, which the SDK leaves to tunes.
;
; Everything that goes to the SID is written with STA $D4xx,Y (also absolute), so the SDK's with_effects() finds it.

ptr     = $fb           ; and $fc: a pointer into orderlists, patterns and effects
tmp     = $fd

        jmp init
        jmp play
        jmp effect
req_fx: .byte 0
req_jam: .byte 0
jam_ins: .byte 0
jam_voice: .byte 0

sidoff: .byte 0, 7, 14

; --- init ----------------------------------------------------------------------------------------------------
init:   pha
        ldx #state_end-state-1
        lda #0
in_clr: sta state,x
        dex
        bpl in_clr
        lda #15
        sta volume
        lda #$ff
        sta gatemask
        sta gatemask+1
        sta gatemask+2
        pla
        cmp #songs
        bcs in_done             ; no such song: silence
        tay
        lda songtempo,y
        sta tempo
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
        cpx #3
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
        lda patt_lo,y
        sta v_plo,x
        lda patt_hi,y
        sta v_phi,x
        inc v_opos,x
        rts
np_special:
        cmp #$fe
        beq np_stop
        bcs np_jump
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
pl_tick:
        lda tick
        bne pl_frame
        lda tempo
        sta tick
        ldx #0
pl_rows:
        lda v_on,x
        beq pl_nrow
        jsr row
pl_nrow:
        inx
        cpx #3
        bne pl_rows
pl_frame:
        dec tick
        ldx #0
pl_voice:
        lda v_on,x
        beq pl_nohr
        jsr hard_restart
pl_nohr:
        jsr voice
        inx
        cpx #3
        bne pl_voice
        jsr filter
        jsr effect_frame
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
        .byte <c_pulse, <c_cutoff, <c_resonance, <c_type, <c_volume, <c_none, <c_none, <c_tempo
cmd_hi: .byte >c_none, >c_slide, >c_slide, >c_porta, >c_vibrato, >c_ad, >c_sr, >c_wave
        .byte >c_pulse, >c_cutoff, >c_resonance, >c_type, >c_volume, >c_none, >c_none, >c_tempo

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
c_cutoff:
        sta f_cut
        lda #0
        sta f_ptr
        rts
c_resonance:
        sta f_res
        rts
c_type: and #$70
        sta f_type
        rts
c_volume:
        and #$0f
        sta volume
        rts
c_tempo:
        cmp #1
        bcs ct_ok
        lda #1
ct_ok:  sta tempo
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
        lda i_pulse,y
        beq sn_nopulse
        sta v_pptr,x
        lda #0
        sta v_ptime,x
sn_nopulse:
        lda i_filter,y
        beq sn_nofilter
        sta f_ptr
        lda #0
        sta f_time
sn_nofilter:
        lda i_vdelay,y
        sta v_vdelay,x
        lda i_vspeed,y
        sta v_vspeed,x
        lda i_vdepth,y
        jsr vib_step
        lda #$ff
        sta gatemask,x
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
        sta v_vphase,x          ; it begins in the middle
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
        cmp tick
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
voice:  ldy v_wptr,x
        beq vo_pulse
        lda wave_w,y
        cmp #$ff
        bne vo_wave
        lda wave_n,y            ; a jump; 0: the end
        sta v_wptr,x
        tay
        beq vo_pulse
        lda wave_w,y
vo_wave:
        cmp #0
        beq vo_keep
        sta v_wave,x
vo_keep:
        lda wave_n,y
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
vo_cmd: lda v_cmd,x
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

; --- filter: one frame of the filter's table ------------------------------------------------------------------
filter: ldy f_ptr
        beq fi_done
        lda filter_k,y
        cmp #$ff
        bne fi_k
        lda filter_a,y
        sta f_ptr
        tay
        beq fi_done
        lda #0
        sta f_time
fi_k:   lda filter_k,y
        bpl fi_mod
        and #$70                ; set: type, cutoff, resonance and voices
        sta f_type
        lda filter_a,y
        sta f_cut
        lda filter_b,y
        sta f_res
        inc f_ptr
fi_done:
        rts
fi_mod: lda f_time
        bne fi_run
        lda filter_k,y
        sta f_time
fi_run: lda f_cut
        clc
        adc filter_a,y
        sta f_cut
        dec f_time
        bne fi_done
        inc f_ptr
        rts

; --- jam: a note from outside, to try an instrument ----------------------------------------------------------
jam:    ldx jam_voice
        cpx #3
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
        lda v_wave,x
        ora #1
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
        rts

; --- what the player keeps: init clears it all -----------------------------------------------------------------
rw_len: .byte 0
rw_cmd: .byte 0
rw_par: .byte 0
rw_ins: .byte 0
state:
tick:   .byte 0
tempo:  .byte 0
volume: .byte 0
f_ptr:  .byte 0
f_time: .byte 0
f_cut:  .byte 0
f_res:  .byte 0
f_type: .byte 0
fx_active: .byte 0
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
gatemask: .fill 3
v_on:   .fill 3
v_olo:  .fill 3
v_ohi:  .fill 3
v_opos: .fill 3
v_plo:  .fill 3
v_phi:  .fill 3
v_trans: .fill 3
v_rest: .fill 3
v_note: .fill 3
v_ins:  .fill 3
v_flo:  .fill 3
v_fhi:  .fill 3
v_tlo:  .fill 3
v_thi:  .fill 3
v_slo:  .fill 3
v_shi:  .fill 3
v_wave: .fill 3
v_ad:   .fill 3
v_sr:   .fill 3
v_pwlo: .fill 3
v_pwhi: .fill 3
v_wptr: .fill 3
v_pptr: .fill 3
v_ptime: .fill 3
v_cmd:  .fill 3
v_vdelay: .fill 3
v_vspeed: .fill 3
v_vphase: .fill 3
v_vdir: .fill 3
v_vlo:  .fill 3
v_vhi:  .fill 3
state_end:
