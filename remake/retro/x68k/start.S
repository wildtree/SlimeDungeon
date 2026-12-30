| 本体の入口。d0: 起動したドライブ  d1: ART.BIN の先頭の区画
    .section .start,"ax"
    .globl  _start
_start: move.w  #0x2700,%sr
    lea     stack_top,%sp
    lea     __bss_start,%a0
    lea     _end,%a1
1:  clr.l   (%a0)+
    cmp.l   %a1,%a0
    bcs.s   1b
    move.l  %d0,boot_drv
    move.w  %d1,prog_sec
    move.w  #0x2000,%sr
    jsr     main68
2:  bra.s   2b
    .text
| int iocs(int d0, int d1, int d2, int d3, const void *a1)
    .globl  iocs
iocs:   movem.l %d2-%d7/%a2-%a6,-(%sp)
    movem.l 48(%sp),%d0-%d3/%a1
    trap    #15
    movem.l (%sp)+,%d2-%d7/%a2-%a6
    rts
    .globl  timer_v, vdisp_v
timer_v: movem.l %d0-%d1/%a0-%a1,-(%sp)
    jsr     snd_tick
    movem.l (%sp)+,%d0-%d1/%a0-%a1
    rte
vdisp_v: movem.l %d0-%d1/%a0-%a1,-(%sp)
    jsr     vdisp
    movem.l (%sp)+,%d0-%d1/%a0-%a1
    rte
| const u8 *unlz(const u8 *s, u8 *d)
    .globl  unlz
unlz:   movem.l %d2-%d5/%a2-%a3,-(%sp)
    move.l  28(%sp),%a0
    move.l  32(%sp),%a1
    moveq   #0,%d0
    move.b  1(%a0),%d0
    lsl.w   #8,%d0
    move.b  (%a0),%d0
    addq.l  #2,%a0
    lea     (%a0,%d0.l),%a3
    moveq   #15,%d5
0:  cmp.l   %a3,%a0
    bcc.s   9f
    move.b  (%a0)+,%d1
    moveq   #7,%d2
1:  cmp.l   %a3,%a0
    bcc.s   9f
    lsr.b   #1,%d1
    bcc.s   2f
    move.b  (%a0)+,(%a1)+
    dbra    %d2,1b
    bra.s   0b
2:  moveq   #0,%d3
    move.b  1(%a0),%d3
    move.w  %d3,%d4
    and.w   %d5,%d4
    lsr.w   #4,%d3
    lsl.w   #8,%d3
    move.b  (%a0),%d3
    addq.l  #2,%a0
    move.l  %a1,%a2
    sub.l   %d3,%a2
    cmp.w   %d5,%d4
    bne.s   3f
    moveq   #0,%d0
    move.b  (%a0)+,%d0
    add.w   %d0,%d4
3:  addq.w  #2,%d4
4:  move.b  (%a2)+,(%a1)+
    dbra    %d4,4b
    dbra    %d2,1b
    bra.s   0b
9:  move.l  %a0,%d0
    movem.l (%sp)+,%d2-%d5/%a2-%a3
    rts
| void mcpy(void *d, const void *s, unsigned n)
    .globl  mcpy, memcpy, mset, memset
memcpy:
mcpy:   move.l  4(%sp),%a0
    move.l  8(%sp),%a1
    move.l  12(%sp),%d0
    move.w  %a0,%d1
    add.w   %a1,%d1
    btst    #0,%d1
    bne.s   5f
    move.w  %a0,%d1
    btst    #0,%d1
    beq.s   1f
    tst.l   %d0
    beq.s   9f
    move.b  (%a1)+,(%a0)+
    subq.l  #1,%d0
1:  move.l  %d0,%d1
    lsr.l   #2,%d1
    beq.s   4f
2:  move.l  (%a1)+,(%a0)+
    subq.l  #1,%d1
    bne.s   2b
4:  and.w   #3,%d0
5:  tst.l   %d0
    beq.s   9f
