#!/bin/sh
# 68000 が読めない「奇数番地の2・4バイト」が機械語に残っていないかを探す(目で見てたしかめる)
export PATH=${M68K:-$HOME/retro-tools/m68k}/usr/bin:$PATH LD_LIBRARY_PATH=${M68K:-$HOME/retro-tools/m68k}/usr/lib/x86_64-linux-gnu
for o in build/x68k/*.o; do m68k-linux-gnu-objdump -dr --no-show-raw-insn $o | grep -E "^ +[0-9a-f]+:.(move|clr|cmp|cmpi|add|addq|addi|sub|subq|tst|or|and|eor|mulu|muls)a?[wl] .*%a[0-7]@\(-?[0-9]*[13579]\)" | grep -v "fp@" | sed "s|^|$(basename $o): |"; done
