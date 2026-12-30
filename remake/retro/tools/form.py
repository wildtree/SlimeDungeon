"""記録(SLD2)とシナリオ(.slsc)の並び。Rust 版(UTF-8)と 16ビット機版(シフトJIS)の間で読みかえる。
並びは同じで、文字の符号と、シナリオの包み(かき混ぜと検査の数)だけが違う。
使い方: form.py to16|to32 元 先        記録の読みかえ"""
import struct, sys
from sj import sj
NC, NS, NI, ND, NT = 20, 30, 12, 8, 26
G = ('o', [('', 'B'), ('', 'B'), ('', 'B'), ('', 'B'), ('', ('v', ('opt', 'BB')))])
QUEST = 'BIiiIiiiBBBB'
COND = [('', 'Bii'), ('', 's'), ('', 's')]; NEED = [('', 'B'), ('', ('v', ('o', COND)))]
TASK = 'BiiiBi'; DUEL = [('', 's'), ('', 'Iiiii'), ('', ('v', 'I')), ('', 's')]
BADGE = [('', 'BBB'), ('', 's'), ('', ('v', 'B'))]; AWARD = [('', 's'), ('', 'Bi')]; PAGES = ('v', 's')
STEP = [('', 's'), ('', 's'), ('', 'BB'), ('', 's'), ('', 's'), ('', 's'), ('', 's'), ('', ('v', ('o', NEED))), ('', TASK), ('', ('opt', ('o', DUEL))), ('', ('v', ('o', [('', 's'), ('', 's')]))), ('', PAGES), ('', ('v', 'BBBBi'))]
END = [('', 's'), ('', ('v', ('o', NEED))), ('', PAGES)]
SCN = ('o', [('', 's'), ('', 'H'), ('', 's'), ('', 's'), ('', 'BIi'), ('', PAGES), ('', ('v', ('o', NEED))), ('', ('v', ('o', STEP))), ('', ('v', ('o', END))), ('', ('o', BADGE)), ('', ('o', AWARD))])
MEDAL = ('o', [('', 's'), ('', 's'), ('', 'B'), ('', ('o', BADGE)), ('', ('o', AWARD)), ('', 'Biii'), ('', ('v', ('o', [('', 's'), ('', PAGES)]))), ('', 'I')])
RUN = ('o', [('', 'sealed'), ('', 'i'), ('', ('v', 'B')), ('', ('v', 'B')), ('', ('v', 'i')), ('', ('v', 'B'))])
EXTRA = ('o', [('', ('opt', RUN)), ('', ('v', MEDAL)), ('', 'I'), ('', PAGES), ('', PAGES)])
PLAYER = ('o', [('', 's'), ('', 'BB' + 'i' * 14 + 'I' + 'i' * 5), ('', ('v', 'B')), ('', 'i'), ('', ('opt', G)), ('', ('opt', G)), ('', ('opt', G)), ('', ('v', G)), ('', 'i' * (NI + 1) + 'B' * (NC * 5 + NC) + 'i' * 8 + 'B' * 8 + 'i' * (2 + 3 + NS + 1 + 9 + 1) + 'B' * (1 + 5 + ND + 2)),
    ('', ('v', QUEST)), ('', 'ii' + 'B' * (NT + 1) + 'i' * 6 + 'BIi'), ('', EXTRA)])
class C:
    def __init__(s, d, back): s.d, s.p, s.o, s.back = d, 0, bytearray(), back
    def raw(s, n): b = s.d[s.p:s.p + n]; assert len(b) == n, 'こわれています'; s.p += n; return b
    def walk(s, t):
        if t == 's':
            n = struct.unpack('<H', s.raw(2))[0]; b = s.raw(n); b = b.decode('cp932').replace('～', '〜').encode('utf-8') if s.back else sj(b.decode('utf-8')); s.o += struct.pack('<H', len(b)) + b
        elif t == 'sealed':
            n = struct.unpack('<H', s.raw(2))[0]; b = s.raw(n); b = seal(conv(b, SCN, True)) if s.back else conv(unseal(b), SCN, False); s.o += struct.pack('<H', len(b)) + b
        elif isinstance(t, str): s.o += s.raw(struct.calcsize('<' + t))
        elif t[0] == 'o':
            for _, x in t[1]: s.walk(x)
        elif t[0] == 'opt':
            b = s.raw(1); s.o += b
            if b[0]: s.walk(t[1])
        elif t[0] == 'v':
            b = s.raw(2); s.o += b
            for _ in range(struct.unpack('<H', b)[0]): s.walk(t[1])
def conv(d, t, back):
    c = C(d, back); c.walk(t); assert c.p == len(d), 'あまりがあります'; return bytes(c.o)
def fsum(b):
    h = 0x811c9dc5
    for x in b: h = (h ^ x) * 0x01000193 & 0xffffffff
    return h
def mix(b, seed, back):
    s = (seed ^ 0x5b1ed00d) | 1; prev = seed & 255; o = bytearray()
    for x in b:
        s ^= s << 13 & 0xffffffff; s ^= s >> 17; s ^= s << 5 & 0xffffffff; k, r = s >> 11 & 255, s >> 24 & 7
        if back: y = ((x >> r | x << 8 - r) & 255) ^ k ^ prev; prev = x
        else: y = x ^ k ^ prev; y = (y << r | y >> 8 - r) & 255; prev = y
        o.append(y)
    return bytes(o)
def seal(b): c = fsum(b); seed = ((c << 9 | c >> 23) & 0xffffffff) ^ 0x13572468; return b'SLSC\x01' + struct.pack('<I', seed) + mix(struct.pack('<I', c) + b, seed, False)
def unseal(f):
    assert f[:5] == b'SLSC\x01', 'シナリオのファイルではありません'; d = mix(f[9:], struct.unpack('<I', f[5:9])[0], True); assert fsum(d[4:]) == struct.unpack('<I', d[:4])[0], 'ファイルがこわれています'; return d[4:]
def save(d, back):
    assert d[:4] == b'SLD2'; b = conv(d[10:], PLAYER, back); return d[:6] + struct.pack('<I', fsum(b)) + b
if __name__ == '__main__': open(sys.argv[3], 'wb').write(save(open(sys.argv[2], 'rb').read(), sys.argv[1] == 'to32'))