6:  move.b  (%a1)+,(%a0)+
    subq.l  #1,%d0
    bne.s   6b
9:  move.l  4(%sp),%d0
    move.l  %d0,%a0
    rts
memset:
mset:   move.l  4(%sp),%a0
    move.b  11(%sp),%d1
    move.l  12(%sp),%d0
    beq.s   9f
    move.l  %d2,-(%sp)
    move.b  %d1,%d2
    lsl.w   #8,%d2
    move.b  %d1,%d2
    move.w  %d2,%d1
    swap    %d1
    move.w  %d2,%d1
    move.w  %a0,%d2
    btst    #0,%d2
    beq.s   1f
    move.b  %d1,(%a0)+
    subq.l  #1,%d0
1:  move.l  %d0,%d2
    lsr.l   #2,%d2
    beq.s   3f
2:  move.l  %d1,(%a0)+
    subq.l  #1,%d2
    bne.s   2b
3:  and.w   #3,%d0
    beq.s   5f
4:  move.b  %d1,(%a0)+
    subq.w  #1,%d0
    bne.s   4b
5:  move.l  (%sp)+,%d2
9:  move.l  4(%sp),%d0
    move.l  %d0,%a0
    rts
| 32ビットのかけ算とわり算(68000 にはない)
    .globl  __mulsi3, __udivsi3, __umodsi3, __divsi3, __modsi3
__mulsi3: move.w 4(%sp),%d0
    mulu.w  10(%sp),%d0
    move.w  6(%sp),%d1
    mulu.w  8(%sp),%d1
    add.w   %d1,%d0
    swap    %d0
    clr.w   %d0
    move.w  6(%sp),%d1
    mulu.w  10(%sp),%d1
    add.l   %d1,%d0
    rts
| d0 / d1 -> 商 d0、余り d1
udm:    cmp.l   #0x10000,%d1
    bcc.s   2f
    move.l  %d2,-(%sp)
    move.w  %d1,%d2
    move.w  %d0,%a0
    clr.w   %d0
    swap    %d0
    divu.w  %d2,%d0
    move.l  %d0,%d1
    swap    %d0
    clr.w   %d0
    move.w  %a0,%d1
    divu.w  %d2,%d1
    move.w  %d1,%d0
    clr.w   %d1
    swap    %d1
    move.l  (%sp)+,%d2
    rts
2:  movem.l %d2-%d4,-(%sp)
    move.l  %d1,%d2
    moveq   #0,%d1
    moveq   #31,%d3
3:  add.l   %d0,%d0
    addx.l  %d1,%d1
    cmp.l   %d2,%d1
    bcs.s   4f
    sub.l   %d2,%d1
    addq.b  #1,%d0
4:  dbra    %d3,3b
    movem.l (%sp)+,%d2-%d4
    rts
__udivsi3: move.l 4(%sp),%d0
    move.l  8(%sp),%d1
    bra     udm
__umodsi3: move.l 4(%sp),%d0
    move.l  8(%sp),%d1
    bsr     udm
    move.l  %d1,%d0
    rts
__divsi3: move.l 4(%sp),%d0
    move.l  8(%sp),%d1
    bpl.s   1f
    neg.l   %d1
1:  tst.l   %d0
    bpl.s   2f
    neg.l   %d0
2:  bsr     udm
    move.b  4(%sp),%d1
    eor.b   %d1,8(%sp)
    bpl.s   3f
    neg.l   %d0
3:  rts
__modsi3: move.l 4(%sp),%d0
    move.l  8(%sp),%d1
    bpl.s   1f
    neg.l   %d1
1:  tst.l   %d0
    bpl.s   2f
    neg.l   %d0
2:  bsr     udm
    move.l  %d1,%d0
    tst.b   4(%sp)
    bpl.s   3f
    neg.l   %d0
3:  rts
    .bss
    .even
    .space  8192
stack_top:
