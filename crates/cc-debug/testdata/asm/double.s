; double(n: u8) -> u8
.section .text.double,"ax",@progbits
.globl double
double:
    asl
    nop
    rts
