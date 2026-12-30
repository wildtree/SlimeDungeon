"""でたらめにキーを押しつづけて、止まらないかを見る。使い方: soak.py 98|68 種 分 [ユーザディスク]"""
import sys, os, re, random; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import emu
mc, seed, mins = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]); u = sys.argv[4] if len(sys.argv) > 4 else f'build/user{mc}.' + ('hdm' if mc == '98' else 'xdf'); R = random.Random(seed); m = emu.M(); P = os.path.abspath
m.call('start', machine={'98': 'PC-9801VM2-COMPAT', '68': 'X68000'}[mc], media={'fdd0': P(f'build/slime{mc}.' + ('hdm' if mc == '98' else 'xdf')), 'fdd1': P(u)})
if mc == '98': f = next((int(a, 16) + 0x101) * 16 + int(b, 16) for a, b, n in re.findall(r'^([0-9a-f]{4}):([0-9a-f]{4})[*+ ]+(\S+)', open('build/98/slime.map').read(), re.M) if n == '_fcnt'); E = 'little'
else: f = next(int(a, 16) for a, n in re.findall(r'^([0-9a-f]{8}) \S (\S+)', open('build/x68k/slime.map').read(), re.M) if n == 'fcnt'); E = 'big'
g = lambda: int.from_bytes(bytes.fromhex(re.search(r': ((?:[0-9A-F]{2} ){2})', m.call('read_memory', space='main', addr=f, length=2))[1]), E)
m.call('run', ms=14000); t = 14
if seed >= 100:         # 100 以上の種は、ダンジョンへ入ってから始める
    for b, w in [('x', 1000), ('x', 5000), ('up', 500), ('x', 5000)] + [('down', 300)] * (seed % 6) + [('x', 1000), ('x', 5000)]: m.call('key', action='tap', keys=[emu.KEY[b]], hold_ms=80); m.call('run', ms=w); t += w / 1000
last = g(); same = 0; k = 0
while t < mins * 60:
    for _ in range(12):
        b = R.choices(['x', 'z', 'up', 'down', 'left', 'right', 's', 'a'], [34, 7, 14, 16, 12, 14, 1, 1] if seed < 100 else [22, 0, 20, 20, 20, 20, 0, 1])[0]; h = R.choice([60, 60, 60, 300, 700]) if b[0] in 'udlr' else 60
        m.call('key', action='tap', keys=[emu.KEY[b]], hold_ms=h); w = R.choice([100, 150, 400]); m.call('run', ms=w); t += (w + h) / 1000
    n = g(); same = same + 1 if n == last else 0; last = n; k += 1
    if same >= 4: print(f'{mc} {seed}: {t:.0f}秒で止まった', m.call('registers')[:700]); m.call('screenshot', path=os.path.join(emu.OUT, f'dead{mc}_{seed}.png')); break
    if k % (mins * 60 // 7 // 6 + 1) == 0: m.call('screenshot', path=os.path.join(emu.OUT, f's{mc}_{seed}_{k // (mins * 60 // 7 // 6 + 1)}.png'))
else: print(f'{mc} {seed}: {t:.0f}秒 無事')
# スタックの余り: 起動時に 0 で埋めた所が、下からどれだけ手つかずか
a = next((int(a, 16) + 0x101) * 16 + int(b, 16) for a, b in re.findall(r'STACK +STACK +DGROUP +([0-9a-f]{4}):([0-9a-f]{4})', open('build/98/slime.map').read())) if mc == '98' else next(int(a, 16) for a, n in re.findall(r'^([0-9a-f]{8}) \S (\S+)', open('build/x68k/slime.map').read(), re.M) if n == 'stack_top') - 8192
z = 0
while z < 8192:
    h = bytes.fromhex(''.join(re.findall(r': ((?:[0-9A-F]{2} )+)', m.call('read_memory', space='main', addr=a + z, length=16))).replace(' ', ''))
    if any(h): break
    z += 16
print(f'{mc} {seed}: スタックの余り {z} / 8192'); m.close()
