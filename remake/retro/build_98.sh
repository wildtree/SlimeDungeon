#!/bin/sh
# PC-9801 版(WSL / Linux)。Open Watcom v2 の場所は OW で教える
set -e; cd "$(dirname "$0")"; OW=${OW:-$HOME/retro-tools/ow}; export WATCOM=$OW PATH=$OW/binl64:$PATH INCLUDE=$OW/h; O=build/98; mkdir -p $O build/gen
[ -n "$NOGEN" ] || python3 tools/gendata.py build/gen
cp src/*.h snd/*.h build/gen/data.h $O/; cd $O; L=
for f in ../../src/*.c ../gen/data.c ../../snd/*.c ../../98/*.c; do b=$(basename $f .c); L="$L file $b.o"
  if [ ! -f $b.o ] || [ $f -nt $b.o ] || [ ../../98/start.asm -nt $b.o ] || [ -n "$(find . -name '*.h' -newer $b.o)" ]; then rm -f $b.o; python3 ../../tools/csj.py $f $b.c; [ -z "$PROF" ] || case $b in gfx|field|dungeon) sed -i 's/^static \(int\|void\|const\|u8\|Op\) /\1 /' $b.c;; esac; wcc -zq -ml -1 -s -zl -zld -zc -zt128 -zu -we -wcd=202 -wcd=124 -wcd=1180 -oxs -DM98 ${PROF:+-DPROF} -DFAST_UNLZ -DFAST_SPR -I. $b.c -fo=$b.o; fi; done
wasm -zq -ml ../../98/start.asm -fo=start.o; wasm -zq -ms ../../98/boot.asm -fo=boot.o
wlink op q format dos op map=slime.map op nod op dosseg name slime.exe file start.o $L lib $OW/lib286/dos/clibl.lib
wlink op q format raw bin op nod name boot.bin file boot.o || true
cd ../..; python3 tools/flat98.py $O/slime.exe $O/slime.bin
