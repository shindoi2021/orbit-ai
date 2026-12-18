# CLIガイド

[Orbit AI](../README.md)のCLIは、14枚の手牌から捨てる牌を選びます。全員が門前で、誰もリーチしていない局面に対応しています。鳴き、和了、カン、リーチなどの判断には[Rust API](RUST.md)を使ってください。

## サンプルの実行

リポジトリのルートで次のコマンドを実行します。

```sh
cargo run --release --locked < examples/hands.jsonl
```

[サンプル](../examples/hands.jsonl)の1行目はレベル6の打牌選択（`choose`）、2行目は同じ局面の分析（`analyze`）です。

CLIは標準入力からUTF-8のJSONを1行ずつ読み、標準出力に結果を1行ずつ返します。各行は独立しています。続けて分析する場合も、毎回その局面の情報をすべて指定してください。

## 候補を比較する

東一局の親番で五索を引きました。二索を切って両面待ちにする場合と、五索を切って三色同順を狙う場合を比べます。

![東一局、親の7巡目。二三四萬・六七八萬・二三四筒・六六筒・二四索に五索をツモ。下家の河に三索が1枚。ドラ表示牌は八萬。](images/seventh-turn.png)

**レベル6は五索を切り、三索のカンチャン待ちを選びました。** 二索を切れば三索と六索で和了できるのに、なぜ待ちを狭めるのでしょうか。

| 打牌 | 待ち | 見えていない待ち牌 | 3巡以内の和了率 | 局内和了率 | 和了時の打点 |
| --- | --- | ---: | ---: | ---: | ---: |
| <img src="images/2s.png" width="33" alt="二索"> 二索 | <img src="images/3s.png" width="33" alt="三索"> <img src="images/6s.png" width="33" alt="六索"> 両面 | 7枚 | 33% | 66% | 約6,500点 |
| <img src="images/5s.png" width="33" alt="五索"> **五索** | <img src="images/3s.png" width="33" alt="三索"> カンチャン | 3枚 | 18% | 43% | **約12,000点** |

**二索切りの利点は和了しやすさです。** 四五索を残すと、三索と六索のどちらで和了しても平和が付きます。下家が三索を1枚切っているので、見えていない待ち牌は三索3枚と六索4枚です。

**五索切りの利点は、和了すれば必ず三色同順が付くことです。** 萬子と筒子にはすでに二三四があります。二四索に三索が入ると、索子にも二三四が完成します。平和は付きませんが、タンヤオに門前の三色同順が加わります。AIはこの局面で、和了のしやすさよりも打点を優先しました。

### 日本語解説の出力例

> 上がりやすさは3巡以内18%・局終了まで43%（ロン24%／ツモ19%）、和了時の期待打点は約12000点です。
>
> 速度・打点・放銃・横移動・流局を別々の足し算で決めず、半荘終了時の着順価値へそろえて比較しています。

引用は `analyze` の出力の一部です。表の和了率と打点は推定値です。三色同順と平和の説明は、手牌をもとに補足しました。AIは半荘終了時の順位も考慮するため、和了率と打点の積だけでは選択を再現できません。

## リクエストとレスポンス

### 打牌の選択（`choose`）

サンプルの1行目です。`rivers` には席番号順に4人の捨て牌を指定します。この例では自分が0番なので、自分、下家、対面、上家の順です。各配列の末尾がその人の直近の捨て牌です。

```json
{"op":"choose","level":6,"position":{"hand":["2m","3m","4m","6m","7m","8m","2p","3p","4p","6p","6p","2s","4s","5s"],"player":0,"dealer":0,"roundWind":0,"handIndex":0,"scores":[25000,25000,25000,25000],"doraIndicator":"8m","rivers":[["9m","N","1s","8p","2p","1m"],["1p","W","9s","2m","8p","3s"],["N","9p","1m","C","8s","6p"],["1s","W","9m","7p","4p","5m"]]}}
```

この入力に対して、CLIは次のJSONを返します。

```json
{"action":{"action_type":"Discard","actor":0,"consume_tiles":[],"tile":89},"tile":"5s"}
```

