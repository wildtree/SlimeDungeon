#!/bin/sh
# このパソコンの機種(amd64 / arm64)向けの .deb を dist/ に作る。WSLでも動く。
#   sh packaging/linux/build-deb.sh [--no-build]
# 要るもの: Rust、dpkg-dev、libasound2-dev、libudev-dev、pkg-config
# DEB_MAINTAINER で Maintainer 欄を、CARGO_TARGET_DIR で作業場所を変えられる。
# 必要なglibcの版は作った場所で変わる(Ubuntu 26.04で作ると2.39以上)。もっと古いLinuxに入れたいときは、その古いLinuxの上で作る。
set -eu
umask 022
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

build=1
for a in "$@"; do
    case "$a" in
        --no-build) build=0 ;;
        *) echo "知らない指定: $a" >&2; exit 2 ;;
    esac
done

version=$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' desktop/Cargo.toml | head -n 1)
[ -n "$version" ] || { echo "desktop/Cargo.toml に version がありません" >&2; exit 1; }
command -v dpkg-shlibdeps >/dev/null || { echo "dpkg-dev が要ります: sudo apt install dpkg-dev" >&2; exit 1; }
arch=$(dpkg --print-architecture)
maintainer=${DEB_MAINTAINER:-"WildTreeJP <slimedungeon@localhost>"}

# Windows側のtarget/と混ざらないように、作業場所を分ける(WSLではLinux側に置くほうがずっと速い)
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    case "$root" in
        /mnt/*) CARGO_TARGET_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/slimedungeon/target" ;;
        *) CARGO_TARGET_DIR="$root/target" ;;
    esac
fi
export CARGO_TARGET_DIR
if [ "$build" = 1 ]; then
    for p in alsa libudev; do
        pkg-config --exists "$p" || { echo "$p の開発用ファイルがありません: sudo apt install libasound2-dev libudev-dev pkg-config" >&2; exit 1; }
    done
    cargo build --release -p slime_dungeon
fi
bin="$CARGO_TARGET_DIR/release/slime_dungeon"
[ -x "$bin" ] || { echo "$bin がありません" >&2; exit 1; }

# 組み立ては /tmp で(Windows側のフォルダだと権限を付けられないため)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
pkg="$work/pkg"
install -D -m 755 "$bin" "$pkg/usr/bin/slimedungeon"
install -D -m 644 packaging/linux/slimedungeon.desktop "$pkg/usr/share/applications/slimedungeon.desktop"
for n in 16 24 32 48 64 128 192 256 512; do
    install -D -m 644 "packaging/icons/slimedungeon-$n.png" "$pkg/usr/share/icons/hicolor/${n}x${n}/apps/slimedungeon.png"
done
mkdir -p "$pkg/usr/share/doc/slimedungeon" "$pkg/DEBIAN"
tr -d '\r' < README.md > "$pkg/usr/share/doc/slimedungeon/README.md"
tr -d '\r' < packaging/licenses/linux.txt > "$pkg/usr/share/doc/slimedungeon/copyright"

# リンクしているライブラリ(libc、libasound、libudev)と必要な版は、できた実行ファイルから調べる
mkdir -p "$work/src/debian"
printf 'Source: slimedungeon\n\nPackage: slimedungeon\nArchitecture: any\n' > "$work/src/debian/control"
depends=$(cd "$work/src" && dpkg-shlibdeps -O "$pkg/usr/bin/slimedungeon" | sed -n 's/^shlibs:Depends=//p')
[ -n "$depends" ] || { echo "依存ライブラリを調べられませんでした" >&2; exit 1; }
# 起動してから読み込むもの: 鍵盤の配列と、WaylandかX11
depends="$depends, libxkbcommon0, libwayland-client0 | libx11-6"
# xdg-utils: ゲームパッドで遊んでいる間、画面を消させないため
# ALSAだけに出す作りなので、PulseAudioやPipeWireへの橋渡しも勧める(ふつうのデスクトップには最初から入っている)
recommends="libasound2-plugins | pipewire-alsa, libwayland-client0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxkbcommon-x11-0, xdg-utils"

cat > "$pkg/DEBIAN/control" <<EOF
Package: slimedungeon
Version: $version
Architecture: $arch
Maintainer: $maintainer
Installed-Size: $(du -sk "$pkg/usr" | cut -f1)
Depends: $depends
Recommends: $recommends
Section: games
Priority: optional
Description: Slime Dungeon - a relaxed RPG where every monster is a slime
 Travel between the town and single-screen, randomly generated dungeons,
 take on guild quests and collect slimes at your own pace.
 The game is in Japanese.
EOF

mkdir -p dist
out="dist/slimedungeon_${version}_${arch}.deb"
dpkg-deb --build --root-owner-group "$pkg" "$out"
echo "入れるとき: sudo apt install ./$out"
