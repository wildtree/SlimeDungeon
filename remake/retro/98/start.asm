; 本体の入口と、画面に置く手つづき(cdecl, large)
.186
extrn main98_:far
extrn _boot_drv:word, _prog_sec:word, _heap_seg:word
_TEXT segment word public 'CODE' use16
_TEXT ends
_DATA segment word public 'DATA' use16
vseg    dw 0A800h, 0B000h, 0B800h, 0E000h
gc      dw 0FFFFh                       ; いま GRCG に入れてある色。FFFF は切ってある
ptw     dw 0
ptc     dw 0
_DATA ends
STACK segment para stack 'STACK' use16
        db 8192 dup (?)
stktop  label byte
STACK ends
DGROUP group _DATA, STACK
START_TEXT segment word public 'CODE' use16
assume cs:START_TEXT, ds:DGROUP, ss:DGROUP
public begin98_
begin98_ proc far
        cli
        cld
        mov cx, DGROUP
        mov ds, cx
        mov es, cx
        mov ss, cx
        mov sp, offset DGROUP:stktop
        sti
        and ax, 3
        mov _boot_drv, ax
        mov _prog_sec, bx
        mov _heap_seg, dx
        call main98_
@h:     jmp @h
begin98_ endp

; GRCG を RMW にして色を入れる。ax: 色
setgc   proc near
        cmp ax, ss:gc
        je @r
        mov ss:gc, ax
        push ax
        mov al, 0C0h
        out 7Ch, al
        pop ax
        mov ah, al
        mov cx, 4
@l:     shr ah, 1
        sbb al, al
        out 7Eh, al
        loop @l
@r:     ret
setgc   endp
offgc   proc near
        cmp ss:gc, 0FFFFh
        je @r2
        mov ss:gc, 0FFFFh
        xor al, al
        out 7Ch, al
@r2:    ret
offgc   endp

public _gc_off
_gc_off proc far
        call offgc
        ret
_gc_off endp

; void hw_mask(int xb, int y, const u8 far *m, int n, int c)
public _hw_mask
_hw_mask proc far
        push bp
        mov bp, sp
        push si
        push di
        push ds
        push es
        mov ax, [bp+16]
        call setgc
        imul di, word ptr [bp+8], 80
        add di, [bp+6]
        mov ax, 0A800h
        mov es, ax
        mov cx, [bp+14]
        lds si, [bp+10]
        jcxz mx
ml_:    lodsb
        or al, al
        jz ms
        stosb
        loop ml_
        jmp short mx
ms:     inc di
        loop ml_
mx:     pop es
        pop ds
        pop di
        pop si
        pop bp
        ret
_hw_mask endp

; void hw_row(int xb, int y, const u8 far *m, const u8 far *p, int st, int n)
public _hw_row
_hw_row proc far
        push bp
        mov bp, sp
        sub sp, 88
        push si
        push di
        push ds
        push es
        cld
        imul di, word ptr [bp+8], 80
        add di, [bp+6]
        mov [bp-2], di
        mov ax, [bp+10]
        or ax, [bp+12]
        jz plain
        xor ax, ax                      ; 抜き型の所を 0 にして、抜き型を手もとに写す
        call setgc
        mov ax, 0A800h
        mov es, ax
        mov cx, [bp+20]
        lea bx, [bp-88]
        lds si, [bp+10]
r1:     lodsb
        mov ss:[bx], al
        inc bx
        or al, al
        jz r2
        mov es:[di], al
r2:     inc di
        loop r1
        push ss
        pop ds
        call offgc
        mov word ptr [bp-4], 0
r3:     mov bx, [bp-4]
        mov ax, ss:vseg[bx]
        mov es, ax
        mov di, [bp-2]
        lds si, [bp+14]
        mov cx, [bp+20]
        lea bx, [bp-88]
r4:     lodsb
        and al, ss:[bx]
        jz r5
        or es:[di], al