`tile` は表示用の牌名（`5s` は五索）、`action.tile` は同じ牌種の牌を1枚ずつ識別するID（この例では89）です。

### 局面の分析（`analyze`）

サンプルの2行目です。同じ局面を分析するには、`op` を `analyze` に変更し、`level` を省きます。省略時はレベル6です。`"level":7` を指定すると[レベル7の解説](LEVEL7.md)が返ります。

```json
{"op":"analyze","position":{"hand":["2m","3m","4m","6m","7m","8m","2p","3p","4p","6p","6p","2s","4s","5s"],"player":0,"dealer":0,"roundWind":0,"handIndex":0,"scores":[25000,25000,25000,25000],"doraIndicator":"8m","rivers":[["9m","N","1s","8p","2p","1m"],["1p","W","9s","2m","8p","3s"],["N","9p","1m","C","8s","6p"],["1s","W","9m","7p","4p","5m"]]}}
```

打牌の選択結果に加えて、候補一覧（`candidates`）と日本語解説（`explanation`）が返ります。

1. **推奨打牌を確認する**　`candidates` のうち、`action` が出力の最上位にある `action` と一致するものが推奨手です。候補は入力順に1枚ずつ並びます。先頭が推奨手とは限りません。
2. **待ち牌の枚数を比較する**　二索（ID 76）と五索（ID 89）は、どちらを切っても `shantenAfter` が0（聴牌）です。`effectiveTiles` はそれぞれ7枚と3枚です。この枚数には他家の手牌や王牌にある牌も含まれる可能性があります。
3. **選択の根拠を読む**　候補別の評価は `summary`、推奨手の評価は `explanation.handReasons`、判断の方針は `explanation.policyReasons`、他家の聴牌率などの推定値は `explanation.opponentReads` で確認できます。

`score` と `dangerScore` は候補を比較するための指標です。勝率や放銃率を表すものではありません。`dangerScore` は `null` の場合があります。`explanation` 内のキーは今後変更される可能性があります。

## 入力形式

`op` には `choose`（一手を選ぶ）か `analyze`（候補の比較と解説）を指定します。`choose` には整数の `level`（1〜7）が必要です。`analyze` には6または7を指定でき、省略時は6です。どちらも `position` に以下を渡します。

| 項目 | 意味 | 省略時 |
| --- | --- | --- |
| hand | 14枚の牌名。最後の1枚がツモ牌 | 必須 |
| player / dealer | 自席 / 親の席。席番号は0〜3 | 各0 |
| roundWind / handIndex | 場風（東南西北）/ 局番号（一〜四局）。ともに0〜3 | 各0 |
| scores | 席番号順の4人の持ち点 | 各25,000点 |
| rivers | 席番号順の4つの配列。各席の捨て牌を古い順に指定 | 各席とも空 |
| doraIndicator | ドラ表示牌1枚。ドラそのものではない | 未指定 |

数牌は1〜9に `m`、`p`、`s` を付けます。赤五は `5mr`、`5pr`、`5sr` が各1枚で、通常の五は各3枚です。東南西北は `E S W N`、白發中は `P F C` です。河は各席18枚まで、合計69枚まで。残りのツモ回数は、69から全員の捨て牌の合計枚数を引いて推定します。

## 入力エラー

`{"op":"choose","level":3,"position":{"hand":["1m"]}}` には `{"error":"expected player 0..3 and 14 tiles"}` が返ります。エラーの行だけを修正して再送できます。枚数が合っている場合は、赤五の表記、河と表示牌も含めた同種牌の枚数、項目名の大文字・小文字を確認してください。

## PythonとNode.jsからの呼び出し

リポジトリのルートで `cargo build --release --locked` を実行します。以下はmacOS・Linuxで標準のビルド先を使う例です。どちらもサンプルの1行目を送り、推奨打牌の `5s` を表示します。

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

上の例では1回ごとにCLIを起動しています。複数の局面を扱う場合は、同じプロセスの標準入力にJSONを1行ずつ送ることもできます。
