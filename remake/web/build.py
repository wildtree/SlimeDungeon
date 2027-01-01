"""Web版を dist/web/ に作る。中身をそのままWebサーバに置けば動く(サーバ側の仕掛けは要らない)。

  python web/build.py              作る
  python web/build.py --zip        dist/SlimeDungeon-<版>-web.zip にもまとめる
  python web/build.py --serve      作って、http://localhost:8080/ で試す(--port で番号を変えられる)

要るもの: Rust と  rustup target add wasm32-unknown-unknown
"""
import argparse, hashlib, http.server, json, os, pathlib, re, shutil, subprocess, sys, zipfile
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parent; OUT = ROOT / "dist/web"; WASM = "wasm32-unknown-unknown"

class Handler(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".js": "text/javascript", ".wasm": "application/wasm", ".webmanifest": "application/manifest+json"}
    def end_headers(self): self.send_header("Cache-Control", "no-cache"); super().end_headers()

def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--zip", action="store_true"); a.add_argument("--serve", action="store_true"); a.add_argument("--port", type=int, default=8080); a = a.parse_args()
    if subprocess.run(["cargo", "build", "--release", "-p", "slime_web", "--target", WASM], cwd=ROOT).returncode: sys.exit("エラー: cargo build が失敗しました")
    ver = re.search(r'^version\s*=\s*"(.+?)"', (HERE / "Cargo.toml").read_text("utf-8"), re.M)[1]
    shutil.rmtree(OUT, ignore_errors=True); shutil.copytree(HERE / "static", OUT, ignore=shutil.ignore_patterns("sw.js"))
    shutil.copy(pathlib.Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / WASM / "release/slime_web.wasm", OUT / "slime.wasm"); (OUT / "icons").mkdir(); shutil.copy(ROOT / "packaging/licenses/web.txt", OUT / "LICENSES.txt")
    for n in ("slimedungeon-32", "slimedungeon-192", "slimedungeon-512", "maskable-512"): shutil.copy(ROOT / f"packaging/icons/{n}.png", OUT / "icons")
    # ファイルの一覧と中身の印を埋める。中身が変われば、遊んでいる人に更新の知らせが出る
    files = sorted(p.relative_to(OUT).as_posix() for p in OUT.rglob("*") if p.is_file()); h = hashlib.sha256()
    for f in files: h.update(f.encode() + b"\0" + (OUT / f).read_bytes())
    sw = (HERE / "static/sw.js").read_text("utf-8").replace("@BUILD@", f"{ver}-{h.hexdigest()[:12]}").replace("@FILES@", json.dumps(["./"] + files))
    (OUT / "sw.js").write_text(sw, "utf-8"); print(OUT)
    if a.zip:
        z = ROOT / f"dist/SlimeDungeon-{ver}-web.zip"
        with zipfile.ZipFile(z, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as o:
            for f in files + ["sw.js"]: o.write(OUT / f, f)
        print(z)
    if a.serve:
        s = http.server.ThreadingHTTPServer(("127.0.0.1", a.port), lambda *x: Handler(*x, directory=str(OUT))); print(f"http://localhost:{a.port}/  (Ctrl+C で終わる)", flush=True)
        try: s.serve_forever()
        except KeyboardInterrupt: pass
main()
