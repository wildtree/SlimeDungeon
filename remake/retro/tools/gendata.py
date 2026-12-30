"""core/src/data.rs と sound.rs と asset から、C の表と素材を作る。元はいつも Rust 版の側。
使い方: gendata.py 出力先"""
import re, struct, sys, subprocess, os
HERE = os.path.dirname(os.path.abspath(__file__)); CORE = os.path.join(HERE, '../../core'); OUT = sys.argv[1]
def rd(p, m='r'): return open(os.path.join(CORE, p), m, **({} if 'b' in m else {'encoding': 'utf-8'})).read()

# ---------------------------------------------------------------- 表
T = re.sub(r'(?m)^\s*//.*$|\s//(?=\s).*$', '', rd('src/data.rs'))
def strip_attr(s): return re.sub(r'#\[[^\]]*\]', '', s)
def split(s):   # いちばん外側のカンマで分ける
    o, d, q, c = [], 0, False, ''
    for i, ch in enumerate(s):
        if ch == '"': q = not q
        if not q:
            if ch in '([{': d += 1
            if ch in ')]}': d -= 1
            if ch == ',' and d == 0: o.append(c.strip()); c = ''; continue
        c += ch
    if c.strip(): o.append(c.strip())
    return o
def stmts(s):
    o, d, q, c = [], 0, False, ''
    for ch in s:
        if ch == '"': q = not q
        if not q:
            if ch in '([{': d += 1
            if ch in ')]}': d -= 1
            if ch == ';' and d == 0: o.append(c.strip()); c = ''; continue
            if ch == '}' and d == 0: c = ''; continue      # 構造体と関数はとばす
        c += ch
    return o
def conv(v):    # 値を C の初期化子に
    v = v.strip()
    if v.startswith('"'): return v
    if v.startswith('&'): return conv(v[1:])
    m = re.match(r'(\w+)?\s*[\[({]', v)
    if m and v[-1] in '])}':
        return '{' + ', '.join(conv(re.sub(r'^[a-z_]+:\s*', '', x)) for x in split(v[m.end():-1])) + '}'
    return {'true': '1', 'false': '0'}.get(v, v)
STRUCT = {'[Species; N_SPECIES]': 'Species', '[Spell; N_CORES]': 'Spell', '[[Tech; 3]; 5]': 'Tech', '[Item; N_ITEMS]': 'Item'}
h, c = [], []
h.append('''/* gendata.py が作る。手で直さない */
typedef struct { const char *name; N hp, atk, def, spd, mag; u8 elem, weak, resist; N phys[4]; N exp, gold; const char *desc, *tip; } Species;
typedef struct { const char *name; N mp; u8 elem; N pow; u8 all, field; const char *desc; } Spell;
typedef struct { const char *name; N mp; u8 all; int hits; N pow; u8 pierce; N stun, poison; const char *desc; } Tech;
typedef struct { const char *name; N price; u8 shop_lv, field, battle; const char *desc; } Item;
typedef struct { int sp; N w; } Mix;
typedef struct { const char *name; N floors, lv; int rank, style; u16 env[3]; u8 hazard; const Mix *table; int nt; const char *desc; } Dungeon;
typedef struct { const char *a, *b; } S2; typedef struct { const char *a, *b, *c; } S3;
typedef struct { const char *a; N b, c, d, e, f, g; } Var;
typedef struct { const char *a; N b; const char *c; } Meal;
typedef struct { int out; N h0, h1, h2, goo; u8 lv; } Recipe;''')
SKIP = {'MASTER_PAL', 'ENV_IDX'}
for s in stmts(strip_attr(T)):
    m = re.match(r'pub (?:const|static) (\w+): (.*?) = (.*)$', s, re.S)
    if not m or m[1] in SKIP: continue
    n, t, v = m[1], m[2], m[3]
    if t in ('u8', 'usize', 'i32'): h.append(f'#define {n} {v}'); continue
    if t.startswith('[Dungeon'):
        rows = []
        for i, r in enumerate(split(v.strip()[1:-1])):
            f = [re.sub(r'^\s*[a-z_]+:\s*', '', x) for x in split(r[r.index('{') + 1:-1])]
            tb = split(f[7].lstrip('&')[1:-1]); c.append(f'static const Mix mix{i}[] = {conv(f[7])};'); f[7] = f'mix{i}, {len(tb)}'
            rows.append('{' + ', '.join(x if k == 7 else conv(x) for k, x in enumerate(f)) + '}')
        h.append(f'extern const Dungeon {n}[];'); c.append(f'const Dungeon {n}[] = {{\n' + ',\n'.join(rows) + '};'); continue
    m2 = re.match(r'\[(.*); (\w+)\]$', t); dim = m2[2]; el = m2[1]
    ty = {'&str': 'const char *const', 'i32': 'const N', 'usize': 'const int', '(&str, &str)': 'const S2', '(&str, &str, &str)': 'const S3', '(&str, i32, i32, i32, i32, i32, i32)': 'const Var', '(&str, i32, &str)': 'const Meal', '(usize, i32, i32, i32, i32, u8)': 'const Recipe'}.get(el) or 'const ' + STRUCT[t]
    d2 = '[3]' if n == 'TECH' else ''
    if n == 'SPECIES':      # はじめの二つの配列は、構造体では平らに並ぶ
        rows = []
        for r in split(v.strip()[1:-1]):
            f = split(r[r.index('(') + 1:-1]); fl = lambda x: x.strip()[1:-1]; rows.append('{' + ', '.join([f[0], fl(f[1]), fl(f[2]), '{' + fl(f[3]) + '}'] + f[4:]) + '}')
        h.append(f'extern {ty} {n}[];'); c.append(f'{ty} {n}[] = {{' + ',\n'.join(rows) + '};'); continue
    if n in ('RECIPE', 'MEAL'): h.append(f'#define N_{n} {len(split(v.strip()[1:-1]))}')
    h.append(f'extern {ty} {n}[]{d2};'); c.append(f'{ty} {n}[]{d2} = {conv(v)};')
