#!/bin/sh
# PC の上で動く確かめ用(WSL / Linux)。元の C は UTF-8 なので、csj.py を通してからコンパイルする
set -e; cd "$(dirname "$0")"; O=build/host; mkdir -p $O build/gen
[ -n "$NOGEN" ] || python3 tools/gendata.py build/gen
cp src/*.h build/gen/data.h $O/
for f in src/*.c build/gen/data.c host/*.c; do b=$(basename $f .c); [ $O/$b.c -nt $f ] && [ -f $O/$b.c ] || python3 tools/csj.py $f $O/$b.c; done
export ASAN_OPTIONS=detect_leaks=0; gcc -DHOST ${SAN:--O1} -g -std=gnu99 -Wall -Wextra -Wformat=2 -Wno-missing-field-initializers -Wno-parentheses -Wno-misleading-indentation -Wno-overlength-strings -Wno-sign-compare $O/*.c -o $O/slime
