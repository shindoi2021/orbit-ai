# 14枚の手牌で打牌を試す

[Orbit AI](../README.md)のコマンドライン版は、全員が門前で誰もリーチしていない局面を扱います。候補は手牌14枚からの打牌だけです。実戦の鳴き、和了、槓、立直宣言への対応には[Rust API](RUST.md)を使います。

## まとめて実行する

```sh
cargo run --release --locked < examples/hands.jsonl
```

[サンプル](../examples/hands.jsonl)の1行目はLevel 6の打牌選択（choose）、2行目は同じ局面の分析（analyze）です。

常駐させる場合は `cargo build --release --locked` の後、標準の出力先なら `./target/release/orbit-ai` を起動します。UTF-8のJSONを1行送るたびに標準出力へJSONが1行返ります。各行は独立し、前の行の手牌や河を引き継ぎません。

## 候補を比較する

東一局の親で、五索を引きました。二索を切って両面に受けるか、五索を切って三色同順を狙うかを比べます。

![東一局、親の7巡目。二三四萬・六七八萬・二三四筒・六六筒・二四索に五索をツモ。下家の河に三索が1枚。ドラ表示牌は八萬。](images/seventh-turn.png)

**Level 6の選択は五索切り。** 三索だけを待つ形です。二索を切れば三索と六索で和了できるのに、なぜ待ちを狭めるのでしょうか。

| 打牌 | 待ち | 見えていない待ち牌 | 3巡以内の和了 | 局内の和了 | 和了時の打点 |
| --- | --- | ---: | ---: | ---: | ---: |
| <img src="images/2s.png" width="33" alt="二索"> 二索 | <img src="images/3s.png" width="33" alt="三索"> <img src="images/6s.png" width="33" alt="六索"> 両面 | 7枚 | 33% | 66% | 約6,500点 |
| <img src="images/5s.png" width="33" alt="五索"> **五索** | <img src="images/3s.png" width="33" alt="三索"> カンチャン | 3枚 | 18% | 43% | **約12,000点** |

**二索切りの利点は和了しやすさです。** 四五索を残すと、三索でも六索でも両面で平和が付きます。下家が三索を1枚切っているので、見えていない待ち牌は三索3枚と六索4枚です。

**五索切りの利点は、和了すれば必ず三色同順が付くことです。** 萬子と筒子にはすでに二三四があります。二四索に三索が入ると、索子にも二三四が完成します。平和は付きませんが、タンヤオに門前の三色同順が加わります。この局面では、AIは和了率を落としても、親で高打点を狙える形を選びました。

### AIが返した日本語の解説

> 上がりやすさは3巡以内18%・局終了まで43%（ロン24%／ツモ19%）、和了時の期待打点は約12000点です。
>
> 速度・打点・放銃・横移動・流局を別々の足し算で決めず、半荘終了時の着順価値へそろえて比較しています。

上の引用は `analyze` の出力です。表の確率と打点は候補ごとの推定値で、実測の勝率や確定した得点ではありません。三色と平和の説明は、候補の違いを手牌から読み解いた補足です。最終判断には半荘の着順も考慮するため、和了率と打点の掛け算だけでは再現できません。

### JSONで局面を入力する

下のJSONはこの練習問題の分析入力です。`rivers` は自席が0のこの例では、自分、下家、対面、上家の順です。各席の最新の打牌は右端にあります。

```json
{"op":"analyze","position":{"hand":["2m","3m","4m","6m","7m","8m","2p","3p","4p","6p","6p","2s","4s","5s"],"player":0,"dealer":0,"roundWind":0,"handIndex":0,"scores":[25000,25000,25000,25000],"doraIndicator":"8m","rivers":[["9m","N","1s","8p","2p","1m"],["1p","W","9s","2m","8p","3s"],["N","9p","1m","C","8s","6p"],["1s","W","9m","7p","4p","5m"]]}}
```

`choose` の出力は次のとおりです。

```json
{"action":{"action_type":"Discard","actor":0,"consume_tiles":[],"tile":89},"tile":"5s"}
```

外側の `tile`（5s）は五索、内側の `action.tile`（89）は同じ五索を1枚ずつ区別する番号です。

`analyze` の結果は次の順に確認できます。

1. 選ばれた候補は `candidates` 内で `action` が一致する行です。
2. 二索（ID 76）と五索（ID 89）の候補はいずれも `shantenAfter` が0で聴牌です。`effectiveTiles` はそれぞれ7枚と3枚。自分から見えていない待ち牌の数で、他家の手牌や王牌も含み得ます。
3. 候補の `summary` を比較すると、二索切りは局内和了66%・和了時約6,500点、五索切りは43%・約12,000点です。推奨手の説明は `explanation.handReasons`、比較の考え方は `explanation.policyReasons` で読めます。

- 実際の選択は `action`、表示用の牌名は `tile` に入ります。`candidates` は合法手の入力順で、同じ牌種も1枚ずつ並びます。先頭が推奨手とは限りません。
- `summary` は候補の要約です。`score` と `dangerScore` は比較指標で、勝率や放銃率として扱えません。`dangerScore` が `null` の場合もあります。
- `explanation.handReasons` には手牌の評価、`policyReasons` には選択方針、`opponentReads` には他家の推定が入ります。解説内のキーは試験的で、将来変わる可能性があります。

## 入力早見表

`op` は `choose`（一手を選ぶ）か `analyze`（Level 6で分析）を指定します。`choose` にだけ整数の `level`（1〜6）が必要です。どちらも `position` に以下を渡します。

| 項目 | 意味 | 省略時 |
| --- | --- | --- |
| hand | 14枚の牌名。最後の1枚がツモ牌 | 必須 |
| player / dealer | 自席 / 親の席。席番号は0〜3 | 各0 |
| roundWind / handIndex | 場風（東南西北）/ 局番号（一〜四局）。ともに0〜3 | 各0 |
| scores | 席番号順の4人の持ち点 | 各25,000点 |
| rivers | 席番号順の4つの配列。各席の捨て牌を古い順に指定 | 各席とも空 |
| doraIndicator | ドラ表示牌1枚。ドラそのものではない | 未指定 |

数牌は1〜9に `m`、`p`、`s` を付けます。赤五は `5mr`、`5pr`、`5sr` が各1枚で、通常の五は各3枚です。東南西北は `E S W N`、白發中は `P F C` です。河は各席18枚まで、合計69枚まで。残り枚数は69から河の合計を引いて近似します。

## 入力エラー

`{"op":"choose","level":3,"position":{"hand":["1m"]}}` には `{"error":"expected player 0..3 and 14 tiles"}` が返ります。エラーの行だけを修正して再送できます。枚数が合っている場合は、赤五の表記、河と表示牌も含めた同種牌の枚数、項目名の大文字・小文字を確認してください。

## Python・Node.jsから同じ局面を試す

先にリポジトリのルートで `cargo build --release --locked` を実行します。以下はmacOS・Linuxで標準のビルド先を使う例です。どちらもサンプルの1行目を送り、推奨打牌の `5s` を表示します。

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
