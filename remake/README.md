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
| 手帳(装備・道具・図鑑・設定) | S / Tab | 上ボタン(Y) / Start |
| 切替など | A | 左ボタン(X) / L |
| 全画面 | F11 / Alt+Enter | (設定画面から) |

記録は町で自動的に残ります。ダンジョンの途中で閉じると、次は町に帰ってきたところから始まります。

記録の場所: Windows `%APPDATA%\WildTreeJP\SlimeDungeon2`、macOS `~/Library/Application Support/WildTreeJP/SlimeDungeon2`、Linux `~/.local/share/WildTreeJP/SlimeDungeon2`。環境変数 `SLIME_DUNGEON_DATA` で変えられます。前の版(C#)の記録とは別で、引き継ぎはありません。

## 構成

| 場所 | 中身 |
|---|---|
| `core/` | 遊びのすべて。ルール・画面・絵・曲データ。`no_std`・整数のみ・外部ライブラリなし |
| `core/src/data.rs` | スライム・装備・魔法・ダンジョンなどの数値表。調整はまずここ |
| `desktop/` | 窓・キー・音・ファイルだけの薄い層(winit / softbuffer / cpal / gilrs) |
| `devtools/` | 自動プレイ・画面の書き出し・でたらめ操作の耐久試験 |
| `tools/` `art/` | 絵を作るPythonスクリプトと、その出力 |

```
cargo test --workspace --release                     # 検査
cargo run --release -p devtools -- sim 16            # 自動プレイで釣り合いを測る
cargo run --release -p devtools -- monkey 12         # でたらめ操作で落ちないか
cargo run --release -p devtools -- shot 出力先        # 全画面を画像(ppm)に
```

絵を作り直すとき(Python + numpy + pillow): `tools/` で `gen_pics.py` `gen_slimes.py` `gen_map.py` を実行し、最後に `pack.py`。

## ほかの機種へ移すとき

`core` に渡すものは「押されているキー」、受け取るものは「640x400・1画素1バイト(0〜15)の画面」「16色のパレット(各4bit)」「曲名・効果音名・保存データ」だけです。

- 毎秒60回 `Game::tick`、描く前に `Game::draw`、その後 `Game::take_out` を呼ぶ
- 画面はプレーン4枚に分ければPC-98などの16色画面にそのまま載る
- 曲はMML(`core/src/sound.rs`)。FM3声+αを想定。音のない機種では無視してよい
- 絵と文字は `core/assets/` に約1.7MB。メモリの少ない機種では必要な分だけ読む形への変更が要る

## 借りているもの

- 町・題名・墓・戦闘背景の絵: 前の版の `assets` を640x400・16色に変換
- 文字: 東雲フォント(パブリックドメイン。`art/font/` に原本と文書)
