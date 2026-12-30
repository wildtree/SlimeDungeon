"""アプリの絵を作る(Pillowだけ使う)。もとの絵は android/res/drawable-nodpi/ic_slime.png。
出力: packaging/icons/ の png 各種と slimedungeon.ico"""
import pathlib
from PIL import Image, ImageDraw
R = pathlib.Path(__file__).resolve().parent.parent; O = R / "packaging/icons"; O.mkdir(parents=True, exist_ok=True)
BACK = (0x1A, 0x24, 0x50, 255)
src = Image.open(R / "android/res/drawable-nodpi/ic_slime.png").convert("RGBA"); src = src.crop(src.getbbox())
dot = src.resize((src.width // 4, src.height // 4), Image.NEAREST)   # 1画素=1ドットに戻す
def slime(w):
    """幅がおよそwのスライム。整数倍に広げてから縮めて、ドットの太さをそろえる"""
    k = -(-w // dot.width); return dot.resize((dot.width * k, dot.height * k), Image.NEAREST).resize((w, round(dot.height * w / dot.width)), Image.LANCZOS)
def icon(n, fill, r):
    im = Image.new("RGBA", (n * 4, n * 4))
    if r is not None: ImageDraw.Draw(im).rounded_rectangle((0, 0, n * 4 - 1, n * 4 - 1), round(n * 4 * r), fill=BACK)
    im = im.resize((n, n), Image.LANCZOS); s = slime(round(n * fill)); im.alpha_composite(s, ((n - s.width) // 2, (n - s.height) // 2)); return im
# 小さいものは地を付けず、スライムだけを目いっぱいに
ALL = {n: icon(n, 1.0, None) if n <= 32 else icon(n, 0.78, 0.2) for n in (16, 24, 32, 48, 64, 128, 192, 256, 512)}
for n, im in ALL.items(): im.save(O / f"slimedungeon-{n}.png", optimize=True)
icon(512, 0.6, 0).save(O / "maskable-512.png", optimize=True)        # 端末が丸などに切り抜く用
s = [ALL[n] for n in (256, 128, 64, 48, 32, 24, 16)]; s[0].save(O / "slimedungeon.ico", sizes=[i.size for i in s], append_images=s[1:])
# Android版の余白に敷く石壁。迷宮の壁を、画面と操作パッドのじゃまにならない暗い紺にしたもの
w = Image.open(R / "art/map/wall0_1.png").convert("L"); lo, hi = (0x07, 0x08, 0x0F), (0x1E, 0x24, 0x40)
Image.merge("RGB", [w.point([round(a + (b - a) * min(1, v / 150)) for v in range(256)]) for a, b in zip(lo, hi)]).save(R / "android/res/drawable-nodpi/wall.png", optimize=True)
