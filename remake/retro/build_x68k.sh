#!/bin/sh
# X68000 版(WSL / Linux)。m68k 用 gcc の場所は M68K で教える(ふつうに入れてあるなら M68K= で空に)
set -e; cd "$(dirname "$0")"; M=${M68K-$HOME/retro-tools/m68k}; [ -z "$M" ] || export PATH=$M/usr/bin:$PATH LD_LIBRARY_PATH=$M/usr/lib/x86_64-linux-gnu; C=m68k-linux-gnu; O=build/x68k; mkdir -p $O build/gen
[ -n "$NOGEN" ] || python3 tools/gendata.py build/gen
cp src/*.h snd/*.h build/gen/data.h $O/; F="-m68000 -mstrict-align -O2 -fno-store-merging -fdisable-tree-bswap -fdisable-tree-store-merging -fno-tree-vectorize -ffreestanding -fno-builtin -fno-pic -fno-pie -fno-stack-protector -fno-strict-aliasing -fomit-frame-pointer -fno-tree-loop-distribute-patterns -funsigned-char -std=gnu99 -Wall -Wno-misleading-indentation -Wno-parentheses -Wno-maybe-uninitialized --param=min-pagesize=0 -Wno-overlength-strings -DX68K -DFAST_UNLZ -DFAST_SPR -DFAST_MEM ${PROF:+-DPROF} -I$O"; L=
for f in src/*.c build/gen/data.c snd/*.c x68k/*.c; do b=$(basename $f .c); python3 tools/csj.py $f $O/$b.c; $C-gcc $F -c $O/$b.c -o $O/$b.o 2>$O/$b.log & L="$L $O/$b.o"; done; wait; cat $O/*.log | grep -v "disable pass" || true
$C-gcc -m68000 -c x68k/start.S -o $O/start.o; $C-gcc -m68000 -c x68k/boot.S -o $O/boot.o; $C-ld -T x68k/link.ld -o $O/slime.elf $O/start.o $L; $C-objcopy -O binary $O/slime.elf $O/slime.bin; $C-objcopy -O binary -j .text $O/boot.o $O/boot.bin; $C-nm -n $O/slime.elf > $O/slime.map; $C-size $O/slime.elf
