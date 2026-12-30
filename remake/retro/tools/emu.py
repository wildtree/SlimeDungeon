"""RetroPCEmu の MCP サーバーで動かして確かめる。台本は1行に1つ:
 run ミリ秒 / k キー [押す長さms] / keys "x x down down" / shot 名前 / fd スロット 先 / 他は道具の名前と JSON
使い方: emu.py 98|68 fdd0 fdd1 台本..."""
import subprocess, json, sys, os
E = os.environ.get('RETROPCEMU', os.path.expanduser('~/work/RetroPCEmu')); HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.abspath(os.path.join(HERE, '../build/shots'))
class M:
    def __init__(s): s.p = subprocess.Popen([E + r'\target\release\emu-mcp.exe'], cwd=E, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL); s.i = 0; s.rpc('initialize', {'protocolVersion': '2024-11-05', 'capabilities': {}, 'clientInfo': {'name': 'slime', 'version': '1'}}); s.send({'jsonrpc': '2.0', 'method': 'notifications/initialized'})
    def send(s, o): s.p.stdin.write((json.dumps(o) + '\n').encode()); s.p.stdin.flush()
    def rpc(s, m, a):
        s.i += 1; s.send({'jsonrpc': '2.0', 'id': s.i, 'method': m, 'params': a})
        while True:
            l = s.p.stdout.readline(); assert l, 'サーバーが止まった'; r = json.loads(l)
            if r.get('id') == s.i: return r
    def call(s, n, **a): r = s.rpc('tools/call', {'name': n, 'arguments': a}); r = r.get('result', r); return '\n'.join(c.get('text', '<img>') for c in r.get('content', [])) if 'content' in r else str(r)
    def close(s): s.p.stdin.close(); s.p.wait(20)
KEY = {'x': 'KeyX', 'z': 'KeyZ', 's': 'KeyS', 'a': 'KeyA', 'up': 'ArrowUp', 'down': 'ArrowDown', 'left': 'ArrowLeft', 'right': 'ArrowRight'}
def go(mach, d0, d1, script):
    m = M(); A = lambda p: os.path.abspath(p); med = {'fdd0': A(d0)}
    if d1 != '-': med['fdd1'] = A(d1)
    print(m.call('start', machine={'98': 'PC-9801VM2-COMPAT', '68': 'X68000'}[mach], media=med)[:200])
    try:
        for l in script:
            c, _, r = l.strip().partition(' '); r = r.strip()
            if c == 'run': m.call('run', ms=int(r))
            elif c == 'keys':
                for k in r.split(): m.call('key', action='tap', keys=[KEY.get(k, k)], hold_ms=60); m.call('run', ms=140)
            elif c == 'k': k, _, h = r.partition(' '); m.call('key', action='tap', keys=[KEY.get(k, k)], hold_ms=int(h or 60))
            elif c == 'shot': x = m.call('screenshot', path=os.path.join(OUT, r + '.png')); print(r, x[:80])
            elif c == 'fd': s, _, p = r.partition(' '); print(m.call('media', action='insert' if p else 'eject', slot='fdd' + s, **({'path': A(p)} if p else {}))[:200])
            elif c: print(l, '->', m.call(c, **(json.loads(r) if r else {}))[:3000])
    finally: m.close()
if __name__ == '__main__': os.makedirs(OUT, exist_ok=True); go(sys.argv[1], sys.argv[2], sys.argv[3], [x for a in sys.argv[4:] for x in a.split(';')])
