; PC-9801 の起動区画。1FC0:0000 に読みこまれる。自分を 9000:0000 に移してから、SLIME.SYS を 0100:0000 へ読む
.186
code segment byte public 'CODE' use16
assume cs:code
org 0
start:  jmp short go
        nop
        db 'SLIME2  '
        db 30-11 dup (0)                ; BPB(mkdisk.py が書く)
        org 20h
tag     db 'SLJB'
s_sec   dw 0                            ; SLIME.SYS の先頭の区画
s_cnt   dw 0                            ; その長さ
s_art   dw 0                            ; ART.BIN の先頭
go:     cli
        cld
        mov ax, cs
        mov ds, ax
        xor si, si
        mov ax, 9000h
        mov es, ax
        xor di, di
        mov cx, 512
        rep movsw
        db 0EAh
        dw offset hi_
        dw 9000h
hi_:   mov ax, 9000h
        mov ds, ax
        mov ss, ax
        mov sp, 0FFF0h
        sti
        xor ax, ax
        mov es, ax
        mov al, es:[584h]
        mov byte ptr drv, al
        mov ah, 0Ch                     ; 文字の画面を出す
        int 18h
        mov ah, 12h                     ; カーソルを消す
        int 18h
        mov si, offset msg
        mov di, 12*160+60
        call print
        mov word ptr lseg, 100h
next:   mov ax, word ptr s_cnt
        or ax, ax
        jz done
        mov ax, word ptr s_sec                   ; 一度に読むのは、同じシリンダの中(両面)・64KBの区切りの手前まで
        and ax, 15
        mov bx, 16
        sub bx, ax
        cmp bx, word ptr s_cnt
        jbe @1
        mov bx, word ptr s_cnt
@1:     mov ax, word ptr lseg                    ; 区切りまでの区画の数
        and ax, 0FFFh
        mov cx, 1000h
        sub cx, ax
        shr cx, 6
        cmp bx, cx
        jbe @2
        mov bx, cx
@2:     mov word ptr cnt, bx
        mov byte ptr retry, 6
again:  mov ax, word ptr s_sec
        mov dx, ax
        and dl, 7
        inc dl                          ; R
        mov dh, al
        shr dh, 3
        and dh, 1                       ; H
        shr ax, 4
        mov cl, al                      ; C
        mov ch, 3                       ; 1024バイト
        mov bx, word ptr cnt
        shl bx, 10
        mov es, word ptr lseg
        xor bp, bp
        mov al, byte ptr drv
        mov ah, 0F6h                    ; 位置を合わせて読む
        push ds
        int 1Bh
        pop ds
        jnc ok
        dec byte ptr retry
        jz bad
        mov al, byte ptr drv
        mov ah, 07h
        int 1Bh
        jmp again
ok:     mov ax, word ptr cnt
        add word ptr s_sec, ax
        sub word ptr s_cnt, ax
        shl ax, 6
        add word ptr lseg, ax
        mov ax, 0A000h                ; 進み具合
        mov es, ax
        mov di, word ptr dot
        mov word ptr es:[di], '.'
        mov byte ptr es:[di+2000h], 0C1h
        add word ptr dot, 2
        jmp next
done:   mov ah, 0Dh
        int 18h
        mov al, byte ptr drv
        mov bx, word ptr s_art
        mov dx, word ptr lseg
        db 0EAh
        dw 0, 100h
bad:    mov si, offset err
        mov di, 14*160+60
        call print
halt:   jmp halt
print:  mov ax, 0A000h
        mov es, ax
@3:     lodsb
        or al, al
        jz @4
        xor ah, ah
        mov es:[di], ax
        mov byte ptr es:[di+2000h], 0E1h
        add di, 2
        jmp @3
@4:     ret
msg     db 'SLIME DUNGEON  loading', 0
err     db 'DISK ERROR', 0
drv     db 0
retry   db 0
cnt     dw 0
lseg    dw 0
dot     dw 13*160+60
        org 1024
code ends
end start
