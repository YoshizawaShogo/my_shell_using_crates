# 目的
純Rustかつ外部クレートを用いてシェルを自作する。

# 背景
シェルをカスタマイズするためにDSLを勉強するのが面倒。
かといって、シェルをカスタマイズなしで使用するのも面倒。
カスタマイズの必要がなく、便利なシェルが欲しい。
ただし、環境変数、alias、abbrは例外とする。

# ダウンロード

[Releases](https://github.com/YoshizawaShogo/my_shell_using_crates/releases) の
`my_shell_using_crates-<版>-x86_64-unknown-linux-musl.tar.gz` を使う。Linux（x86_64）向けで、
musl で静的リンクしているので、glibc の版に左右されずに古い Linux でも動く。実行ファイルは
GitHub Actions がこのリポジトリのソースから作っている。ダウンロードで実行権限が落ちないよう、
tar.gz にまとめて配っている。

ダウンロードしたものが同じファイルかは、Releases の `SHA256SUMS` を同じフォルダに置いて確かめる。

```sh
sha256sum -c SHA256SUMS
```

[GitHub CLI](https://cli.github.com/) があれば、このリポジトリで作られたものだという証明書も確かめられる。

```sh
gh attestation verify my_shell_using_crates-v0.1.0-x86_64-unknown-linux-musl.tar.gz --repo YoshizawaShogo/my_shell_using_crates
```

展開して、`PATH` の通った場所に置く。

```sh
tar xzf my_shell_using_crates-v0.1.0-x86_64-unknown-linux-musl.tar.gz
install -m 755 my_shell_using_crates-v0.1.0-x86_64-unknown-linux-musl/my_shell_using_crates ~/.local/bin/
```

新しい版を配るときは、`Cargo.toml` の `version` を上げてコミットし、同じ番号のタグ（`v0.1.0` など）を
push する。タグを push したときだけ、GitHub Actions が実行ファイルを作って Releases に置く
（[`.github/workflows/release.yml`](.github/workflows/release.yml)）。

# 使い方

```sh
cargo run --release
```

`Ctrl+D`（空行）または `exit` で終了する。

起動オプション: `--help`（使い方）、`--version`（バージョンとライセンス名）、
`--license`（このシェルと、組み込まれている依存クレートのライセンス全文）。

貼り付けはブラケットペーストで 1 つのブロックとして受け取るため、複数行を貼っても
途中の改行で即実行されない。2 行以上のときは中身を画面いっぱいまでプレビューして確認し
（`Run 5 pasted lines?  [Enter: run / Esc: cancel]`）、`Enter` で改行を保ったまま
1 つの bash スクリプトとして実行する（`Esc`/`Ctrl+C` で破棄）。`for` や `if` などの
複数行構文がそのまま動き、スクリプト中の `cd` も実行後のカレントに反映される。
複数行のコマンドは履歴に残さない。
1 行だけの貼り付けは確認なしで挿入するだけで、実行は自分で `Enter` を押す。

外部コマンドは先頭トークンの abbr/alias を展開したうえで、行をそのまま
`bash -c` に渡す。パイプ・リダイレクト・グロブ・`$VAR`・クォートはすべて
`bash` が解釈するため、`ls *.rs | grep main > out.txt` のような行も動作する。
`cd build && make` のように `cd` を他のコマンドとつないでもよく、bash の中で
変わったカレントは実行後にシェル本体へ持ち帰る。

# キーバインド

> 各機能の挙動・理由・例まで含む詳細版は [操作マニュアル（MANUAL.md）](MANUAL.md) を参照。

## カーソル移動
| キー | 動作 |
| --- | --- |
| `Ctrl+A` / `Home` | 行頭へ |
| `Ctrl+E` / `End` | 行末へ |
| `Ctrl+B` / `←` | 1 文字左へ |
| `Ctrl+F` / `→` | 1 文字右へ（行末ならゴースト補完を受け入れる） |
| `Ctrl+←` / `Ctrl+→` | 単語または `/` 単位で移動 |

## 編集
| キー | 動作 |
| --- | --- |
| `Backspace` / `Ctrl+H` | カーソル直前を削除 |
| `Delete` / `Ctrl+D` | カーソル位置を削除（空行での `Ctrl+D` は終了） |
| `Ctrl+W` | 単語または `/` 単位で直前を削除 |
| `Ctrl+U` | カーソルより前をすべて削除 |
| `Ctrl+K` | カーソル以降をすべて削除 |
| `Ctrl+L` | 画面をクリアして再描画 |
| `Alt+.` | 直前コマンドの最終引数を挿入 |
| `Ctrl+C` | 入力を破棄 |
| `Ctrl+Z`（外部コマンド実行中） | 実行中のジョブを停止して `fg`/`bg` で再開可能にする |

## 補完・履歴
| キー | 動作 |
| --- | --- |
| `Tab` | 補完（コマンド名 / パス / 環境変数 / `fg`・`bg` のジョブ）。prefix 一致を優先。複数候補はグリッドメニュー |
| `↑` | 履歴を 1 つ前へ |
| `Ctrl+N` / `↓` | 履歴を 1 つ後へ |
| `Ctrl+P` | `cd` で移動してきたディレクトリスタックから選択して挿入（入力が空なら `cd <PATH>`） |
| `Ctrl+R` | 全履歴をインクリメンタル検索 |
| `Ctrl+T` | カレント以下のファイルを検索して挿入（2 段階探索: 浅い階層優先。入力が空なら `cd` モード） |
| `Ctrl+G` | 自動記録したパス（MRU 順）から選択して挿入（入力が空なら `cd <PATH>` を補完） |
| `Ctrl+Y` | コピー用ピッカー: 自動記録したパスをファイルも含めて出し、`Enter` で絶対パスをクリップボードへコピー（入力行は変えない） |
| `→`（行末） | ゴースト補完（履歴ベースのインライン候補）を受け入れる |

ピッカー（`Ctrl+R`/`Ctrl+T`/`Ctrl+G`/`Ctrl+P`）の絞り込みはクエリを空白区切りのワード列として扱い、
各ワードを「連続部分一致・左→右の順序」で探す（大小無視）。例: `AAA CCC` は
`/work/AAAAA/BBBB/CCCC` に一致するが `CCC AAA` には一致しない。短いパスほど上位、
末尾（basename）にかかるマッチを加点し、同点は MRU（直近）順で並べる。

開いているピッカーの種別（`history`/`files`/`recent`/`dirstack`）はクエリ行の右端に
`件数` と並べて表示される。ピッカーを開いたまま `Ctrl+R`/`Ctrl+T`/`Ctrl+G`/`Ctrl+P` を押すと
クエリを引き継いでその種別へ切り替わり、同じキーをもう一度押すと閉じる。
`Ctrl+P` が切り替えに使われるため、ピッカー内の「上へ移動」は `↑` / `Ctrl+K`。
ピッカーの中で `Ctrl+Y` を押すと、選んでいる候補を挿入せずにコピーする（パスは絶対パスにする）。

# ビルトインコマンド

| コマンド | 説明 |
| --- | --- |
| `cd [DIR]` | ディレクトリ移動。引数なしで `$HOME`、`cd -` で `$OLDPWD`。ファイルを渡すとその親へ移動。移動元はスタックに積み、`Ctrl+P` で選んで戻れる。`cd x && make` のように他のコマンドとつなげると行ごと bash で実行し、終了後のカレントへ移動 |
| `groot` | 現在の git リポジトリ（worktree）のルートへ移動。リポジトリ外ならエラー |
| `rep N CMD` | `CMD` を `N` 回繰り返し実行。`CMD` は分割・展開せず毎回そのまま実行（クォート・パイプ・`$VAR` 可）。Ctrl+C で打ち切り |
| `copy [CMD]` | X11 のクリップボードへコピー。引数なしは `Ctrl+G` の先頭（直近に引数で使った実在パスの絶対パス）、`copy CMD` または `CMD \| copy` は `CMD` の出力を表示しつつ末尾の改行を除いてコピー（`copy readlink -f foo`、`echo hello \| copy`） |
| `abbr FROM TO` | 略語を定義（Space／実行時に展開、fish 風の視覚展開） |
| `alias FROM TO` | エイリアスを定義（実行時に先頭トークンを展開）。bash の書き方 `alias ll='ls -l'` も可。引数なし・`alias -p` は bash が一覧を表示 |
| `set VAR VAL` / `setenv VAR VAL` | 環境変数を設定。`set -e` など `set VAR VAL` の形でないものは bash の `set` として実行（`setenv` は他シェルの書き方をエラーにする） |
| `source-env FILE [SHELL]` | 別シェルで設定ファイルを source し、その環境変数を取り込む（シェルは拡張子・shebang から自動判別、明示も可） |
| `jobs` | 停止/バックグラウンドのジョブ一覧を表示 |
| `fg [ID/タグ]` / `bg [ID/タグ]` | ジョブを再開。ジョブが 1 つなら即確定、タグ指定で 1 件に絞れれば即確定、それ以外はピッカー |
| `refresh` | `~/.my_shell_paths` を掃除（実在しないパス・重複を除いて compact） |
| `exit [STATUS]` | シェルを終了（引数なしは直前コマンドの終了ステータスを引き継ぐ） |

abbr と alias の違い: `abbr` は入力した略語を Space や実行時にその場で展開して
見せる。`alias` は表示は変えず、実行時に先頭トークンだけ置き換える。

# 設定ファイル

| ファイル | 役割 |
| --- | --- |
| `~/.my_shell_rc` | 起動時に 1 行ずつ実行する設定ファイル（`#` 始まりはコメント） |
| `~/.my_shell_history` | コマンド履歴（タブ区切り `時刻\tcwd\tコマンド`、最大 10,000 件） |
| `~/.my_shell_paths` | コマンド引数から自動記録したパス一覧（MRU 順、`Ctrl+G` で参照） |

`~/.my_shell_rc` の例は [`example/.my_shell_rc`](example/.my_shell_rc) を参照。

プロンプトは環境変数 `MY_SHELL_PS1`（無ければ `PS1`）を bash の PS1 と同じ書式で設定すると変えられる。
git の状態は `$MY_SHELL_GIT` で参照できる。詳しくは [MANUAL](MANUAL.md#プロンプトのカスタマイズmy_shell_ps1--ps1) を参照。

# 展開

- `~` / `~/...`: ホームディレクトリ（ビルトイン引数で展開）
- `$VAR` / `${VAR}` / `$$` / `$?`: 環境変数・PID・直前の終了ステータス
  （外部コマンドでは `bash` 側が、ビルトイン引数では本体が展開する）
- `.` / `..` / `...` ...: 行全体がドット列なら、独自仕様で **ドット 1 個 = 1 段上** の `cd` に変換
  （`.` → `cd ..`、`..` → `cd ../..`、`...` → `cd ../../..`）。引数の中のドット列は変えない（bash と同じ）。

# 文書
[Rustdoc](https://yoshizawashogo.github.io/my_shell_using_crates/my_shell_using_crates/index.html)

# ライセンス

[MIT](LICENSE-MIT) または [Apache-2.0](LICENSE-APACHE) のどちらかを選べるデュアルライセンス
（`MIT OR Apache-2.0`）。

ビルド済みのバイナリを配っても受け取った人がライセンスを確認できるよう、`--license` で
このシェル自身のライセンス全文と、組み込まれている依存クレートのライセンス表記
（[`THIRD-PARTY-LICENSES.txt`](THIRD-PARTY-LICENSES.txt)）を表示する。

依存クレートのライセンス表記は [cargo-about](https://github.com/EmbarkStudios/cargo-about) で
生成している（設定は [`about.toml`](about.toml)、テンプレートは [`about.hbs`](about.hbs)）。
依存を更新したら再生成してコミットする。古いままだと pre-push フックと CI が失敗する。

```sh
cargo install cargo-about --locked --features cli   # コマンド本体は cli 機能を有効にしたときだけ入る
cargo about generate --offline --locked --fail -o THIRD-PARTY-LICENSES.txt about.hbs
```
