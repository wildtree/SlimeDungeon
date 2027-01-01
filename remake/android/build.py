"""Android版(jp.wildtree.android.apps.slimedungeon)を作る。Gradleは使わず、Android SDKの道具を直接呼ぶ。

  python android/build.py                  試し用のAPK(デバッグ鍵で署名)
  python android/build.py --install        作って、つないだ端末かエミュレータに入れて起動する
  python android/build.py --release        配布用のAPK(自分の鍵で署名)
  python android/build.py --release --aab  Google Play に出す .aab も作る

配布用の鍵は android/signing.properties に書く(signing.properties.sample がひな形)。
設定がなければ --release は失敗する。デバッグ鍵で代用することはない。
試し用はアプリIDの末尾が .debug になるので、配布用と同じ端末に並べて入れられる(記録も別)。

要るもの: Rust(aarch64-linux-android と x86_64-linux-android)、JDK 17以上、Android SDK(build-tools・platform・ndk)。
SDKは ANDROID_HOME か、いつもの場所から探す。bundletool は BUNDLETOOL で指定するか、.NET や Gradle が入れたものを使う。
"""
import argparse, getpass, os, pathlib, re, shutil, subprocess, sys, zipfile
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parent; HOME = pathlib.Path.home(); WIN = os.name == "nt"
ID = "jp.wildtree.android.apps.slimedungeon"; MIN_API, TARGET_API = 26, 36
ABIS = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}

def die(s): sys.exit("エラー: " + s)
def run(*a, env=None, cwd=None):
    r = subprocess.run([str(x) for x in a], env={**os.environ, **(env or {})}, cwd=cwd)
    if r.returncode: die(f"{pathlib.Path(str(a[0])).name} が失敗しました({r.returncode})")
def nums(p): return [int(x) for x in re.findall(r"\d+", p.name)]
def newest(d, pat="*"):
    v = [x for x in d.glob(pat) if x.is_dir() and any(x.iterdir())]
    # rc版は正式版より後回しにする
    if not v: die(f"{d} に {pat} がありません")
    return max(v, key=lambda x: ("-rc" not in x.name, nums(x)))
def find_sdk():
    c = [os.environ.get("ANDROID_HOME"), os.environ.get("ANDROID_SDK_ROOT"), os.path.join(os.environ.get("LOCALAPPDATA", ""), "Android", "Sdk"), HOME / "Android/Sdk", HOME / "Library/Android/sdk"]
    for d in c:
        if d and (pathlib.Path(d) / "build-tools").is_dir(): return pathlib.Path(d)
    die("Android SDK が見つかりません。ANDROID_HOME を設定してください")
def java(name):
    h = os.environ.get("JAVA_HOME"); p = pathlib.Path(h) / "bin" / (name + (".exe" if WIN else "")) if h else None
    r = str(p) if p and p.exists() else shutil.which(name)
    return r or die(f"JDK の {name} が見つかりません")
def bundletool():
    e = os.environ.get("BUNDLETOOL")
    if e: return pathlib.Path(e) if pathlib.Path(e).is_file() else die(f"BUNDLETOOL のファイルがありません: {e}")
    dn = pathlib.Path(os.environ.get("ProgramFiles", "/usr/share")) / "dotnet/packs"
    v = list(dn.glob("Microsoft.Android.Sdk.*/*/tools/bundletool.jar"))
    if v: return max(v, key=lambda x: nums(x.parent.parent))
    die("--aab には bundletool が要ります。BUNDLETOOL=<bundletool-all-版.jar> で指定してください(https://github.com/google/bundletool/releases)")

