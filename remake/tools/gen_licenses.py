"""配布物に入れるライセンス文を packaging/licenses/ に作る。部品を足したり版を上げたりしたら、作り直す。

  python tools/gen_licenses.py windows android web retro     (retro は環境変数 OW_LICENSE に Open Watcom の license.txt の場所)
  python3 tools/gen_licenses.py linux                        (Linux の上で。WSL でもよい)

Rust の標準ライブラリの分は、rustup で入れた Rust に付いてくる文書(rust-docs)から取る。配布物を作るのと同じ Rust で動かすこと。"""
import html, json, os, pathlib, re, subprocess, sys
R = pathlib.Path(__file__).resolve().parents[1]; O = R / "packaging/licenses"; O.mkdir(exist_ok=True)
T = {"windows": ("slime_dungeon", "x86_64-pc-windows-msvc"), "linux": ("slime_dungeon", "x86_64-unknown-linux-gnu"), "android": ("slime_android", "aarch64-linux-android"), "web": ("slime_web", "wasm32-unknown-unknown")}
BAR = "=" * 78; rd = lambda p: pathlib.Path(p).read_text("utf-8", "replace").replace("\r\n", "\n").strip("\n")
def out(*a): return subprocess.run(a, cwd=R, check=True, capture_output=True, encoding="utf-8").stdout
DOC = pathlib.Path(out("rustc", "--print", "sysroot").strip()) / "share/doc/rust"
def std():
    """標準ライブラリのうち、できあがったプログラムに入りうる部品だけを抜き出す"""
    f = DOC; s = (f / "COPYRIGHT-library.html").read_text("utf-8"); last = {}; v = [f"The Rust Standard Library\nLicense: MIT OR Apache-2.0 (Unicode data: Unicode-3.0)\nCopyright (c) The Rust Project Developers (see https://thanks.rust-lang.org)\n\n" + rd(f / "licenses/MIT.txt") + "\n\n" + rd(f / "licenses/Unicode-3.0.txt")]
    for b in re.split(r"(?=<h3>\U0001f4e6 )|(?=\U0001f4e6 )", s)[1:]:
        t = html.unescape(re.sub(r"<[^>]*>", "", b)).strip("\n"); n = t.split("\n")[0].replace("\U0001f4e6", "").strip()
        if re.match(r"(hashbrown|foldhash|memchr|rustc-demangle|gimli|cfg-if|libc|dlmalloc|addr2line|miniz_oxide|object|adler2|compiler_builtins)-\d", n): last[n.rsplit("-", 1)[0]] = (re.sub(r"\n\s*\n\s*(\n\s*)+", "\n\n", n + "\n" + "\n".join(x.rstrip() for x in t.split("\n")[1:])))
    return ("\n" + "-" * 78 + "\n").join(v + list(last.values()))
def crates(pkg, target):
    """同じ文は一度だけ書いて、使っている部品の名前を並べる"""
    use = {tuple(l.split()[:2]) for l in out("cargo", "tree", "--locked", "-p", pkg, "-e", "normal,no-proc-macro", "--prefix", "none", "--target", target).splitlines() if l.strip()}; by, miss = {}, []; use = {u for u in use if not u[0].startswith("slime_")}
    if not use: return []
    for p in json.loads(out("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target))["packages"]:
        if (p["name"], "v" + p["version"]) not in use or not p["source"]: continue
        d = pathlib.Path(p["manifest_path"]).parent; lic = p["license"]; fs = sorted(f for f in d.iterdir() if f.is_file() and re.match(r"(licen[sc]e|copying|copyright|notice|unlicense)", f.name, re.I))
        mit = [f for f in fs if "mit" in f.name.lower() or (re.search("permission is hereby granted", rd(f), re.I) and not re.search("apache", f.name, re.I))]
        if re.search(r"\bMIT\b", lic) and " AND " not in lic and mit: fs = mit + [f for f in fs if f.name.lower().startswith(("notice", "copyright"))]
        name = f'{p["name"]} {p["version"]}  ({lic})  {p["repository"] or ""}'.rstrip()
        if not fs: miss.append((name, lic, p["authors"]))
        for f in fs: by.setdefault(rd(f), []).append(name)
    for name, lic, au in miss:
        print("文が入っていない部品:", name, au); k = "Apache-2.0" if "MIT" not in lic else "MIT"
        by.setdefault(re.sub(r"Copyright \(c\) <.*\n+", "", rd(DOC / f"licenses/{k}.txt")), []).append(name + ("  Copyright (c) " + ", ".join(re.sub(r" *<.*?>", "", a) for a in au) if au else ""))
    return [f"{BAR}\n" + "\n".join(sorted(n)) + f"\n{BAR}\n\n{t}" for t, n in sorted(by.items(), key=lambda x: sorted(x[1])[0].lower())]
for k in sys.argv[1:] or sys.exit(__doc__):
    v = ["Slime Dungeon / スライムダンジョン\n\n" + rd(R.parent / "LICENSE"), f"{BAR}\n" + rd(R.parent / "NOTICE.md")]
    if k == "retro":
        v.append(f"{BAR}\nOpen Watcom C runtime library (PC-9801 版だけ / PC-9801 build only)\nSource code: https://github.com/open-watcom/open-watcom-v2\n{BAR}\n\n" + rd(os.environ["OW_LICENSE"]))
    else: v += crates(*T[k]) + [f"{BAR}\nRust standard library\n{BAR}\n\n" + std()]
    (O / f"{k}.txt").write_text("\n\n\n".join(v) + "\n", "utf-8", newline="\n"); print(O / f"{k}.txt", (O / f"{k}.txt").stat().st_size)
