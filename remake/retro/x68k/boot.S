| X68000 の起動区画。$2000 に読みこまれる。SLIME.SYS を $2400 へ読んで渡す
    .text
    .globl _start
_start: bra.w   go
    .org    0x20
tag:    .ascii  "SLJB"
s_sec:  .word   0
s_cnt:  .word   0
s_art:  .word   0
    .even
go:     lea     0xFFFF0,%sp
    moveq   #0x10,%d0               | 768x512
    moveq   #16,%d1
    trap    #15
    move.w  #0xAF,%d0               | カーソルを消す
    trap    #15
    lea     msg(%pc),%a1
    moveq   #0x21,%d0
    trap    #15
    move.w  #0x8E,%d0               | どこから起動したか
    trap    #15
    and.w   #3,%d0
    move.w  %d0,%d7
    move.w  s_sec(%pc),%d5
    move.w  s_cnt(%pc),%d6
    lea     0x2400,%a4
next:   tst.w   %d6
    beq.s   done
    move.w  %d5,%d0                 | 一度に読むのは同じシリンダの中(両面)
    and.w   #15,%d0
    moveq   #16,%d4
    sub.w   %d0,%d4
    cmp.w   %d6,%d4
    bls.s   1f
    move.w  %d6,%d4
1:  moveq   #5,%d3
again:  bsr     setup
    move.w  %d3,-(%sp)
    move.l  %d4,%d3
    and.l   #0xFFFF,%d3
    moveq   #10,%d0
    lsl.l   %d0,%d3
    move.l  %a4,%a1
    moveq   #0x46,%d0
    trap    #15
    move.w  (%sp)+,%d3
    and.l   #0xC0000000,%d0
    beq.s   ok
    subq.w  #1,%d3
    bmi.s   bad
    bra.s   again
ok: add.w   %d4,%d5
    sub.w   %d4,%d6
    moveq   #0,%d0
    move.w  %d4,%d0
    moveq   #10,%d1
    lsl.l   %d1,%d0
    add.l   %d0,%a4
    lea     dot(%pc),%a1
    moveq   #0x21,%d0
    trap    #15
    bra.s   next
done:   moveq   #0,%d0
    move.w  %d7,%d0
    moveq   #0,%d1
    move.w  s_art(%pc),%d1
    jmp     0x2400
bad:    lea     err(%pc),%a1
    moveq   #0x21,%d0
    trap    #15
9:  bra.s   9b
setup:  move.w  %d7,%d1                 | d1: 装置  d2: 位置
    add.w   #0x90,%d1
    lsl.w   #8,%d1
    or.w    #0xF0,%d1
    move.l  #0x03000000,%d2
    moveq   #0,%d0
    move.w  %d5,%d0
    lsr.w   #4,%d0
    swap    %d0
    or.l    %d0,%d2
    move.w  %d5,%d0
    and.w   #8,%d0
    lsl.w   #5,%d0
    or.w    %d0,%d2
    move.w  %d5,%d0
    and.w   #7,%d0
    addq.w  #1,%d0
    or.w    %d0,%d2
    rts
msg:    .asciz  "\r\n\r\n  SLIME DUNGEON  loading "
dot:    .asciz  "."
err:    .asciz  "\r\n  DISK ERROR"
    .org    1024