def release_key():
    """signing.properties を読む。返り値は (鍵ファイル, 別名, 鍵束のパスワード, 鍵のパスワード)"""
    f = HERE / "signing.properties"
    if not f.exists(): die(f"配布用の鍵の設定 {f} がありません。signing.properties.sample をコピーして、自分の鍵を書いてください")
    kv = dict((k.strip(), v.strip()) for k, v in (l.split("=", 1) for l in f.read_text("utf-8").splitlines() if "=" in l and not l.lstrip().startswith("#")))
    if not kv.get("keyStore") or not kv.get("keyAlias"): die("signing.properties に keyStore と keyAlias を書いてください")
    ks = HERE / kv["keyStore"].replace("\\", "/")
    if not ks.is_file(): die(f"鍵ファイルがありません: {ks}")
    def pw(k, ask):
        v = kv.get(k, "")
        if v.startswith("env:"): return os.environ.get(v[4:]) or die(f"環境変数 {v[4:]} にパスワードを設定してください")
        return v or getpass.getpass(ask + ": ")
    sp = pw("storePass", "鍵束のパスワード"); return ks, kv["keyAlias"], sp, pw("keyPass", "鍵のパスワード") if "keyPass" in kv else sp
def debug_key():
    ks = HOME / ".android/debug.keystore"
    if not ks.exists():
        ks.parent.mkdir(exist_ok=True)
        run(java("keytool"), "-genkeypair", "-keystore", ks, "-storepass", "android", "-keypass", "android", "-alias", "androiddebugkey", "-keyalg", "RSA", "-keysize", "2048", "-validity", "10000", "-dname", "CN=Android Debug,O=Android,C=US")
    return ks, "androiddebugkey", "android", "android"

