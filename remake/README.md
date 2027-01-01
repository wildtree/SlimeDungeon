# スライムダンジョン(全面改訂版)

自動生成される一画面ダンジョンと町を行き来して、ゆるく依頼をこなすゲームです。出てくるのはスライムだけ。
設計の考え方は [DESIGN.md](DESIGN.md) にあります。

![画面](docs/screens.png)

## 動かす

Rustが必要です(1.99で確認しています)。

```
cargo run --release
```

LinuxではALSAとudevの開発用ファイル(`libasound2-dev` `libudev-dev`)も使います。ないときは `--no-default-features` で音とゲームパッドを外せます(`--features sound` / `--features gamepad` で片方だけ戻せます)。

## 操作

| 働き | キー | ゲームパッド |
|---|---|---|
| 移動・選択 | 矢印 / テンキー | 十字・左スティック |
| 決定・調べる | X / Enter / Space | 下ボタン(A) |
| 取消 | Z / Esc / Backspace | 右ボタン(B) |
| 手帳(装備・道具・図鑑・勲章・設定) | S / Tab | 上ボタン(Y) / Start |
| 切替など | A | 左ボタン(X) / L |
| 全画面 | F11 / Alt+Enter | (設定画面から) |

ゲームパッドは、ゲームの窓が前にあるときだけ効きます。ゲームパッドで遊んでいる間は、画面が消えたりロックされたりしません。最後の操作から5分たつと、いつもの設定にもどります(Android版は、開いている間ずっと消えません)。Linuxでは `xdg-screensaver`(`xdg-utils`)を使います。

記録は町で自動的に残ります。ダンジョンの途中で閉じると、次は町に帰ってきたところから始まります。

## シナリオ

C級になってギルドを支援すると、ギルドの「シナリオに挑む」で、ひとつづきの物語に挑めます。難しいものほど、高いギルドのLvが要ります(★1と★2はLv2、★3はLv3、★4はLv4、★5はLv5)。はじめから五つ入っていて、クリアすると勲章と称号がもらえます。勲章は手帳の「勲章」で眺められます。

人からもらったシナリオ(`.slsc`)は、同じ画面の「ファイルから追加する」で加えます。Windows・Mac・Linuxでは、窓にファイルを落とすか、「置き場所をひらく」で出るフォルダに入れてもかまいません(Linuxのファイル選択の窓には `zenity` か `kdialog` が要ります。ないときは項目が出ません)。付属のものも加えたものも、記録と同じ場所の `scenarios` に一つずつファイルで置かれます(Web版はブラウザの中)。インターネットから取ってくる働きはありません。

自分で作るには [scenarios/README.md](scenarios/README.md) を読んでください。

## 記録