r5:     inc bx
        inc di
        loop r4
        mov ax, [bp+18]
        add [bp+14], ax
        add word ptr [bp-4], 2
        cmp word ptr [bp-4], 8
        jb r3
        jmp short rx
plain:  call offgc
        xor bx, bx
p1:     mov ax, ss:vseg[bx]
        mov es, ax
        mov di, [bp-2]
        lds si, [bp+14]
        mov cx, [bp+20]
        test di, 1                      ; 書く側を偶数にそろえる
        jz p2
        movsb
        dec cx
        jz p3
p2:     shr cx, 1
        rep movsw
        adc cx, cx
        rep movsb
p3:     mov ax, [bp+18]
        add [bp+14], ax
        add bx, 2
        cmp bx, 8
        jb p1
rx:     pop es
        pop ds
        pop di
        pop si
        mov sp, bp
        pop bp
        ret
_hw_row endp

; void hw_spr(int xb, int y, int sh, const u8 far *s, int wb, int h, int fl)
public _hw_spr
_hw_spr proc far
        push bp
        mov bp, sp
        sub sp, 8
        push si
        push di
        push ds
        push es
        cld
        imul di, word ptr [bp+8], 80
        add di, [bp+6]
        mov [bp-2], di
        mov ax, 80
        sub ax, [bp+16]
        mov [bp-6], ax                  ; 次の行まで
        mov ax, [bp+16]
        shl ax, 2
        mov [bp-8], ax                  ; 絵の次の行まで(同じ枚)
        mov ax, [bp+20]
        or ax, ax
        jns z0
        xor ax, ax
z0:     call setgc
        mov ax, 0A800h
        mov es, ax
        mov cl, [bp+10]
        lds si, [bp+12]
        mov dx, [bp+18]
z1:     mov bx, [bp+16]                 ; 抜き型
z2:     lodsb
        or al, al
        jz z3
        mov ah, al
        xor al, al
        shr ax, cl
        mov es:[di], ah
        or al, al
        jz z3
        mov es:[di+1], al
z3:     inc di
        dec bx
        jnz z2
        add di, [bp-6]
        add si, [bp-8]
        dec dx
        jnz z1
        cmp word ptr [bp+20], 0
        jge z9
        call offgc
        mov cl, [bp+10]
        mov word ptr [bp-4], 0
z4:     mov bx, [bp-4]
        mov ax, ss:vseg[bx]
        mov es, ax
        mov di, [bp-2]
        mov si, [bp+16]
        add [bp+12], si
        mov si, [bp+12]
        mov dx, [bp+18]
z5:     mov bx, [bp+16]
z6:     lodsb
        or al, al
        jz z7
        mov ah, al
        xor al, al
        shr ax, cl
        or es:[di], ah
        or al, al
        jz z7
        or es:[di+1], al
z7:     inc di
        dec bx
        jnz z6
        add di, [bp-6]
        add si, [bp-8]
        dec dx
        jnz z5
        add word ptr [bp-4], 2
        cmp word ptr [bp-4], 8
        jb z4
z9:     pop es
        pop ds
        pop di
        pop si
        mov sp, bp
        pop bp
        ret
_hw_spr endp

; void hw_cut(int xb, int y, const u8 far *s, int wb, int n, int h, int fl, int and8)
; 抜き型の所を色 0 (か fl)で塗ってから、4枚を重ねる。2バイトずつ
public _hw_cut
_hw_cut proc far
        push bp
        mov bp, sp
        sub sp, 10
        push si
        push di
        push ds
        push es
        cld
        imul di, word ptr [bp+8], 80
        add di, [bp+6]
        mov [bp-2], di
        mov ax, 80
        sub ax, [bp+16]
        mov [bp-6], ax                  ; 画面の次の行まで
        mov ax, [bp+14]
        mov bx, ax
        shl ax, 2
        add ax, bx
        sub ax, [bp+16]
        mov [bp-8], ax                  ; 絵の次の行まで(同じ枚)
        mov dl, [bp+22]
        mov dh, dl
        mov ax, [bp+20]
        or ax, ax
        jns c0
        xor ax, ax
