<p align="center">
  <a href="https://rustanything.ai/">
    <img src="assets/logo.png" width="140" height="140" alt="Rust Anything のカニ">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Rust への移植を、置き換え元のプログラムと照らし合わせて確認する。</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io のバージョン"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm のバージョン"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub のスター"></a>
<a href="#ライセンス"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT ライセンス"></a>
</p>

Rust Anything は、プログラムの動作を記録し、同じ入力を Rust 側で再生して、両者が食い違う箇所を示します。コーディングエージェントの有無にかかわらず、ローカルで実行できます。アカウントもテレメトリもありません。

<table>
<tr>
<td width="33%" valign="top">
<img src="assets/mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything</b><br>
無料のオープンソース CLI。オリジナルを記録し、Rust に対して再生し、結果を gate で判定します。<br>
<a href="#インストール">インストール</a>
</td>
<td width="33%" valign="top">
<img src="assets/pro-mark.svg" width="44" height="44" alt=""><br>
<b>Rust Anything Pro</b><br>
Rust に移行する価値はあるか？ 現実的な高速化の幅と各プランのトークンコスト、さらに 52 の移行スキル。<br>
<a href="https://rustanything.ai/pro">Pro を見る</a>
</td>
<td width="33%" valign="top">
<a href="https://github.com/erkamyaman/rustify"><img src="https://raw.githubusercontent.com/erkamyaman/rustify/main/assets/rustify.png" width="44" height="44" alt=""></a><br>
<b>Rustify</b><br>
Mac アプリ。プロジェクトを評価し、関数、CLI、HTTP サーバーを移植します。<br>
<a href="https://github.com/erkamyaman/rustify/releases/latest">Mac 版をダウンロード</a>
</td>
</tr>
</table>

