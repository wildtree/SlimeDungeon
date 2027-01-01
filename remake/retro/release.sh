#!/bin/sh
# PC-9801 版と X68000 版を作り、ディスクイメージを ../dist/retro に置く(WSL / Linux)
set -e; cd "$(dirname "$0")"
sh build_98.sh; NOGEN=1 sh build_x68k.sh
D=../dist/retro; mkdir -p $D; S=$(ls ../core/assets/scenarios/*.slsc)
for m in pc98 x68k; do
  if [ $m = pc98 ]; then B=build/98; X=hdm; E=; else B=build/x68k; X=xdf; E=be; fi
  python3 tools/mkdisk.py prog $D/slime-$m-program.$X $B/boot.bin $B/slime.bin build/gen/art.bin $E ../packaging/licenses/retro.txt
  # ユーザディスクには遊んだ記録が入るので、すでにあれば触らない
  U=$D/slime-$m-user.$X
  if [ -e $U ]; then echo "$U: すでにあるので、そのまま残します"; else python3 tools/mkdisk.py user $U; fi
  python3 tools/mkdisk.py scn $D/slime-$m-scenario1.$X $S
done
cp ../packaging/licenses/retro.txt $D/LICENSES.txt
ls -l $D