c0:     call setgc
        mov ax, 0A800h
        mov es, ax
        lds si, [bp+10]
        mov bx, [bp+18]
c1:     mov cx, [bp+16]
        shr cx, 1
        jz c4
c2:     lodsw
        and ax, dx
        jz c3
        mov es:[di], ax
c3:     inc di
        inc di
        loop c2
c4:     test byte ptr [bp+16], 1
        jz c6
        lodsb
        and al, dl
        jz c5
        mov es:[di], al
c5:     inc di
c6:     add di, [bp-6]
        add si, [bp-8]
        dec bx
        jnz c1
        cmp word ptr [bp+20], 0
        jge cx_
        call offgc
        mov word ptr [bp-4], 0
d1:     mov bx, [bp-4]
        mov ax, ss:vseg[bx]
        mov es, ax
        mov di, [bp-2]
        mov si, [bp+14]
        add [bp+10], si
        mov si, [bp+10]
        mov bx, [bp+18]
d2:     mov cx, [bp+16]
        shr cx, 1
        jz d5
d3:     lodsw
        and ax, dx
        jz d4
        or es:[di], ax
d4:     inc di
        inc di
        loop d3
d5:     test byte ptr [bp+16], 1
        jz d7
        lodsb
        and al, dl
        jz d6
        or es:[di], al
d6:     inc di
d7:     add di, [bp-6]
        add si, [bp-8]
        dec bx
        jnz d2
        add word ptr [bp-4], 2
        cmp word ptr [bp-4], 8
        jb d1
cx_:    pop es
        pop ds
        pop di
        pop si
        mov sp, bp
        pop bp
        ret
_hw_cut endp

; void hw_blk(int xb, int y, const u8 far *p, int st, int ps, int n, int h)
public _hw_blk
_hw_blk proc far
        push bp
        mov bp, sp
        sub sp, 4
        push si
        push di
        push ds
        push es
        cld
        call offgc
        imul di, word ptr [bp+8], 80
        add di, [bp+6]
        mov [bp-2], di
        lds si, [bp+10]
        mov ax, [bp+14]
        sub ax, [bp+18]
        mov [bp+14], ax                 ; 行の終わりから次の行まで
        mov dx, 80
        sub dx, [bp+18]
        mov word ptr [bp-4], 0
b1:     mov bx, [bp-4]
        mov ax, ss:vseg[bx]
        mov es, ax
        mov di, [bp-2]
        mov si, [bp+10]
        mov bx, [bp+20]
        mov ax, [bp+14]
        cmp word ptr [bp+18], 3
        je b3
b2:     mov cx, [bp+18]
        rep movsb
        add si, ax
        add di, dx
        dec bx
        jnz b2
        jmp short b4
b3:     movsw
        movsb
        add si, ax
        add di, dx
        dec bx
        jnz b3
b4:     mov ax, [bp+16]
        add [bp+10], ax
        add word ptr [bp-4], 2
        cmp word ptr [bp-4], 8
        jb b1
        pop es
        pop ds
        pop di
        pop si
        mov sp, bp
        pop bp
        ret
_hw_blk endp

; void hw_fill(int x0, int y0, int x1, int y1, int c, int pat)
public _hw_fill
_hw_fill proc far
        push bp
        mov bp, sp
        sub sp, 10
        push si
        push di
        push es
        cld
        mov ax, [bp+14]
        call setgc
        mov ax, 0A800h
        mov es, ax
        mov cx, [bp+6]                  ; 左の端
        mov ax, cx
        and cl, 7
        mov dl, 0FFh
        shr dl, cl
        shr ax, 3
        mov si, ax
        mov cx, [bp+10]                 ; 右の端
        dec cx
        mov ax, cx
        and cl, 7
        xor cl, 7
        mov dh, 0FFh
        shl dh, cl
        shr ax, 3
        sub ax, si                      ; 間のバイト数
        jnz f1
        and dl, dh
