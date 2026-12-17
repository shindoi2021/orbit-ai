# Orbit AI

**四人打ちのリーチ麻雀で、局面から次の一手を選び、その理由を日本語で説明するAIです。** 麻雀ゲーム「RIICHI ORBIT」の対戦・助言機能を、ほかのゲームや分析ツールに組み込めるように切り出しました。

- **ゲームの対戦CPU** — ゲーム側が提示した合法手から、打牌・鳴き・リーチ・和了・見送りなどを選びます。強さは6段階です。
- **「何切る？」の練習・解説** — 同じ手牌で河や点差を変え、推奨打牌、向聴数、受け入れ枚数を比較できます。[河の一枚で選択が変わる例](#東一局親の7巡目どの待ちを残しますか)を掲載しています。
- **牌譜の振り返り** — 判断時点の局面を再現して渡すと、実際の打牌とAIの候補を比較でき、他家の聴牌をどう読んだかも確認できます。

Rustでビルドした後は端末内で動作します。モデルのダウンロード、APIキー、GPU、推論用サーバーは不要です。ソースは[Apache-2.0](LICENSE)で提供しています。

## 自分のアプリで使うには？

**PythonやNode.jsから打牌を試すなら簡易CLI、対局中の鳴きやリーチまで扱うならRust API** を使います。どちらも `choose` で一手を選び、`analyze` でLevel 6の推奨手・候補別の評価・日本語の解説を取得できます。

| 入力・機能 | [簡易CLI](docs/CLI.md) | [Rust API](docs/RUST.md) |
| --- | --- | --- |
| 呼び出し方 | 標準入出力で1行ずつJSONを送受信 | Rustの関数に局面と合法手を渡す |
| 自分の手牌 | 14枚、最後がツモ牌 | 打牌時や他家の打牌への応答時の手牌 |
| 全員の河・点数、自席・親、場風・局番号 | 指定可 | 指定可 |
| ドラ表示牌 | 1枚まで | 複数枚に対応 |
| 本場・供託、各席の副露・リーチ状況 | 指定不可 | 指定可 |
| 手出し・ツモ切り、全員の行動順 | 指定不可 | 公開イベント履歴を使った読みが可能 |
| 選べる行動 | 全員門前・リーチなしでの打牌のみ | ゲーム側が許可した打牌・鳴き・リーチ・和了・見送りなど |

簡易CLIは手牌だけでも動きます。ほかの項目を省くと、東一局の親、全員25,000点、河は空、ドラ表示牌は未指定として評価します。**PythonやNode.jsから簡易CLIに副露やリーチを含む実戦局面を送ることはできません。** その用途では、Rust APIを呼び出す処理をアプリ側に用意してください。

Orbit AIが担当するのは一手ごとの判断です。配牌やツモ、合法手の判定、点数精算、牌譜からの局面復元は呼び出し側で行います。他家の手牌や未来のツモは伏せてください。三人麻雀には対応していません。

## 東一局、親の7巡目。どの待ちを残しますか？

全員25,000点、まだ誰も鳴いておらず、リーチも入っていません。七索をツモったところです。三索を切っても、七索を切っても聴牌します。下家の河の最後の一枚に注目してください。

![東一局、親の7巡目。二三四萬、三四赤五筒、三三四五五六七索に七索をツモ。下家の直近の打牌は三索、ドラ表示牌は八萬](docs/images/seventh-turn.png)

<details>
<summary>Orbit AIの選択と、河の一枚を変えた場合の結果を見る</summary>

**Level 6は三索切りを選びました。** 二つの候補で、待ち牌が何枚見えているかを比べてみます。

| 打牌 | 待ち | 手や河に見えていない枚数 |
| :---: | :---: | --- |
| <img src="docs/images/3s.png" width="36" alt="三索"> | <img src="docs/images/4s.png" width="36" alt="四索"> <img src="docs/images/7s.png" width="36" alt="七索"> | 四索3枚 ＋ 七索2枚 ＝ **5枚** |
| <img src="docs/images/7s.png" width="36" alt="七索"> | <img src="docs/images/3s.png" width="36" alt="三索"> <img src="docs/images/6s.png" width="36" alt="六索"> | 三索1枚 ＋ 六索3枚 ＝ **4枚** |

三索は自分が2枚持ち、下家も1枚切っています。では、下家の最後の捨て牌だけが七索だったらどうでしょうか。今度は三索切りで4枚、七索切りで5枚となり、**AIの選択も七索切りに変わります**。この枚数には他家の手牌や王牌にある牌も含まれ得ます。

[両方の局面を試す](docs/CLI.md#候補を比較する)

</details>

## 最初の一手を試す

Rust 2024に対応したRustとCargoを用意し、このリポジトリのルートで実行します。初回は依存パッケージの取得とコンパイルに時間がかかります。

```sh
head -n 1 examples/hands.jsonl | cargo run --release --locked
```

[入力ファイル](examples/hands.jsonl)の1行目には、上の図の手牌・河・点数・ドラ表示牌とLevel 6の指定が入っています。0.1.2での出力は次のとおりです。

```json
{"action":{"action_type":"Discard","actor":0,"consume_tiles":[],"tile":80},"tile":"3s"}
```

外側の `tile`（3s）は三索、内側の `action.tile`（80）は同じ三索を1枚ずつ区別する番号です。[CLIガイド](docs/CLI.md)では同じ局面の分析結果と入力の書き方を紹介しています。

### Python・Node.jsから同じ局面を試す

先にリポジトリのルートで `cargo build --release --locked` を実行します。以下はmacOS・Linuxで標準のビルド先を使う例です。どちらもサンプルの1行目を送り、推奨打牌の `3s` を表示します。

<details>
<summary>Python 3</summary>

```python
import json
import subprocess

with open("examples/hands.jsonl", encoding="utf-8") as f:
    request = f.readline()
result = subprocess.run(
    ["./target/release/orbit-ai"], input=request,
    capture_output=True, text=True, check=True,
)
reply = json.loads(result.stdout)
if "error" in reply:
    raise ValueError(reply["error"])
print(reply["tile"])
```

</details>

<details>
<summary>Node.js（.mjs）</summary>

```js
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";

const [request] = readFileSync("examples/hands.jsonl", "utf8").split("\n");
const reply = JSON.parse(execFileSync("./target/release/orbit-ai", {
  input: request + "\n", encoding: "utf8"
}));
if (reply.error) throw new Error(reply.error);
console.log(reply.tile);
```

</details>

複数の局面を続けて分析するときは、同じプロセスに1行ずつ送れます。各行に必要な局面をすべて含めてください。前の行の河や点数は引き継ぎません。

## 判断の仕組みと検証結果

手牌の形や局面に応じたルール、自己対戦から集計した統計値、先の展開のシミュレーションを組み合わせて判断します。[レベルごとの違いとMortalとの対戦結果](docs/DECISIONS.md) · [相手の聴牌や打ち筋をどう読むか](OPPONENT_READING.md)

## バージョンとライセンス

0.1.2はソースから利用するプレビュー版です。Cargoレジストリへの公開は無効にしています。RIICHI ORBIT本体の更新とは独立しています。

Orbit AIのコードは[Apache License 2.0](LICENSE)で提供します。再配布時は[第三者の権利表示](THIRD_PARTY_NOTICES.md)とvendor内のライセンスも確認してください。統計の生成条件やMortalを使った過去の検証については[データと実装の由来](PROVENANCE.md)を参照してください。