def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--release", action="store_true", help="自分の鍵で署名した配布用を作る"); ap.add_argument("--aab", action="store_true", help="Google Play 用の .aab も作る(--release と一緒に)"); ap.add_argument("--install", action="store_true", help="端末に入れて起動する")
    o = ap.parse_args()
    if o.aab and not o.release: die("--aab は --release と一緒に使ってください(Google Play はデバッグ鍵を受け付けません)")
    # 鍵の間違いは、時間のかかるビルドの前に知らせる
    ks, alias, sp, kp = release_key() if o.release else debug_key(); secret = {"SLIME_KS_PASS": sp, "SLIME_KEY_PASS_": kp}
    bt = bundletool() if o.aab else None
    sdk = find_sdk(); tools = newest(sdk / "build-tools"); ndk = newest(sdk / "ndk"); jar = newest(sdk / "platforms", "android-*") / "android.jar"
    def tool(n): return next((p for p in (tools / (n + e) for e in ("", ".exe", ".bat")) if p.is_file()), None) or die(f"{n} が {tools} にありません")
    version = re.search(r'^version = "(.+?)"', (HERE / "Cargo.toml").read_text("utf-8"), re.M)[1]; a, b, c = map(int, version.split(".")); code = a * 10000 + b * 100 + c
    kind = "release" if o.release else "debug"; app = ID if o.release else ID + ".debug"
    work = ROOT / "target/android" / kind; dist = ROOT / "dist"; dist.mkdir(exist_ok=True)
    if work.exists(): shutil.rmtree(work)
    (work / "classes").mkdir(parents=True); (work / "dex").mkdir()

    # Rust(どちらの種類でも最適化したものを使う)
    host = {"win32": "windows", "darwin": "darwin"}.get(sys.platform, "linux") + "-x86_64"; llvm = ndk / "toolchains/llvm/prebuilt" / host / "bin"; libs = {}
    for abi, t in ABIS.items():
        cc = llvm / (f"{t}{MIN_API}-clang" + (".cmd" if WIN else "")); key = t.upper().replace("-", "_")
        if not cc.exists(): die(f"NDK の {cc} がありません")
        # 16KBページの端末でも動くようにそろえる
        run("cargo", "build", "--release", "--lib", "-p", "slime_android", "--target", t, cwd=ROOT, env={f"CARGO_TARGET_{key}_LINKER": str(cc), f"CARGO_TARGET_{key}_RUSTFLAGS": "-Clink-arg=-Wl,-z,max-page-size=16384"})
        libs[abi] = ROOT / "target" / t / "release/libslime_android.so"

    # Java
    run(java("javac"), "--release", "11", "-encoding", "UTF-8", "-Xlint:-options", "-cp", jar, "-d", work / "classes", *sorted((HERE / "java").rglob("*.java")))
    run(tool("d8"), "--release" if o.release else "--debug", "--min-api", MIN_API, "--lib", jar, "--output", work / "dex", *sorted((work / "classes").rglob("*.class")))

    # 資源と、包みの組み立て
    res = work / "res"; shutil.copytree(HERE / "res", res)
    (res / "values/name.xml").write_text(f'<?xml version="1.0" encoding="utf-8"?>\n<resources><string name="app_name">スライムダンジョン{"" if o.release else "(試)"}</string></resources>\n', "utf-8")
    run(tool("aapt2"), "compile", "--dir", res, "-o", work / "res.zip")
    def link(out, *x): run(tool("aapt2"), "link", "-I", jar, "--manifest", HERE / "AndroidManifest.xml", "--min-sdk-version", MIN_API, "--target-sdk-version", TARGET_API, "--version-code", code, "--version-name", version, "--rename-manifest-package", app, *([] if o.release else ["--debug-mode"]), *x, "-o", out, work / "res.zip")
    link(work / "unsigned.apk")
    with zipfile.ZipFile(work / "unsigned.apk", "a") as z:
        z.write(work / "dex/classes.dex", "classes.dex", zipfile.ZIP_DEFLATED)
        for abi, f in libs.items(): z.write(f, f"lib/{abi}/{f.name}", zipfile.ZIP_STORED)
        z.write(ROOT / "packaging/licenses/android.txt", "assets/LICENSES.txt", zipfile.ZIP_DEFLATED)
    run(tool("zipalign"), "-f", "-P", "16", "4", work / "unsigned.apk", work / "aligned.apk")
    apk = dist / f"SlimeDungeon-{version}-android{'' if o.release else '-debug'}.apk"
    run(tool("apksigner"), "sign", "--ks", ks, "--ks-key-alias", alias, "--ks-pass", "env:SLIME_KS_PASS", "--key-pass", "env:SLIME_KEY_PASS_", "--v4-signing-enabled", "false", "--out", apk, work / "aligned.apk", env=secret)
    run(tool("apksigner"), "verify", apk); print(apk)

    if o.aab:
        link(work / "proto.apk", "--proto-format"); base = work / "base.zip"
        with zipfile.ZipFile(work / "proto.apk") as i, zipfile.ZipFile(base, "w", zipfile.ZIP_DEFLATED) as z:
            for n in i.namelist(): z.writestr("manifest/AndroidManifest.xml" if n == "AndroidManifest.xml" else n, i.read(n))
            z.write(work / "dex/classes.dex", "dex/classes.dex")
            for abi, f in libs.items(): z.write(f, f"lib/{abi}/{f.name}")
            z.write(ROOT / "packaging/licenses/android.txt", "assets/LICENSES.txt")
        aab = dist / f"SlimeDungeon-{version}-android.aab"; aab.unlink(missing_ok=True)
        run(java("java"), "-jar", bt, "build-bundle", f"--modules={base}", f"--output={aab}")
        run(java("jarsigner"), "-keystore", ks, "-storepass:env", "SLIME_KS_PASS", "-keypass:env", "SLIME_KEY_PASS_", "-sigalg", "SHA256withRSA", "-digestalg", "SHA-256", aab, alias, env=secret); print(aab)
    if o.install:
        adb = sdk / "platform-tools" / ("adb.exe" if WIN else "adb"); run(adb, "install", "-r", apk); run(adb, "shell", "am", "start", "-n", f"{app}/{ID}.MainActivity")
if __name__ == "__main__":
    for s in (sys.stdout, sys.stderr): s.reconfigure(encoding="utf-8", line_buffering=True)
    main()