f1:     mov [bp-2], ax
        imul di, word ptr [bp+8], 80
        add si, di
        mov bx, 0FFFFh
        cmp word ptr [bp+16], 0
        je f2
        mov bx, 0AAAAh
        test byte ptr [bp+8], 1
        jz f2
        not bx
f2:     mov ax, [bp+12]
        sub ax, [bp+8]
        mov [bp-4], ax
f3:     mov di, si
        mov al, bl
        and al, dl
        stosb
        mov cx, [bp-2]
        jcxz f6
        dec cx
        jz f5
        mov ax, bx
        test di, 1
        jz f4
        stosb
        dec cx
f4:     shr cx, 1
        rep stosw
        adc cx, cx
        rep stosb
f5:     mov al, bl
        and al, dh
        stosb
f6:     cmp word ptr [bp+16], 0
        je f7
        not bx
f7:     add si, 80
        dec word ptr [bp-4]
        jnz f3
        pop es
        pop di
        pop si
        mov sp, bp
        pop bp
        ret
_hw_fill endp

; const u8 far *unlz(const u8 far *s, u8 far *d)     塊を一つほどく
public _unlz
_unlz   proc far
        push bp
        mov bp, sp
        sub sp, 2
        push si
        push di
        push ds
        push es
        cld
        lds si, [bp+6]
        les di, [bp+10]
        lodsw
        add ax, si
        mov [bp-2], ax
u0:     cmp si, [bp-2]
        jae ux
        lodsb
        mov dl, al
        mov dh, 8
u1:     cmp si, [bp-2]
        jae ux
        shr dl, 1
        jnc u2
        movsb
        dec dh
        jnz u1
        jmp u0
u2:     lodsw                           ; k: 12ビットの戻り  l: 4ビットの長さ
        mov cx, ax
        and ch, 15
        mov bl, ch
        xor bh, bh
        mov ch, ah
        shr ch, 4
        cmp bl, 15
        jne u3
        lodsb
        xor ah, ah
        add bx, ax
u3:     add bx, 3
        mov ax, di
        sub ax, cx
        mov cx, bx
        push si
        push ds
        push es
        pop ds
        mov si, ax
        rep movsb
        pop ds
        pop si
        dec dh
        jnz u1
        jmp u0
ux:     mov ax, si
        mov dx, ds
        pop es
        pop ds
        pop di
        pop si
        mov sp, bp
        pop bp
        ret
_unlz   endp

; void unpic(const u8 far *s, u8 far *d, int wb)   2ドット1バイトの1行を、4枚のプレーンに分ける。表(4096バイト)は s と同じ区画の先頭
public _unpic
_unpic  proc far
        push bp
        mov bp, sp
        push si
        push di
        push ds
        push es
        cld
        mov ax, [bp+14]
        mov ptc, ax
        mov bx, ax
        add ax, ax
        dec ax
        mov ptw, ax                     ; 2*wb-1
        lds si, [bp+6]
        les di, [bp+10]
        mov bp, bx
q1:     lodsw
        xor bh, bh
        mov bl, al
        shl bx, 2
        mov dx, [bx]
        mov cx, [bx+2]
        xor bh, bh
        mov bl, ah
        shl bx, 2
        or dx, [bx+1024]
        or cx, [bx+1026]
        lodsw
        xor bh, bh
        mov bl, al
        shl bx, 2
        or dx, [bx+2048]
        or cx, [bx+2050]
        xor bh, bh
        mov bl, ah
        shl bx, 2
        or dx, [bx+3072]
        or cx, [bx+3074]
        mov es:[di], dl
        mov es:[bp+di], dh
        add di, bp
        add di, bp
        mov es:[di], cl
        mov es:[bp+di], ch
        sub di, ss:ptw
        dec ss:ptc
        jnz q1
        pop es
        pop ds
        pop di
        pop si
        pop bp
        ret
_unpic  endp
START_TEXT ends
end begin98_
