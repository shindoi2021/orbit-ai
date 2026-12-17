# 14枚の手牌で打牌を試す

[Orbit AI](../README.md)のコマンドライン版は、全員が門前で誰もリーチしていない局面を扱います。候補は手牌14枚からの打牌だけです。実戦の鳴き、和了、槓、立直宣言への対応には[Rust API](RUST.md)を使います。

## まとめて実行する

```sh
cargo run --release --locked < examples/hands.jsonl
```

[サンプル](../examples/hands.jsonl)の1行目はLevel 6の打牌選択（choose）、2行目は同じ局面の分析（analyze）です。

常駐させる場合は `cargo build --release --locked` の後、標準の出力先なら `./target/release/orbit-ai` を起動します。UTF-8のJSONを1行送るたびに標準出力へJSONが1行返ります。各行は独立し、前の行の手牌や河を引き継ぎません。

## 候補を比較する

![東一局、親の7巡目。二三四萬・六七八萬・二三四筒・六六筒・二四索に五索をツモ。下家の河に三索が1枚。ドラ表示牌は八萬。](images/seventh-turn.png)

[README](../README.md)の分析入力です。`rivers` は自席が0のこの例では、自分、下家、対面、上家の順です。各席の最新の打牌は右端にあります。

```json
{"op":"analyze","position":{"hand":["2m","3m","4m","6m","7m","8m","2p","3p","4p","6p","6p","2s","4s","5s"],"player":0,"dealer":0,"roundWind":0,"handIndex":0,"scores":[25000,25000,25000,25000],"doraIndicator":"8m","rivers":[["9m","N","1s","8p","2p","1m"],["1p","W","9s","2m","8p","3s"],["N","9p","1m","C","8s","6p"],["1s","W","9m","7p","4p","5m"]]}}
```

1. `action.tile` は89（通常の五索）、表示用の `tile` は `5s` です。選ばれた候補は `candidates` 内で `action` が一致する行です。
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