[インストール](#インストール) · [Rust に移行する価値はある？](#rust-に移行する価値はある) · [試してみる](#試してみる) · [結果](#結果) · [言語](#言語) · [コマンド](#コマンド) · [プライバシー](#セキュリティとプライバシー) · [ドキュメント](https://rustanything.ai/) · [翻訳](translations.md)

## インストール

Cargo がインストールされた状態で、信頼できるプロジェクトの中で次のコマンドを 1 つずつ実行します。

```sh
cargo install rust-anything
rust-anything doctor
rust-anything analyze .
```

`doctor` はツールを確認します。不足がエージェントのセットアップだけなら、そのまま `analyze` を実行し、下の例を試せます。`analyze` は[候補を実行時の依存関係の順に並べ](how-it-works.md#reading-a-recommendation)、モデルを使わず、コードも変更せずにリスクを指摘します。

[npm、Homebrew、Scoop、Debian、Nix](install.md) · [コーディングエージェントを接続する](install.md#agents) · [ドキュメント](https://rustanything.ai/) · [エージェント向けリファレンス](https://rustanything.ai/llms.txt)

## Rust に移行する価値はある？

何かを移植する前に、実際の実行を 1 回計測します。`worth-it` はそれをプロファイルし、上限から答えます。上限とは、ある関数の処理時間がゼロになったときに実行全体が最大でどれだけ速くなるかです。

```sh
rust-anything worth-it . -- python3 bench.py
```

```text
# Is Rust worth it? Worth a closer look

Porting levenshtein (text.py:1) alone could make the whole run up to 9.34x faster,
at or above the 1.30x target. That is a ceiling: a real port lands below it.

- Best single function: levenshtein (text.py:1), 89% of the run including the calls
  it makes, ceiling 9.34x
- Rough agent cost per function: 0.3M to 3.9M tokens (middle 1.1M); 21 of 32
  recorded ports passed
```

プロジェクト自身のコードをすべて移植しても目標に届かない場合は、**オリジナルを使い続ける**と答えます。トークンコストは、私たちが記録した 32 件のエージェントによる移植をまとめたものです。[答えの出し方](https://rustanything.ai/docs/concepts/worth-it)

[Pro](https://rustanything.ai/pro#worth-it) は同じ計測を、記録済みの移植をもとに、現実的な高速化の幅と、各プランのトークンコストおよび合格率に変えます。送信されるのは参照、数値、公開パッケージ名だけで、関数名やファイル名はあなたのコンピューターから出ません。[Rustify](https://github.com/erkamyaman/rustify) は Assess ページで両方を行います。

ガイド（英語）：[Python](https://rustanything.ai/docs/migrate/python-to-rust) · [TypeScript](https://rustanything.ai/docs/migrate/typescript-to-rust) · [Go](https://rustanything.ai/docs/migrate/go-to-rust) · [段階的な書き換え](https://rustanything.ai/docs/migrate/incremental-rewrite) · [コストと高速化](https://rustanything.ai/docs/migrate/cost-and-speedup) · [PyO3、napi-rs、Hurl などとの比較](https://rustanything.ai/docs/compare/overview)

## 試してみる

### 答えを丸暗記した移植はすり抜けられるか？

Node.js 22.6+、Rust、Cargo、rustfmt、Clippy があれば、この組み込みの実験を実行できます。一時的なプロジェクトが作られます。

```sh
rust-anything selftest --lang ts --only hard-coded-table --only good-port
```

v6.1.0 での実行では、最初の移植が**記録された 35 個の値**をソースにコピーしていました。gate はそれを見抜きました。正しい移植は合格しました。[テストを確認する](../tests/selftest.rs)。

### 自分の移植の間違いを見つける

TypeScript の関数が、文字列に `@` が含まれるかを確認します。最初の Rust 移植は `starts_with` を使っています。コンパイルは通り、`"plain"` を正しく拒否しますが、`"a@b"` を見落とします。

```text
comparison: exact
1/2 cases match
- hasAt("a@b"): expected {"ok":true}, got {"ok":false}
  at return $ (value): expected true, got false
  from inputs (inputs.jsonl:1)
```

1 行を変更して、**同じ記録**を再生します。

```diff
-    Ok(text.starts_with('@'))
+    Ok(text.contains('@'))
```

```text
2/2 cases match
pass  held-out    50 fresh and 50 perturbed inputs match the original
Gate passed.
```

エージェントなしで[この例を最初から実行する](examples/first-port.md)こともできます。上の抜粋は、記録された 2 つの呼び出しと、1 回の gate 実行で行われた 100 件の追加比較を示しています。

**合格の意味。** `diff` は、選んだルールのもとで移植を記録と比較します。`gate` の合格は、移植が振る舞い、ビルド品質、テストについて設定されたチェックを通ったことを意味します。対応している場合、`gate` は新しい入力も試します。レポートで[許容した差分、既知の失敗、スキップした入力](how-it-works.md#what-loosens-a-verdict)を確認してください。合格した場合は、記録したどの呼び出しも到達しなかったエラーパスなど、これらのテストで確認できなかったことが最初の行に表示されます。テストしていない入力では、まだ違う振る舞いをする可能性があります。

`rust-anything coverage rust/check-rs` で[記録が見逃したものを確認できます](verification-confidence.md)。証拠を見直すには `rust-anything confidence rust/check-rs` を実行します。

自分のプロジェクトでは、`rust-anything setup` がエージェントを接続します。たとえば `node bench.mjs` でベンチマークしているなら、`rust-anything go -- node bench.mjs` がそのワークロードをプロファイルし、移植タスクを用意します。`--` の前に `--agent codex` を付けると[ワークフロー全体を実行](how-it-works.md#the-loop)し、対応するプロジェクトでは呼び出し元を Rust に切り替えることもできます。

## どこから始めればいい？

| あなたの疑問 | 最初の一歩 |
| --- | --- |
| 自分のプロジェクトで Rust に移行する価値はある？ | `rust-anything worth-it . -- <your workload>` を実行します。実際の実行を 1 回計測し、オリジナルを使い続けるべき場合はそう答えます。 |
| どのモジュールを最初に移すべき？ | `rust-anything analyze .` の[移行プランを読みます](how-it-works.md#reading-a-recommendation)。 |
| Rust を書く前に始められる？ | [ローカルの HTTP トラフィックをキャプチャします](#アプリ全体)。リクエストとレスポンスの全文を保存するのは合成データの場合だけにしてください。 |
| 両方のサーバーが 200 を返した。レスポンスは変わった？ | [タイトルの変更で再生が失敗する様子を見て](https://rustanything.ai/verify#replay)、[同じチェックを実行します](../demo/real-world/json-server-rs/README.md#check-the-verifier)。 |
| まだどれだけオリジナルで動いている？ | 削除する前に[一致とフォールバックを比較します](#結果)。 |
| Rust でタイトなループは速くなる？ | [言語の境界をまたぐコストを計測します](examples/three-rs/README.md#at-what-size-did-batching-pay-off)。 |

## なぜ必要か

上の 2 つの呼び出しは、TypeScript 関数のすべての行を実行しました。`"a@b"` を `"@ab"` に置き換えると、間違った移植は同じ行カバレッジのまま両方のケースに合格します。移行で難しいのは、**どの振る舞いを変えてはいけないか**を決め、変化を捉えられる入力を選ぶことです。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works/ja-dark.svg">
    <img src="assets/how-it-works/ja-light.svg" width="880" alt="プロジェクトを分析し、オリジナルを記録し、ユニットを移植して、結果を確認する">
  </picture>
</p>

## 結果

Rust のフロントドアは、リクエストをオリジナルのプログラムに戻すことがあります。そのリクエストでも記録とは一致し得ます。**Rust のみ**は、そのフォールバックなしで完了した実行を数えます。

| プロジェクト | 記録との一致 | Rust のみ | オリジナルへのフォールバック |
| --- | ---: | ---: | ---: |
| [Prettier](real-world.md#prettier) | 17,224 / 17,224 | 15,861 (92.1%) | 1,363 (7.9%) |
| [ESLint](real-world.md#eslint) | 10,585 / 10,585 | 10,204 (96.4%) | 381 (3.6%) |
| [json-server](real-world.md#json-server) | 514 / 514 | 514 (100%) | 0 (0%) |

Prettier はバイト単位で同一の出力を生成しました。ESLint は stdout、stderr、終了コードが一致しました。最終的な json-server のバイナリは、記録された 514 件の HTTP リクエストすべてを Node なしで処理しました。

投稿のタイトルを変えても 200 が返りましたが、再生は本文の 4 行目 17 列目を指摘しました。[失敗した再生と復旧を見る](https://rustanything.ai/verify#replay)。

**速度はワークロード次第です。** Prettier の CLI は、リポジトリの 59 ファイルで 3.63 秒に対して 0.20 秒でした（**18×**）。その改善の大半は Node の起動を避けたことによるものです。2,360 ファイルを対象にした別のウォームアップ済みベンチマークでは、ファイルあたりの高速化の中央値は約 **7×** でした。50 接続で、json-server は 1 回の実行で毎秒 19,700 件に対して 115,000 件の `GET /posts` リクエストを処理しました。

| ライブラリ | 一致 / 記録 | 実行で分かったこと |
| --- | ---: | --- |
| [ffmpeg libavutil](real-world.md#ffmpeg) | 225,980 / 226,447 | 残りの 467 件の呼び出しは C の未定義動作を含んでいました。ドライバーはそれらをスキップし、合格数に含めました。 |
| [Fuse.js](real-world.md#fusejs) | 3,414 / 3,414 | 50,000 個の文字列に対するあいまい検索は、全コアで **32×**、1 コアで 5.3× 速くなりました。 |
| [vercel/ms](real-world.md#vercelms) | 975 / 975 | 100,000 個の文字列をまとめて解析すると、全コアで **18×**、最初の転送を含めると 3.4× 速くなりました。 |
| [Three-rs math](case-studies.md#three-rs)、[Thomas O’Neill](https://github.com/oneilltomhq) による | 4,812 / 4,812 | 1 台の Apple M4 で、独自の Rust バインディングが JS に勝ったのは、1 呼び出しあたり曲線 1 本で 15 組中 0 組、20 本で 2 組、50 本で 14 組でした。[全 150 組](../website/content/three-rs-sweeps.json) |
| [Maskito](real-world.md#maskito) | 16,256 / 16,256 | さらに 964 件の held-out 入力も一致しました。数値マスクは 1 呼び出しあたり **7.6×** 速くなりました。電話番号パターン（0.52×）と `parseDate`（0.72×）は JavaScript より遅くなりました。 |

`bench` で言語の境界をまたぐコストを計測します。小さな関数では、1 回の呼び出しの速さよりも呼び出しのバッチ化のほうが効くことがあります。[実行の全記録、コマンド、制限](real-world.md)

## 仕組み

1 つのユニットに対して、`bridge` が Rust クレートとそのバインディングを作ります。オリジナルに対して `record` を実行し、`src/port.rs` を実装してから、`build`、`diff`、`gate` を実行します。`bench` で呼び出し元に実際の効果があるかを確認します。[コマンドを順番に見る](how-it-works.md#the-loop)。

<details>
<summary>移行チェックリスト</summary>

1. **まずオリジナルを記録する。** 統合テスト、ゴールデンファイル、または実際のリクエストを匿名化した例から始めます。対応している場合は `record --from-tests` を使います。失敗や[観測可能な副作用](how-it-works.md#what-a-call-is-compared-on)も含めます。
2. **一度に 1 切れずつ移す。** 個別にロールバックできるモジュールとそのエンドポイントを選びます。両方のバージョンを動かし続けます。対応している場合、オリジナルが応答している間に `shadow` が呼び出しを比較します。
3. **インターフェースを明示する。** 言語バインディング、C ABI、または共有のリクエストとレスポンスのスキーマを使います。[`contract`](how-it-works.md#check-one-boundary-in-two-jobs) でオリジナルの記録を検証し、ビルドした Rust バインディングで同じケースを再生します。
4. **繰り返しの編集を自動化する。** シンボル名の変更のような繰り返しの変更は、決定的なスクリプトを一度レビューし、フィクスチャでテストし、その出力を CI で再生します。[プロジェクトのルール](how-it-works.md#port-rules)はエージェントを導きます。振る舞いを強制するのはテストです。
5. **AI を使う場面を選ぶ。** バインディングはジェネレーターに任せます。役に立つなら、慣れないコードの下書きやエッジケースの提案をエージェントに頼みます。移植を書くことも、すべてのチェックを実行することも、モデルなしでできます。
6. **展開の前にレビューする。** 生成されたコード、説明のつかない差分、提案された例外は人がレビューします。サービスなら[ロールバックをテスト](rollout.md#exercise-the-kill-switch-before-anything-moves)してから、プロキシでトラフィックのごく一部を Rust に送り、結果を比較します。
7. **廃止日を決める。** 担当者を決め、古い経路を削除するのに必要な証拠について合意します。切り替えの前に、実際のトラフィックを確認し、残っているフォールバックを解消し、ロールバック計画を確認します。

**既存の移植をアップグレードしますか？** 前回の gate が `known-diffs.jsonl` のエントリ数だけを保存していた場合は、それらのエントリを一度見直してください。引き続き許容するなら、表示される `--accept-known-diffs N` を付けて `gate` を再実行します。レビュー済みの例外を置き換えると、件数が同じでも新たなレビューが必要になりました。

</details>

### アプリ全体

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/how-it-works-app-dark.svg">
    <img src="assets/how-it-works-app-light.svg" width="880" alt="実際のリクエストを記録し、ユニットを Rust に移し、オリジナルを削除する前に残っているフォールバックを確認する">
  </picture>
</p>

**オリジナルのサーバーしかない？** Rust を書く前に[ローカルの HTTP トラフィックをキャプチャします](whole-apps.md#capture-http-traffic-from-one-server)。これはタイミング、ステータスコード、本文のサイズを記録します。再生用にリクエストとレスポンスを平文で保存する `--save-cases` は、合成テストデータの場合だけ付けてください。

```sh
rust-anything app capture --upstream 127.0.0.1:3000 --listen 8080 --out trace-01
# After stopping capture, inspect the trace offline.
rust-anything app inspect trace-01 --status 404
```

CLI やサーバーでは、`app record` が実際のやり取りを記録します。[Webhook、メール、データベースの変更](whole-apps.md#side-effects-email-webhooks-and-databases)など、気にかける副作用も含めます。`app front-door` は一部のリクエストを Rust に処理させ、残りを転送します。各ルートを移行しながら、`app replay` で一致とフォールバックの両方を追跡します。

`rust-anything obligations . --check` を実行して抜けを見つけ、提案された免除を見直します。再生がフォールバックゼロで合格し、各ユニットが gate に合格したら、`app lift` で独立した Rust アプリを作れます。[アプリ全体のガイド](whole-apps.md) · [展開とロールバック](rollout.md) · [検証の限界](how-it-works.md#what-it-cant-catch)

## ケーススタディ

- **[Three-rs](case-studies.md#three-rs)**: ライトが 2 倍の速さで動いていた Three.js の Rust 移植。4 つの CPU ワークロードを再生して一致しました。仕込んだ近道は 4,308 件のチェックを通りましたが、504 件の新しい入力で見つかりました。
- **[Anthropic のやり方](case-studies.md#how-anthropic-did-it)**: モデルを 1 回実行し、その出力を両方のバージョンに再生します。Messages API を Rust に移したあと、リクエストあたりの CPU が約 70% 減りました。
- **[Shopify のやり方](case-studies.md#how-shopify-did-it)**: Storefront Renderer を、保存した例ですべての変更を判定しながら、約 90 日で Ruby から Rust へ。CPU は半分、応答時間の中央値も半分になりました。

## 言語

| 言語 | 状態 | 確認対象 |
| --- | --- | --- |
| TypeScript/JavaScript | 検証済み | ESLint, Prettier, json-server, Fuse.js, vercel/ms, Maskito |
| Python | 検証済み | CPython の `colorsys`（2,400/2,400 ケース） |
| Go | 検証済み | Go の `path`（2,642/2,642） |
| Ruby | 検証済み | Ruby 3.3 の `shellwords`（1,617/1,617） |
| Java | 検証済み | ファサード越しの JDK 21（4,492/4,492） |
| C | 検証済み | ffmpeg の libavutil、glibc |
| C# | 検証済み | Google.Protobuf (2,941/2,941) |
| PHP | 検証済み | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | テスト済み | このリポジトリのフィクスチャ。Android は 1 台のテレビで 291 ケース中 279 ケースが一致、12 ケースは未調査 |
| PowerShell | テスト済み | このリポジトリのフィクスチャ |
| Swift | テスト済み | このリポジトリのフィクスチャ |

**検証済み** は、他の人が書いた実際のコードでエンドツーエンドに移植したことを意味します。**テスト済み** は、このリポジトリのフィクスチャに対するテストでカバーされていることを意味します。日付と確認方法を含むすべての実行: [STATUS.md](STATUS.md)。

## コマンド

<details>
<summary>コマンドリファレンスを表示</summary>

| コマンド | 内容 |
| --- | --- |
| `rust-anything go -- <workload>` | ワークロードをプロファイルし、移植を準備する。`--agent` を付けると、エージェントに検証とベンチマークまで実行させる。 |
| `rust-anything worth-it <repo> -- <workload>` | 移植する価値はあるか？ 計測した上限、移植に最適な関数、おおよそのトークンコスト（`--target 1.5`） |
| `rust-anything projects <folder>` | フォルダー内のプロジェクトを一覧表示：言語、移植できそうなユニットの数、保存済みの `worth-it` の結果（`--results`）。読み取るだけで、プロジェクトのコードは実行しません |
| `rust-anything analyze <repo>` | 優先順位付きの移行プラン: ユニット、準備状況、リスク、依存関係 |
| `rust-anything profile <repo> -- <workload>` | 実際のワークロードで何がホットか、何を移植またはバッチ化するか |
| `rust-anything bridge <repo> <unit>` | 1 つのユニット用のバインディング付き Rust クレート、スタブは `src/port.rs` |
| `rust-anything record <crate>` | オリジナルが返す値、投げる例外、出力する内容を記録（`--inputs`、`--from-tests`、`--pin-clock`） |
| `rust-anything explore <crate>` | クラスが到達するすべての状態を、それぞれ最短の呼び出し列で示す（`--dot` でグラフを描く） |
| `rust-anything diff <crate>` | 移植を記録と比較し、差分を表示 |
| `rust-anything bench <crate> --batch-sweep <function>` | 生成された JS/TS N-API バッチについて、JS に対して持続的に勝てる、テストした中で最小のサイズを見つける。[方法と制限](https://rustanything.ai/docs/concepts/bench#find-a-batch-size) |
| `rust-anything bench <crate>` | 記録したケースでオリジナルと Rust の時間を計測、ブリッジ込み。ロードアベレージと Node のバージョンを示し、どちらかがおかしいと警告する |
| `rust-anything fuzz <crate>` | 新しい入力を両側に通す: 記録でカバーできなかった部分 |
| `rust-anything gate <crate>` | 記録、振る舞い、ビルド、テスト、レビューの判断を確認 |
| `rust-anything selftest` | 一時フォルダーに誤った移植を置き、`diff` と `gate` がそれぞれを拒否することを確認する |
| `rust-anything enable` / `disable <crate>` | 呼び出し元を Rust に切り替える、または戻す |
| `rust-anything report <crate>` | `REPORT.md` とプルリクエスト用のカード |
| `rust-anything contract` | [オリジナルの記録とビルドしたブリッジ](how-it-works.md#check-one-boundary-in-two-jobs)を個別に確認 |
| `rust-anything app inspect` | [オフラインの HTTP トレース](whole-apps.md#inspect-a-capture-offline)をステータス、メソッド、レイテンシーで絞り込む |
| `rust-anything app shadow-replay` | [記録した依存先への呼び出しを順に再生](shadow-replay.md)し、最初の不一致を特定する。 |
| `rust-anything app client-check` | 7 つのオフラインのテストプランに対して[クライアントの振る舞いを確認](shadow-replay.md#check-a-client-port)する。 |
| `rust-anything app shadow` | オリジナルが応答している間に、[1 つのルートの読み取りリクエストを N 件ごとに](whole-apps.md#shadow-live-traffic)比較 |
| `rust-anything app capture` | ローカルサーバー 1 台をトレースし、必要なら再生用に HTTP ケースを保存 |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | CLI やサーバー全体を移植 |
| `rust-anything app handoff <repo> --build <binary>` | 元のコードと移植版が互いのファイルを読めるかを確認。公開前とロールバックのため（CLI） |
| `rust-anything obligations <repo>` | オリジナルが提供するもの。`--check` では、まだ `app lift` を止めているもの |
| `rust-anything result <id>` | 大きすぎて丸ごと返せない結果の一部を読む（`--detail summary` または `auto` が保存）。JSON pointer、`--match`、ページ単位で |
| `rust-anything rules <repo> --add "<rule>"` | あなたが直した振る舞い、以降のすべての移植で保持 |
| `rust-anything map <repo>` | すべてのユニット、そのクレート、ケース、最後の diff |
| `rust-anything drift <crate>` | 記録したすべての入力を元のコードにもう一度尋ね、変わった答えを表示：以前の答え、新しい答え、移植版がどちらを返すか |
| `rust-anything cases <crate>` | 関数ごと: ケース数、例外を投げた割合、多いエラー。`--stats` は引数と結果ごとの値の種類を追加し、`--minimize` は何も新しく加えないケースを一覧にする |
| `rust-anything log <repo>` | すべての有効化と無効化、wire、lift、gate の結果を `rust/audit.jsonl` から表示 |
| `rust-anything setup` / `doctor` / `mcp` | エージェント向けインストール、ランタイム確認、MCP サーバー |

</details>

## セキュリティとプライバシー

記録はオリジナルの実際のコードを実行します。コピーで作業し、サーバーはテスト用データベースに向けてください。
`record --sandbox` と `app record --sandbox` は、ネットワークなし、リポジトリは読み取り専用、CPU の制限付きで実行します
（macOS では sandbox-exec、Linux では bubblewrap。`doctor` がその有無を確認します）。macOS には
メモリ制限がなく、Linux の経路はまだ実行されていません（[STATUS](STATUS.md) を参照）。

rust-anything はあなたのマシン上で動きます。CLI、そのローカル MCP サーバー、同梱のスキルは、あなたのコード、記録、結果をどこにも送らず、テレメトリを収集せず、アカウントも不要です。ネットワークに出るのは、あなたやエージェントが実行するものだけです。つまり Cargo、オリジナルが必要とするパッケージマネージャー、そして `gate` が `cargo deny` や `cargo audit` を実行するときの RustSec データベースです。詳細: [プライバシー](privacy.md)。

## コンサルティング

コードベースを Rust に移行しますか？ Rust 移行のコンサルティングを行っています: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## スポンサー

<p align="center">
  Türkiye 🇹🇷 で <a href="https://github.com/erkamyaman">erKam Yaman</a> が制作<br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything は無料のオープンソースです。お仕事の役に立っているなら、スポンサーが開発を支えます。
</p>

<p align="center"><sub>あなたの安全が最優先です。スポンサーが得るのは、ここに載るロゴとリンク、そして SNS での紹介です。有料の推薦も、第三者の AI API 再販業者向けのセットアップガイドもありません。ですから、ここにあるものがあなたのコード、キー、データを、あなたが選んでいない場所へ導くことはありません。</sub></p>

<p align="center"><sub><b>Rust Anything のコインやトークンは存在しません。</b>それを勧めたり販売したりする人はこのプロジェクトとも私とも無関係です。この名前を使った怪しいものは信用しないでください。</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/company-dark.svg">
      <img src="assets/sponsors/company-light.svg" width="800" alt="企業スポンサー: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/hydralabs-dark.svg">
      <img src="assets/sponsors/hydralabs-light.svg" width="800" alt="企業スポンサー: HydraLabs">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://contextmode.ai">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/partner-dark.svg">
      <img src="assets/sponsors/partner-light.svg" width="800" alt="Partner: Context Mode">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.atakdomain.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/domain-dark.svg">
      <img src="assets/sponsors/domain-light.svg" width="800" alt="Domain sponsor: Atak Domain">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/sponsors/sponsors-dark.svg">
      <img src="assets/sponsors/sponsors-light.svg" width="800" alt="スポンサー: Santosh Yadav、Hakan Soytürk、Ali Yilmaz、Ashley Hunter、Fatih Uzuntaş、bugrcvi、starwish.ing、omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/%E3%82%B9%E3%83%9D%E3%83%B3%E3%82%B5%E3%83%BC%E3%81%AB%E3%81%AA%E3%82%8B-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="スポンサーになる"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">企業としてのスポンサー、またはその他のご用件は？ <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## ライセンス

[MIT](../LICENSE-MIT) のもとでライセンスされています。© [Erkam Yaman](https://github.com/erkamyaman)。あなたのリポジトリ内の移植版および生成コードはあなたのものです。

明示的に別段の定めをしない限り、rust-anything に含める目的であなたが意図的に提出したコントリビューションは、追加の条件なしに MIT のもとでライセンスされます。

## コミュニティ

### 参加する

<p>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="Trendshift の Rust 日間ランキング" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="Trendshift の Rust 週間ランキング" width="250" height="55"/></a>
</p>

質問やアイデアは [Discord](https://discord.gg/FXhUEA8eBR) へ。バグや要望は [issues](https://github.com/erkamyaman/rust-anything/issues) へ。

すべてのコントリビューターに、自分の言語のバッジとシェア用カードが用意されます: [自分のものを探す](https://github.com/erkamyaman/rust-anything/discussions/1508)。

### 暗号資産トークンはありません

Rust Anything にはコインもトークンもなく、今後も作りません。このプロジェクト名や私の名前を使ったトークンは私たちのものではなく、このプロジェクトのためにお金を受け取ることもなく、支持もしていません。購入しないでください。