os.makedirs(OUT, exist_ok=True)
def w(p, s, m='w'):
    p = os.path.join(OUT, p); b = s if 'b' in m else s.encode('utf-8')
    if not os.path.exists(p) or open(p, 'rb').read() != b: open(p, 'wb').write(b)

# ---------------------------------------------------------------- 絵
d = rd('assets/gfx.bin', 'rb'); n = struct.unpack('<H', d[:2])[0]; base = 2 + n * 21; ent = []
for i in range(n):
    e = d[2 + i * 21:23 + i * 21]; w_, h_ = struct.unpack('<HH', e[12:16]); ent.append((e[:12].rstrip(b'\0').decode(), w_, h_, e[16], base + struct.unpack('<I', e[17:21])[0]))
def find(nm):   # Rust 版と同じ二分探索(同じ名前が二つあるとき、同じ方が当たるように)
    lo, hi = 0, n
    while lo < hi:
        m = (lo + hi) // 2
        if ent[m][0] == nm: return m
        if ent[m][0] < nm: lo = m + 1
        else: hi = m
lz = os.path.join(OUT, 'lz'); subprocess.check_call(['gcc', '-O2', '-o', lz, os.path.join(HERE, 'lz.c')])
def pack(b, bs=16000): return subprocess.run([lz, str(bs)], input=bytes(b), stdout=subprocess.PIPE, check=True).stdout
def planar(px, w_, h_):     # 一行ごとに 抜き型・4枚のプレーン。各 (w+7)/8 バイト
    o = bytearray(); wb = (w_ + 7) // 8
    for y in range(h_):
        r = [bytearray(wb) for _ in range(5)]
        for x in range(w_):
            p = px[y * w_ + x]
            if p < 16:
                r[0][x >> 3] |= 128 >> (x & 7)
                for k in range(4):
                    if p >> k & 1: r[k + 1][x >> 3] |= 128 >> (x & 7)
        for z in r: o += z
    return bytes(o)
names = sorted({e[0] for e in ent}); spr = [x for x in names if not ent[find(x)][3]]; pics = [x for x in names if ent[find(x)][3]]
small = [x for x in spr if ent[find(x)][1] <= 24]; big = [x for x in spr if ent[find(x)][1] > 24]
def px(x): e = ent[find(x)]; return d[e[4]:e[4] + e[1] * e[2]]
sm, tab = b'', []
for x in small: e = ent[find(x)]; tab.append((e[1], e[2], len(sm))); sm += planar(px(x), e[1], e[2])
blob, bt, pt, pal = bytearray(), [], [], []
smz = pack(sm); blob += smz
def add(z):
    while len(blob) % 16: blob.append(0)
    o = len(blob); blob.extend(z); return o, len(z)