場所: Windows `%APPDATA%\WildTreeJP\SlimeDungeon2`、macOS `~/Library/Application Support/WildTreeJP/SlimeDungeon2`、Linux `~/.local/share/WildTreeJP/SlimeDungeon2`。Web版はブラウザの中です。環境変数 `SLIME_DUNGEON_DATA` で変えられます(Web版とAndroid版を除く)。前の版(C#)の記録とは別で、引き継ぎはありません。

## 配布用に作る

できたものはすべて `dist/` に入ります。

| 機種 | 作り方 | できるもの |
|---|---|---|
| Windows | `powershell -ExecutionPolicy Bypass -File packaging\windows\build.ps1` | `SlimeDungeon-<版>-windows-x64-setup.exe` |
| Linux | `sh packaging/linux/build-deb.sh` | `slimedungeon_<版>_<機種>.deb` |
| Web | `python web/build.py --zip` | `web/` と `SlimeDungeon-<版>-web.zip` |
| Android | 下の「Android版」 | `.apk` `.aab` |
| PC-9801・X68000 | `sh retro/release.sh`(WSL / Linux) | `retro/` に2HDのディスクイメージ |

版の番号は、WindowsとLinuxは `desktop/Cargo.toml`、Webは `web/Cargo.toml`、Androidは `android/Cargo.toml` の `version` です。

配布物には、`packaging/licenses/` のライセンス文が入ります。`Cargo.lock` の部品が変わったときや、Rust を新しくしたときは、`tools/gen_licenses.py` で作り直します(使い方はその先頭に)。

### Windows

Inno Setup 7 を使います。ふつうは自分だけに(管理者の許可なしで)入り、全員用も選べます。アンインストールしても記録は残ります。

### Linux

Ubuntuなどの上(WSLでもよい)で作ります。

```
sudo apt install cargo dpkg-dev pkg-config libasound2-dev libudev-dev
sh packaging/linux/build-deb.sh
sudo apt install ./dist/slimedungeon_2.0.1_amd64.deb
```

Ubuntu 26.04で作ったものは、glibc 2.39以上(Ubuntu 24.04、Debian 13 など)に入ります。もっと古いLinuxに入れたいときは、その古いLinuxの上で作ります。
`DEB_MAINTAINER="名前 <メール>"` を付けると、作った人の欄を変えられます。

### Web版

```
rustup target add wasm32-unknown-unknown
python web/build.py --serve          # 作って http://localhost:8080/ で試す
```

`dist/web/` の中身をそのままWebサーバに置けば動きます。サーバ側の仕掛けは要りません(`index.html` をファイルとして直接開いても動きません)。

- スマートフォンやタブレットでは、Android版と同じ操作パッドが出ます。キーボードかゲームパッドを使うと引っ込み、画面に触るとまた出ます
- 音は、最初に何か押したときから鳴ります(ブラウザの決まり)
- 記録はそのブラウザの中に残ります。ブラウザのデータを消すと記録も消えます。ほかの版との引き継ぎはありません
- **https** に置くと、一度開いたあとはオフラインでも動き、「ホーム画面に追加」でアプリのように使えます。httpでも遊ぶことはできます
- 中身を入れ替えると、遊んでいる人に「新しい版があります」と出ます

## Android版

Android 8.0以降で動きます。操作パッドは、縦画面ではゲームの下に、横画面では左右に分かれて出ます(左: 十字キー・切替、右: 決定・取消・手帳)。
外付けのゲームパッドとキーボードも使えます。「戻る」は取消と同じ働きです。

折りたたみ端末では、遊んでいる途中で開いても閉じても、そのまま続きます。並び方は画面の形で決まります。

| 形 | 並び方 |
|---|---|
| 縦長、広げた正方形に近い画面 | 上にゲーム、下にパッド |
| 横長 | まん中にゲーム、左右にパッド |
| 半開きで机に置いたとき(折り目が横) | 折り目から上がゲーム、下がパッド |

折り目の位置は、端末に入っている `androidx.window.extensions` から直接受け取ります(`FoldWatch.java`)。持っていない端末でもふつうに動きます。

Gradleは使わず、Android SDKの道具を直接呼んで作ります。要るものは Python、JDK 17以上、Android SDK(build-tools・platform・ndk)と、Rustの次の部品です。

```
rustup target add aarch64-linux-android x86_64-linux-android
```

### 試し用(デバッグ鍵)

```
python android/build.py              # dist/SlimeDungeon-<版>-android-debug.apk
python android/build.py --install    # つないだ端末に入れて起動するところまで
```

アプリIDの末尾に `.debug` が付くので、配布用と並べて入れられます(記録も別になります)。

### 配布用(自分の鍵)

最初の一度だけ、鍵を作ります。**鍵ファイルとパスワードはなくさないこと**(なくすと、同じアプリの更新版を出せなくなります)。

```
keytool -genkeypair -v -keystore android/slimedungeon-upload.keystore -alias upload -keyalg RSA -keysize 4096 -validity 10000
```

`android/signing.properties.sample` を `android/signing.properties` という名前でコピーし、鍵の場所と別名を書きます。
パスワードは環境変数で渡せます(ひな形がその形です)。空にしておけば、ビルドのときに聞かれます。

```
$env:SLIME_STORE_PASS = "...."
$env:SLIME_KEY_PASS   = "...."
python android/build.py --release          # dist/SlimeDungeon-<版>-android.apk
python android/build.py --release --aab    # Google Play に出す .aab も
```

鍵の設定がなければ `--release` は止まります。デバッグ鍵で代用することはありません。
鍵ファイル(`*.keystore` `*.jks`)と `signing.properties` は `.gitignore` に入れてあります。
Google Play に載せる絵・説明文・手順は [packaging/play/](packaging/play/README.md) にあります。更新版を出すときは、`android/Cargo.toml` の `version` を上げます(2.1.0 → 番号20100)。

## 構成

| 場所 | 中身 |
|---|---|
| `core/` | 遊びのすべて。ルール・画面・絵・曲データ。`no_std`・整数のみ・外部ライブラリなし |
| `core/src/data.rs` | スライム・装備・魔法・ダンジョンなどの数値表。調整はまずここ |
| `core/src/scenario.rs` | シナリオの形式・検査・進行 |
| `scenarios/` | 付属のシナリオの元の文章(ネタバレ)と、作り方 |
| `desktop/` | 窓・キー・音・ファイルだけの薄い層(winit / softbuffer / cpal / gilrs) |
| `android/` | Android版。`src/` が橋渡し(Rust)、`java/` が画面・パッド・音、`build.py` が組み立て |
| `web/` | Web版。`src/` が橋渡し(Rust → WebAssembly)、`static/` が画面・パッド・音・記録、`build.py` が組み立て |
| `retro/` | PC-9801VM2・X68000版(C とアセンブラ)。[retro/README.md](retro/README.md) |
| `packaging/` | Windowsのインストーラー、Linuxのdeb、アプリの絵、Google Play の素材 |
| `devtools/` | 自動プレイ・画面の書き出し・でたらめ操作の耐久試験 |
| `tools/` `art/` | 絵を作るPythonスクリプトと、その出力 |

```
cargo test --workspace --release                     # 検査
cargo run --release -p devtools -- sim 16            # 自動プレイで釣り合いを測る
cargo run --release -p devtools -- monkey 12         # でたらめ操作で落ちないか
cargo run --release -p devtools -- shot 出力先        # 全画面を画像(ppm)に
cargo run --release -p devtools -- tales 出力先       # シナリオと勲章の画面を画像に
cargo run --release -p devtools -- duels 12          # シナリオの決闘の勝率を測る
```

絵を作り直すとき(Python + numpy + pillow): `tools/` で `gen_pics.py` `gen_slimes.py` `gen_map.py` を実行し、最後に `pack.py`。アプリの絵(`packaging/icons/`)は `gen_icons.py`、Google Play 用は `gen_play.py`(Pillowだけでよい)。

## ほかの機種へ移すとき

`core` に渡すものは「押されているキー」、受け取るものは「640x400・1画素1バイト(0〜15)の画面」「16色のパレット(各4bit)」「曲名・効果音名・保存データ」だけです。

- 毎秒60回 `Game::tick`、描く前に `Game::draw`、その後 `Game::take_out` を呼ぶ
- 画面はプレーン4枚に分ければPC-98などの16色画面にそのまま載る
- 曲はMML(`core/src/sound.rs`)。FM3声+αを想定。音のない機種では無視してよい
- 絵と文字は `core/assets/` に約1.7MB。メモリの少ない機種では必要な分だけ読む形への変更が要る
- 640KBの機種に移した例が [retro/](retro/README.md)

## ライセンス

[MIT ライセンス](../LICENSE)です。ただし、下の絵とフォント、組みこんだ部品は別です。くわしくは [NOTICE.md](../NOTICE.md)。

- 町・題名・墓・戦闘背景の絵: 前の版の `assets` を640x400・16色に変換したもの。Google Gemini が生成した絵で、MIT ライセンスには含めません
- 文字: 東雲フォント(パブリックドメイン。`art/font/` に原本と文書)
