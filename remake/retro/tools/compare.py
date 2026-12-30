"""C 版と Rust 版を、同じキー操作で動かして一コマずつ比べる(Windows の側で動かす。C 版は WSL の中)。
使い方: compare.py 種 記録.sav|- [長さ] [full]"""
import random, subprocess, sys, os
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'); os.chdir(R); seed = int(sys.argv[1]); sav = sys.argv[2]; n = int(sys.argv[3]) if len(sys.argv) > 3 else 6000; full = 'full' in sys.argv; T = f'build/cmp/{seed}'; os.makedirs(T, exist_ok=True)
def keys(r, n):
    o = bytearray([0] * 20)
    def tap(k, m=1):
        for _ in range(m): o.extend([k] * 2 + [0] * 2)
    while len(o) < n:
        if r.random() < 0.02: tap(32, 3); tap(2, r.randrange(6)); tap(16); tap(2, r.randrange(8)); tap(16, 3)     # 店や迷宮へ
        if r.random() < 0.01:       # しばらく迷宮で過ごす
            for _ in range(r.randrange(60)): o += bytes([r.choice([1, 2, 4, 8])] * r.choice([9, 17, 40, 60])); tap(16, r.choice([0, 1, 1, 2, 6, 12]))
        if r.random() < 0.3: o += bytes([r.choice([1, 2, 4, 8])] * r.choice([9, 17, 40, 60])); tap(16, r.randrange(4))   # 歩く
        k = r.choices([1, 2, 4, 8, 16, 32, 64, 128], [6, 6, 6, 6, 14, 2, 1, 1])[0]; h = r.choice([2, 2, 2, 20, 30, 45]) if k < 16 else 2; o += bytes([k] * h + [0] * r.choice([1, 2, 3, 12]))
    return bytes(o[:n])
def ck(p): return [l.split() for l in open(p)]
r = random.Random(seed); open(T + '/k', 'wb').write(keys(r, n)); PY = [sys.executable, 'tools/mkdisk.py']
for a in (['prog', 'build/host.hdm', 'build/z.bin', 'build/z.bin', 'build/gen/art.bin'], ['user', T + '/u.hdm'] + ([sav] if sav != '-' else []), ['scn', 'build/scn.hdm'] + sorted('../core/assets/scenarios/' + x for x in os.listdir('../core/assets/scenarios'))): subprocess.check_call(PY + a, stdout=subprocess.DEVNULL)
def c(*a): return subprocess.run(['wsl', '-e', 'build/host/slime', 'build/host.hdm', T + '/u.hdm', 'build/scn.hdm', str(seed), T + '/k'] + list(a), capture_output=True, text=True)
def rs(*a): return subprocess.run(['../target/release/devtools.exe', 'trace', str(seed), sav, T + '/k'] + list(a), capture_output=True, text=True)
ev = '1' if n <= 3000 else '3'; x = c(T + '/c', ev, *(['full'] if full else [])); y = rs(T + '/r', ev)
if x.returncode: print(seed, 'C が止まった', x.returncode, x.stderr[-600:])
if y.returncode: print(seed, 'Rust が止まった', y.stderr[-600:])
A, B = ck(T + '/c'), ck(T + '/r'); bad = next((i for i, (p, q) in enumerate(zip(A, B)) if p != q), None)
songs = len({p[3] for p in B})
if bad is None: sv = sum(1 for p, q in zip(B, B[1:]) if p[3] != q[3]); print(seed, '一致', '曲の変わり目', sv, len(A), len(B), '曲', sorted({int(p[3]) for p in B}), 'その間の乱数', len({p[2] for p in B})); sys.exit(x.returncode)
f = B[bad][0]; print(seed, '違い: コマ', f, A[bad], B[bad]); c(T + '/c2', ev, f, T + '/c.raw'); rs(T + '/r2', ev, f, T + '/r.raw'); a, b = (open(T + q, 'rb').read() for q in ('/c.raw', '/r.raw'))
def png(d, p):
    from PIL import Image
    im = Image.frombytes('P', (640, 400), d[:256000]); im.putpalette([v for i in range(16) for w in [d[256000 + i * 2] | d[256001 + i * 2] << 8] for v in ((w >> 8 & 15) * 17, (w >> 4 & 15) * 17, (w & 15) * 17)] + [0] * 720); im.convert('RGB').save(p)
D = [i for i in range(256000) if a[i] != b[i]]; print('点の違い', len(D), 'x', min((i % 640 for i in D), default=-1), max((i % 640 for i in D), default=-1), 'y', D[0] // 640 if D else -1, D[-1] // 640 if D else -1, '色', a[256000:] == b[256000:])
try: png(a, T + '/c.png'); png(b, T + '/r.png')
except ImportError: print('PIL がありません')
sys.exit(1)
