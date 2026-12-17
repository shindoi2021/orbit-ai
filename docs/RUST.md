# Rustで麻雀ゲームに組み込む

[Orbit AI](../README.md)には、打牌だけを試す入口と、実戦用にゲーム側で局面を組み立てる入口があります。どちらも最終的には、自席から見える局面を表す `Observation` を渡して一手を問い合わせます。

## まずは一手を選ぶ

自分のプロジェクトと `orbit-ai` を同じ親ディレクトリに置き、自分の `Cargo.toml` の `[dependencies]` に次の行を追加します。

```toml
orbit-ai = { path = "../orbit-ai" }
```

ここではREADMEの局面より簡単な、手牌だけの例で呼び出し方を確認します。次のコードを自分の `src/main.rs` に保存し、`cargo run --release` を実行します。

```rust
use orbit_ai::{analyze, choose, discard_position, tile_name, DiscardPosition};

fn main() -> Result<(), orbit_ai::Error> {
    let tiles = ["1m","2m","3m","4p","5pr","6p","2s","3s","4s","7s","8s","E","E","9p"];
    let hand = DiscardPosition::new(tiles.map(String::from).to_vec());
    let obs = discard_position(&hand)?;

    let action = choose(&obs, 3)?;
    if let Some(id) = action.tile {
        println!("Level 3の打牌は {}", tile_name(id));
    }

    let advice = analyze(&obs)?;
    for candidate in &advice.candidates {
        if candidate.action == advice.action {
            println!("Level 6の推奨手の評価は {}", candidate.summary);
        }
    }
    Ok(())
}
```

最初の行は「Level 3の打牌は 9p」です。分析は常にLevel 6で行うため、ほかのレベルが選んだ手の解説として表示する場合は両者の行動が一致するか確認してください。

| [関数](../src/lib.rs) | 戻り値（成功時） | 使う場面 |
| --- | --- | --- |
| [discard_position](../src/input.rs)(&position) | Observation | 門前14枚から打牌候補だけを用意する |
| choose(&obs, level) | Action | CPUが実行する行動を1つ選ぶ。levelは1〜6 |
| analyze(&obs) | Analysis | Level 6のaction、候補別のcandidates、解説のexplanationをまとめて得る |

## 対局中の一手を問い合わせる

たとえば上家が捨てた牌でロンできる場面では、ゲーム側がロン可能と判定し、ロンと見送りを候補にします。AIが選んだ行動を受けて、ゲーム側が精算または次の手番へ進みます。[テストのresponse関数](../tests/api.rs)でこの一往復を確認できます。

1. **判断する人の視点を作る。** [Observation::new](../vendor/riichienv-core/src/observation/mod.rs) に自分の手牌、各席の河・副露・点数、親、場風、局番号、ドラ表示牌などを渡します。他家の手牌配列は空にし、イベント中の他家の配牌・ツモも伏せます。牌譜を振り返るときも、判断より後の情報は渡しません。
2. **合法手と履歴を渡す。** ゲーム側で手番、役、フリテンなどを確認し、合法な[Action](../vendor/riichienv-core/src/action.rs)を1〜128件用意します。`obs.with_decision(legal, events)` は合法手とイベント履歴を置き換えた観測を返します。河や手牌の更新は呼び出し側が行います。
3. **判断を反映する。** `choose` の結果をゲームに適用します。リーチ宣言とその後の打牌は別の判断です。次の判断では状態を更新した観測を使います。
4. **エラーを処理する。** `Err` の場合は手牌の枚数、物理牌IDの重複、行動者、合法手の構成を確認します。[入力検査](../src/input.rs)は構造上の矛盾の一部を検出します。任意の牌譜の合法性や秘匿性を保証するものではありません。

### 席と牌の番号

- 席は絶対位置0〜3。行動者 `actor` は自席です。
- 物理牌IDは0〜135。萬子・筒子・索子・字牌の順で、0始まりの牌種番号×4＋個体番号（0〜3）です。赤五は萬・筒・索の順に16・52・88です。
- 打牌には手牌中のIDを使います。チー・ポンは対象牌と消費2枚、大明槓は対象牌と消費3枚、暗槓は消費4枚、加槓は追加牌と既存ポン3枚を指定します。副露の記録には鳴いた牌を含む全構成牌を入れます。

### 河の順序と他家の反応から聴牌を読む

Level 5・6では、リーチ済みの相手は聴牌確定とします。非リーチの相手にはOrbit AI同士の2,048半荘で集計した[巡目・副露別の統計](../PROVENANCE.md)を使い、副露あり、捨て牌9枚以上、他家リーチありのいずれかなら、[手書きのルール](../src/river_read.rs)で補正します。巡目、最終手出しからのツモ切り、河の中張牌の枚数、リーチ後の押し引きを組み合わせます。倍率は検証対局を見て調整した仮説です。

- Rustの観測には各席の河と同じ順・長さで `tsumogiri_flags` を設定します。trueがツモ切り、falseが手出しです。副露後は `scene_has_called` を立て、`scene_discards_since_last_call` は鳴き直後の打牌を1とします。
- `Observation::with_decision` に渡す公開履歴は、現在の局の `start_kyoku` から判断直前までのMJAI文字列の配列です。配牌を含まない開始マーカーだけでも構いません。全員の dahai（actor、pai、tsumogiri）、reach、reach_accepted、chi、pon、daiminkan、ankan、kakan を実際の順に含めます。ツモや相手の手牌は不要です。
- 現物は打牌直前までに各リーチ者に通った牌から判定します。複数リーチには共通現物を使います。現物を手から抜いた人が次に現物以外を手出しした場合、すでに通っていた牌を持っている見込みを下げます。続けて無筋を押した場合はこの補正を解除します。残りの牌は自分以外の手牌と山へ再配分します。
- 履歴と河が一致しない場合は順序を使った推測を止めます。対リーチの `scene_post_threat_*` は打牌数、共通現物数、ツモ切り数を表し、順序がなくても確定できる回数だけ使います。未記録なら0のままにします。簡易CLIは手出し履歴を扱わないため基準値を使います。
- `analyze` の `explanation.opponentReads` で、各席の `tenpaiProbability`（百分率）、`sceneReasons`、`sceneEvidence` を確認できます。相手の実際の手牌を参照する機能はありません。

読みの考え方には[キンマwebの反射読みの解説](https://kinmaweb.jp/archives/46364)と[麻雀数理研究会の副露聴牌率分析](https://note.com/mahjong_math/n/nd796dcc8e9b3)を参考にしました。記事の数表や学習モデルは収録していません。対戦相手の傾向によって推定精度は変わります。

## 開発時の確認

Orbit AIのルートで `cargo test --release --locked` を実行すると、候補の整合性、ロン応答、入力エラー、CLIなどを確認できます。`cargo doc --no-deps --open` で公開型と関数のリファレンスを開けます。
