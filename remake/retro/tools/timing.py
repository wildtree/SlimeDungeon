"""画面が変わった時刻を並べる(読みこみと描画の速さを見る)。使い方: timing.py 98|68 fdd0 fdd1 "run ミリ秒;keys x" """
import sys, hashlib, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import emu
def main(mach, d0, d1, script, step=100):
    m = emu.M(); t = 0; last = None; p = os.path.join(emu.OUT, 't.png'); os.makedirs(emu.OUT, exist_ok=True); med = {'fdd0': os.path.abspath(d0)}
    if d1 != '-': med['fdd1'] = os.path.abspath(d1)
    m.call('start', machine={'98': 'PC-9801VM2-COMPAT', '68': 'X68000'}[mach], media=med)
    def adv(ms):
        nonlocal t, last
        for _ in range(ms // step):
            m.call('run', ms=step); t += step; m.call('screenshot', path=p); h = hashlib.md5(open(p, 'rb').read()).hexdigest()
            if h != last: print(f'{t / 1000:.1f}', end=' ', flush=True); last = h
    for l in script.split(';'):
        c, _, r = l.strip().partition(' ')
        if c == 'run': adv(int(r))
        else:
            print(f'\n[{r} @{t / 1000:.1f}]', end=' ')
            for k in r.split(): m.call('key', action='down', keys=[emu.KEY.get(k, k)]); adv(100); m.call('key', action='up', keys=[emu.KEY.get(k, k)]); adv(200)
    print(); m.close()
if __name__ == '__main__': main(*sys.argv[1:5])