for x in big: e = ent[find(x)]; bt.append((e[1], e[2]) + add(pack(planar(px(x), e[1], e[2]))))
for x in pics: e = ent[find(x)]; q = d[e[4]:e[4] + 48 + e[1] * e[2] // 2]; pt.append((e[1], e[2]) + add(pack(q[48:], e[1] // 2 * 80))); pal.append([q[i * 3] << 8 | q[i * 3 + 1] << 4 | q[i * 3 + 2] for i in range(16)])
w('art.bin', bytes(blob), 'b')
h.append('enum { ' + ', '.join(f'S_{x}' for x in small + big) + ', N_SPR };'); h.append(f'#define N_SMALL {len(small)}\n#define N_BIG {len(big)}\n#define SMALL_LEN {len(sm)}L\n#define SMALL_Z {len(smz)}L')
h.append('enum { ' + ', '.join(f'P_{x}' for x in pics) + ', N_PIC };')
h.append('typedef struct { u8 w, h; u16 off; } SmallT; typedef struct { u16 w, h; u32 off; u16 len; } BigT; typedef struct { u16 w, h; u32 off, len; u16 pal[16]; } PicT;\nextern const SmallT SMALL[]; extern const BigT BIG[]; extern const PicT PICT[]; extern const char *const SPR_NAME[]; extern const u16 MASTER[16];')
c.append('const SmallT SMALL[] = {' + ', '.join('{%d,%d,%d}' % t for t in tab) + '};'); c.append('const BigT BIG[] = {' + ', '.join('{%d,%d,%dL,%d}' % t for t in bt) + '};')
c.append('const PicT PICT[] = {' + ',\n'.join('{%d,%d,%dL,%dL,{%s}}' % (t + (','.join(map(hex, p)),)) for t, p in zip(pt, pal)) + '};')
c.append('const char *const SPR_NAME[] = {' + ', '.join(f'"{x}"' for x in small + big) + '};')
mp = rd('assets/master.pal', 'rb'); c.append('const u16 MASTER[16] = {' + ', '.join(hex(mp[i * 3] << 8 | mp[i * 3 + 1] << 4 | mp[i * 3 + 2]) for i in range(16)) + '};')

# ---------------------------------------------------------------- 勲章の形。48x48 の一点ごとの段(0:外 1:ふち 2:金属 3:金属の内 4:みぞ 5:中)
S5 = [(0, -100), (95, -31), (59, 81), (-59, 81), (-95, -31)]; E8 = [(100, 0), (71, 71), (0, 100), (-71, 71), (-100, 0), (-71, -71), (0, -100), (71, -71)]
def dv(a, b): return int(a / b) if a * b < 0 else a // b      # 0 に向かって切り捨て
def inside(s, u, v, r):
    q = u * u + v * v
    if s == 1: ww = r * 86 // 100; return abs(u) <= ww and (v >= dv(-r * 88, 100) if v <= 0 else v < r and u * u * r <= ww * ww * (r - v) * (r + v) // r)
    if s == 2: return q <= r * r and sum(-(u * a + v * b) <= r * 52 for a, b in S5) >= 4
    if s == 3:
        def f(a, b): x, y = u - dv(a * r * 66, 10000), v - dv(b * r * 66, 10000); return (x * x + y * y) * 100 <= r * r * 11
        return q * 10 <= r * r * 5 or any(f(a, b) for a, b in E8)
    if s == 4: return abs(v) * 100 <= r * 88 and abs(v) * 50 + abs(u) * 87 <= r * 88
    if s == 5: return abs(u) + abs(v) <= r * 118 // 100 and abs(u) <= r and abs(v) <= r
    if s == 6: return q * 100 <= r * r * 68 or q <= r * r and any(u * a + v * b > 0 and abs(u * b - v * a) <= r * 17 for a, b in E8)
    if s == 7: cc, ww = r * 26 // 100, r * 73 // 100; return u * u + (v - cc) ** 2 <= ww * ww or -r <= v < 0 and abs(u) * r * 100 <= ww * 88 * (v + r)
    return q <= r * r
sh = bytearray()
for s in range(8):
    for j in range(48):
        for i in range(0, 48, 2):
            b = 0
            for k in (0, 1):
                u, v = (i + k) * 2 - 47, j * 2 - 47; z = 0
                for r in (47, 43, 38, 34, 31):
                    if not inside(s, u, v, r): break
                    z += 1
                b |= z << (4 - 4 * k)
            sh.append(b)
so = add(pack(sh)); w('art.bin', bytes(blob), 'b'); h.append(f'#define SHAPE_OFF {so[0]}L\n#define SHAPE_Z {so[1]}\n#define SHAPE_LEN {len(sh)}')

# ---------------------------------------------------------------- 12ドットの文字。どこかの文に出てくる字だけ。ほかの字は、16ドットの字を縮めて出す
sys.path.insert(0, HERE); import sj
f12 = rd('assets/font12.bin', 'rb'); used = set()
for root in ('src', 'src/ui'):
    for f in os.listdir(os.path.join(CORE, root)):
        if f.endswith('.rs'): used |= {ch for ch in rd(f'{root}/{f}') if ord(ch) > 127}
for f in os.listdir(os.path.join(HERE, '../src')):
    if f.endswith('.c'): used |= {ch for ch in open(os.path.join(HERE, '../src', f), encoding='utf-8').read() if ord(ch) > 127}
for f in os.listdir(os.path.join(HERE, '../../scenarios')):
    if f.endswith('.txt'): used |= {ch for ch in open(os.path.join(HERE, '../../scenarios', f), encoding='utf-8').read() if ord(ch) > 127}
g12 = sorted((sj.enc(ch), ch) for ch in used if sj.ok(ch) and sj.glyph12(f12, ch))
fb = bytearray(f12[4:4 + 95 * 12])
for k, _ in g12: fb += struct.pack('<H', k)
for _, ch in g12: fb += sj.glyph12(f12, ch)
fo = add(pack(fb)); w('art.bin', bytes(blob), 'b'); h.append(f'#define F12_OFF {fo[0]}L\n#define F12_Z {fo[1]}\n#define F12_LEN {len(fb)}\n#define F12_N {len(g12)}')

# PC の上で確かめるための16ドットの文字(実機では、本体の漢字ROMを使う)
f16 = rd('assets/font16.bin', 'rb'); m = struct.unpack('<H', f16[:2])[0]; tb = 4 + 95 * 16; hb = {}
for i in range(m):
    ch = chr(struct.unpack('<H', f16[tb + i * 2:tb + i * 2 + 2])[0])
    if sj.ok(ch): hb[sj.enc(ch)] = f16[tb + m * 2 + i * 32:tb + m * 2 + i * 32 + 32]
w('font16.host', f16[4:tb] + struct.pack('<H', len(hb)) + b''.join(struct.pack('<H', k) for k in sorted(hb)) + b''.join(hb[k] for k in sorted(hb)), 'b')

# ---------------------------------------------------------------- 曲と効果音
import mml
songs = re.findall(r'\("(\w+)", &\[((?:"[^"]*"(?:, )?)+)\]\)', rd('src/sound.rs')); ses = re.findall(r'\("(\w+)", &\[((?:\([^()]*\)(?:, )?)+)\]\)', rd('src/sound.rs'))
h.append('enum { ' + ', '.join('M_' + s for s, _ in songs) + ', N_SONG };'); h.append('enum { ' + ', '.join('E_' + s for s, _ in ses) + ', N_SE };')
h.append('/* 効果音の一部分: 始まりと長さ(1/200秒)、高さ(MIDI番号x64)の始めと終わり、音色 0:正弦 1:矩形 2:ノイズ 3:ベル、音量 */\ntypedef struct { u16 at, len; u16 p0, p1; u8 tone, vol; } Seg;\nextern const u8 *const SONG[][4]; extern const Seg *const SES[]; extern const u8 SEN[];')
for s, ts in songs:
    for i, t in enumerate(mml.song(re.findall(r'"([^"]*)"', ts))): c.append(f'static const u8 mu_{s}{i}[] = {{{",".join(map(str, t))}}};')
c.append('const u8 *const SONG[][4] = {' + ', '.join('{' + ', '.join(f'mu_{s}{i}' if i < len(re.findall(r'"([^"]*)"', ts)) else '0' for i in range(4)) + '}' for s, ts in songs) + '};')
import math
pit = lambda f: max(0, round((69 + 12 * math.log2(int(f) / 440)) * 64))
for s, g in ses: c.append(f'static const Seg se_{s}[] = {{' + ', '.join('{%d,%d,%d,%d,%s,%s}' % (round(int(a) / 5), max(1, round(int(b) / 5)), pit(f0), pit(f1), w_, v_) for a, b, f0, f1, w_, v_ in (re.split(r',\s*', x) for x in re.findall(r'\(([^()]*)\)', g))) + '};')
c.append('const Seg *const SES[] = {' + ', '.join(f'se_{s}' for s, _ in ses) + '};'); c.append('const u8 SEN[] = {' + ', '.join(str(g.count('(')) for _, g in ses) + '};')
# 音色。元は2オペレータの式(比、変調の深さと減り方、音量の形)。同じ組を二つ、少しずらして重ね、4オペレータ(アルゴリズム4)にする
def voice(ratio, idx, idx_end, idx_t, att, dec, sus, rel, gain, det, trim=0):
    dr = lambda dbs: max(1, min(31, round((4 + 4 * math.log2(124 * dbs / 96)) / 2))) if dbs > 0 else 0           # 毎秒のデシベル
    ar = lambda t: max(8, min(31, round((4 + 4 * math.log2(8.97 / max(t, 1e-3))) / 2))); rr = max(1, min(15, round((4 + 4 * math.log2(124 / (2.4 * rel)) - 2) / 4)))
    tl = max(0, round(-20 * math.log10(idx / 25.1) / 0.75)); sl = max(0, min(14, round(20 * math.log10(max(idx, idx_end) / idx_end) / 3))); up = idx_end > idx
    if up: tl = max(0, round(-20 * math.log10(idx_end / 25.1) / 0.75))
    m1, m2 = ratio if isinstance(ratio, tuple) else (ratio, ratio); csl = 15 if sus <= 0 else min(14, round(-20 * math.log10(sus) / 3)); ctl = max(0, round(-20 * math.log10(gain) / 0.75)) + 6 + trim
    mod = lambda m, t: [m, tl + t, ar(idx_t if up else 0.002), dr(8.7 / idx_t) if not up else 0, 0, sl << 4 | rr]; car = lambda d: [d << 4 | 1, ctl, ar(att), dr(8.7 * 3 / dec), 3 if sus > 0 else dr(12), csl << 4 | rr]
    a, b, c1, c2 = mod(m1, 0), mod(det << 4 | m2, 2), car(0), car(det); return [4 | 1 << 3] + [x[k] for k in range(6) for x in (a, b, c1, c2)]
VO = [voice(1, 1.9, .3, .25, .004, .9, .12, .12, 1, 1), voice(1, .6, 1.3, .1, .045, .5, .72, .12, .8, 1), voice((3, 4), 1.7, .1, .45, .002, .8, 0, .5, .8, 1), voice(0, 1.8, .5, .12, .004, .5, .45, .05, 1.35, 0), voice(2, .7, .4, .8, .22, 1, .8, .45, .7, 1), voice(1, 2.6, 1.5, .15, .008, .4, .65, .06, .7, 1)]
h.append('/* 音色: FB/ALG と、DT/MUL TL AR D1R D2R SL/RR を各4つ(OP1 OP3 OP2 OP4 の順。レジスタの並びと同じ) */\nextern const u8 VOICE[6][25]; extern const u8 VOLT[16]; /* 音量0-15 -> 下げる量(0.75dB) */')
c.append('const u8 VOICE[6][25] = {' + ',\n'.join('{' + ','.join(map(str, v)) + '}' for v in VO) + '};'); c.append('const u8 VOLT[16] = {127, ' + ', '.join(str(round(-40 * math.log10(v / 15) / .75)) for v in range(1, 16)) + '};')
h.append('extern const u16 FNUM[12]; extern const u16 TPER[48]; /* SSG の周期(MIDI 24-35 の1/4半音ごと) */'); c.append('const u16 FNUM[12] = {' + ', '.join(str(round(72 * 440 * 2 ** ((k - 9) / 12) * 2 ** 20 / 3993600 / 8)) for k in range(12)) + '};'); c.append('const u16 TPER[48] = {' + ', '.join(str(round(62400 / (440 * 2 ** ((24 + k / 4 - 69) / 12)))) for k in range(48)) + '};')
w('data.h', '\n'.join(h) + '\n'); w('data.c', '/* gendata.py が作る。手で直さない */\n#include "sys.h"\n' + '\n'.join(c) + '\n')
print('small', len(small), len(sm), len(smz), 'big', len(big), 'art', len(blob), 'font12', len(g12), len(fb))
