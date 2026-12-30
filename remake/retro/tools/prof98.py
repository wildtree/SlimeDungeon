"""どの関数で時間を使っているかを、20msごとに拾って数える。使い方: prof98.py 台本前 測る長さms"""
import sys, re, os, collections, bisect; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import emu
S = sorted({((int(a, 16) + 0x101) * 16 + int(b, 16), n) for a, b, n in re.findall(r'^([0-9a-f]{4}):([0-9a-f]{4})[*+ ]+(\S+)', open('build/98/slime.map').read(), re.M)}); K = [s[0] for s in S]
m = emu.M(); m.call('start', machine='PC-9801VM2-COMPAT', media={'fdd0': os.path.abspath('build/slime98.hdm'), 'fdd1': os.path.abspath('build/user98.hdm')})
for l in sys.argv[1].split(';'):
    c, _, r = l.strip().partition(' ')
    if c == 'run': m.call('run', ms=int(r))
    elif c == 'hold': m.call('key', action='down', keys=[emu.KEY[r]])
    else:
        for k in r.split(): m.call('key', action='down', keys=[emu.KEY.get(k, k)]); m.call('run', ms=100); m.call('key', action='up', keys=[emu.KEY.get(k, k)]); m.call('run', ms=200)
C = collections.Counter(); ST = int((sys.argv + ['20'])[3]); n = int(sys.argv[2]) // ST; tl = []
W = ['down', 'left', 'right', 'up'] if 'walk' in sys.argv else []; wk = None
def g(n): return int.from_bytes(bytes.fromhex(re.search(r': ((?:[0-9A-F]{2} ){2})', m.call('read_memory', space='main', addr=next(a for a, x in S if x == n), length=2))[1]), 'little')
f0, v0 = g('_fcnt'), g('_vc')
for i in range(n):
    if W and i * ST % 800 < ST:
        if wk: m.call('key', action='up', keys=[emu.KEY[wk]])
        wk = W[i * ST // 800 % 4]; m.call('key', action='down', keys=[emu.KEY[wk]])
    m.call('run', ms=ST); r = m.call('registers'); p = int(re.search(r'PC=([0-9A-F]+)', r)[1], 16); f = 'BIOS' if p >= 0xE8000 else S[bisect.bisect(K, p) - 1][1] if p >= K[0] else '?'; C[f] += 1; tl.append(f)
print(f'{g("_fcnt") - f0} コマ / {g("_vc") - v0} 走査'); m.call('screenshot', path=os.path.join(emu.OUT, 'prof.png'))
for f, c in C.most_common(26): print(f'{c * 100 / n:5.1f}% {f}')
o = 0
for i in range(1, n + 1):
    if i == n or tl[i] != tl[o]:
        if i - o >= 5: print(f'{o * ST}-{i * ST}ms {tl[o]}', end='; ')
        o = i
print(); m.close()
