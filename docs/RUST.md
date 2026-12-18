# Rust APIガイド

[Orbit AI](../README.md)は、自分の手牌と卓の公開情報をまとめた `Observation` を受け取り、合法手の中から一手を選びます。打牌だけを試す場合は、14枚の手牌から `Observation` を作成できます。

## インストール

アプリのプロジェクトと `orbit-ai` を同じ親ディレクトリに配置し、アプリの `Cargo.toml` の `[dependencies]` に次の行を追加します。

```toml
orbit-ai = { path = "../orbit-ai" }
```

## 基本的な使い方

次のコードをアプリの `src/main.rs` に保存し、`cargo run --release` を実行します。

```rust
use orbit_ai::{analyze, choose, discard_position, tile_name, DiscardPosition};

fn main() -> Result<(), orbit_ai::Error> {
    let tiles = ["1m","2m","3m","4p","5pr","6p","2s","3s","4s","7s","8s","E","E","9p"];
    let hand = DiscardPosition::new(tiles.map(String::from).to_vec());
    let obs = discard_position(&hand)?;

    let action = choose(&obs, 3)?;
    if let Some(id) = action.tile {
        println!("レベル3の打牌は {}", tile_name(id));
    }

    let advice = analyze(&obs)?;
    for candidate in &advice.candidates {
        if candidate.action == advice.action {
            println!("レベル6の推奨手の評価は {}", candidate.summary);
        }
    }
    Ok(())
}
```

最初に「レベル3の打牌は 9p」と表示されます。続く解説はレベル6の推奨手に対するものです。別のレベルで選んだ手にこの解説を添える場合は、両者の選択が一致することを確認してください。

| [関数](../src/lib.rs) | 戻り値（成功時） | 用途 |
| --- | --- | --- |
| [discard_position](../src/input.rs)(&position) | Observation | 門前の手牌14枚から打牌用の局面を作る |
| choose(&obs, level) | Action | CPUが実行する行動を1つ選ぶ。levelは1〜7 |
| analyze(&obs) | Analysis | レベル6の推奨手（`action`）、候補一覧（`candidates`）、解説（`explanation`）を取得する |
| analyze_with_level(&obs, level) | Analysis | レベル6または7の判断と日本語解説を取得する。ほかのレベルを指定するとエラー |

[レベル7](LEVEL7.md)の選択と解説を同時に表示するときは、`let advice = orbit_ai::analyze_with_level(&obs, 7)?;` で取得した `advice.action` を使います。リーチ宣言の後は、宣言牌の合法手を含む新しい観測を渡してください。

## ゲームへの組み込み

たとえば上家の捨て牌でロンできる場合、ゲーム側は「ロン」と「見送り」を合法手として渡します。AIの選択に応じて、ゲーム側で点数を精算するか、次の手番に進みます。[テストコードの `response` 関数](../tests/api.rs)に具体例があります。

1. **自席から見える局面を作成する。** [Observation::new](../vendor/riichienv-core/src/observation/mod.rs) に自分の手牌、各席の河・副露・点数、親、場風、局番号、ドラ表示牌などを渡します。他家の手牌配列は空にし、イベント中の他家の配牌・ツモも伏せます。牌譜を振り返るときも、判断より後の情報は渡しません。
2. **合法手と履歴を渡す。** ゲーム側で手番、役、フリテンなどを確認し、合法な[Action](../vendor/riichienv-core/src/action.rs)を1〜128件用意します。`obs.with_decision(legal, events)` は合法手とイベント履歴を更新した `Observation` を返します。河や手牌の更新は呼び出し側が行います。
3. **判断を反映する。** `choose` の結果をゲームに適用します。リーチ宣言とその後の打牌は別の判断です。次の手番では、最新の局面を反映した `Observation` を渡します。
4. **エラーを処理する。** `Err` の場合は手牌の枚数、物理牌IDの重複、行動者、合法手の構成を確認します。[入力検査](../src/input.rs)は構造上の矛盾の一部を検出します。ルール上の合法性の確認や、他家の手牌を伏せる処理はゲーム側で行ってください。

### 席と牌の番号

- 席番号は0〜3で、視点が変わっても固定です。各行動の `actor` には自席の番号を指定します。
- 物理牌IDは0〜135。萬子・筒子・索子・字牌の順で、0始まりの牌種番号×4＋個体番号（0〜3）です。赤五は萬・筒・索の順に16・52・88です。
- 打牌には手牌にある牌のIDを指定します。チー・ポンは鳴く牌と手牌の2枚、大明槓は鳴く牌と手牌の3枚、暗槓は手牌の4枚、加槓は追加する牌とポンした3枚を指定します。副露の記録には鳴いた牌を含む全構成牌を入れます。

### 河の順序と他家の反応から聴牌を読む

レベル5〜7では、リーチした相手の聴牌率を100%とします。リーチしていない相手には、Orbit AIの自己対戦2,048半荘から求めた[巡目・副露数別の聴牌率](../PROVENANCE.md)を使います。

次のいずれかに該当する場合は、[河読みのルール](../src/river_read.rs)で聴牌率を補正します。

- 対象の相手が副露している
- 対象の相手がすでに9枚以上捨てている
- ほかのプレイヤーがリーチしている

補正には巡目、最後の手出し以降のツモ切り、河の中張牌の枚数、リーチ後の押し引きを使います。補正の倍率は検証対局をもとに調整しています。

### イベント履歴の設定

- 各席の `tsumogiri_flags` は、その席の捨て牌と同じ順序・枚数で指定します。`true` がツモ切り、`false` が手出しです。副露後は `scene_has_called` を立て、`scene_discards_since_last_call` は鳴き直後の打牌を1とします。
- `Observation::with_decision` に渡すイベント履歴は、その局の `start_kyoku` から判断直前までのMJAI形式のJSON文字列の配列です。`start_kyoku` の配牌情報は省略できます。全員の dahai（actor、pai、tsumogiri）、reach、reach_accepted、chi、pon、daiminkan、ankan、kakan を実際の順に含めます。ツモや相手の手牌は不要です。
- 現物は打牌直前までに各リーチ者に通った牌から判定します。複数リーチには共通現物を使います。現物を手から抜いた人が次に現物以外を手出しした場合、すでに通っていた牌を持っている見込みを下げます。続けて無筋を押した場合はこの補正を解除します。残りの牌は自分以外の手牌と山へ再配分します。
- 履歴と河が一致しない場合、打牌順に基づく推定は行いません。対リーチの `scene_post_threat_*` は打牌数、共通現物数、ツモ切り数を表し、順序がなくても確定できる回数だけ使います。未記録なら0のままにします。CLIには手出しやツモ切りの履歴を指定できません。
- `analyze` の `explanation.opponentReads` で、各席の `tenpaiProbability`（百分率）、`sceneReasons`、`sceneEvidence` を確認できます。相手の実際の手牌を参照する機能はありません。

読みの考え方には[キンマwebの反射読みの解説](https://kinmaweb.jp/archives/46364)と[麻雀数理研究会の副露聴牌率分析](https://note.com/mahjong_math/n/nd796dcc8e9b3)を参考にしました。記事の数表や学習モデルは収録していません。対戦相手の傾向によって推定精度は変わります。

## テストとAPIリファレンス

Orbit AIのルートで `cargo test --release --locked` を実行すると、候補の整合性、ロン応答、入力エラー、CLIなどを確認できます。`cargo doc --no-deps --open` で公開型と関数のリファレンスを開けます。
