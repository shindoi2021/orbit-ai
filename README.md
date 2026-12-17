# Orbit AI

Offline four-player riichi mahjong decision library and JSON Lines CLI. Rust 2024. No game client, model download, GPU, or network access required for inference. Version 0.1.2.

## 利用ガイド

- [相手読みと統計値の使い方](OPPONENT_READING.md) — 現在局の読み、推定値の意味、相手別の拡張案。0.1.2は局をまたぐ傾向の自動更新や手動設定には未対応です。
- [統計の出所と集計条件](PROVENANCE.md) · [ライセンス](LICENSE) · [第三者の権利表示](THIRD_PARTY_NOTICES.md)

## まず試す

RustとCargoがある環境で、このディレクトリから実行します。初回はCargoの依存取得が必要です。

```sh
cargo test --release --locked
cargo run --release --locked < examples/hands.jsonl
cargo doc --no-deps --open
```

### JSON Lines

標準入力1行につき標準出力1行。常駐プロセスとして利用できます。UTF-8で次のように送ります。

```json
{"op":"choose","level":3,"position":{"hand":["1m","2m","3m","4p","5pr","6p","2s","3s","4s","7s","8s","E","E","9p"]}}
```

- `choose` は level 1〜6 が必須。戻り値の `tile` は打牌名、`action` は物理牌IDを含む行動です。
- `analyze` は level を省きます。Level 6の選択に加えて `candidates` と日本語の `explanation` を返します。入力不備は `{"error":"..."}` を返し、次の行へ進みます。
- `hand` は最後をツモ牌とした14枚。数牌は1〜9と m/p/s、赤は 5mr/5pr/5sr 各1枚、字牌は E/S/W/N/P/F/C。通常の五は各3枚です。
- 任意項目の `player`、`dealer`、`roundWind`、`handIndex` は0始まりの0〜3で既定値0。風は東南西北の順です。`scores` は席順の4整数で初期値は各25000。`rivers` は同じ席順の4つの牌名配列で古い順です。`doraIndicator` はドラ表示牌1枚。省略した河や表示牌は未知として扱い、残り枚数は69から河の合計枚数を引きます。
- CLIは全員門前・立直なしの打牌練習専用。和了、立直、槓は候補に含みません。入力は各行独立でMJAI対局イベントを逐次処理する機能はありません。

### Rust

別プロジェクトの Cargo.toml の `[dependencies]` に `orbit-ai = { path = "../orbit-ai" }` を追加します。ディレクトリ名に合わせて調整してください。

```rust
use orbit_ai::{choose, analyze, discard_position, DiscardPosition};
fn main() -> Result<(), orbit_ai::Error> {
    let tiles = ["1m","2m","3m","4p","5pr","6p","2s","3s","4s","7s","8s","E","E","9p"];
    let obs = discard_position(&DiscardPosition::new(tiles.map(String::from).to_vec()))?;
    println!("{:?}", choose(&obs, 3)?);
    println!("{}", analyze(&obs)?.explanation);
    Ok(())
}
```

実戦では信頼できる四人麻雀エンジンが `Observation::new` で観測を作り、合法手を指定します。`with_decision` は合法手とイベント履歴を置き換えます。ロン応答は [テスト](tests/api.rs) を参照してください。

- 席は絶対位置0〜3、物理牌IDは0〜135。萬・筒・索・字の順に牌種番号×4＋個体番号です。赤は16/52/88。副露は全構成牌を含めます。相手の手牌配列は空にし、相手の配牌とツモをイベント内でも伏せてください。
- 全行動の actor は自席。打牌は手牌中のID、チー・ポンは対象牌と消費2枚、大明槓は消費3枚、暗槓は4枚、加槓は追加牌と既存ポン3枚。立直宣言と打牌は別の判断です。役・フリテン・手番・情報の秘匿はホストの責務です。構造検査のみ行うため、外部入力をそのまま完全な観測として渡さないでください。
- 候補は入力順で同種の牌も個別です。score と dangerScore は比較指標です。確率や順位は表しません。最終判断には action を使用してください。解説の内部キーは試験的です。
- 三麻、特殊装備、ゲーム進行、対戦サーバーは対象外です。元のゲームと独立したソース一式で、アプリの自動更新とは連動しません。

## Provenance and licensing

The policy combines explicit rules, lookahead, empirical calibration and handwritten river-reading rules. Match data involving Mortal informed development. We do not ship Mortal, match logs, teacher policies or Q-value files. See [provenance](PROVENANCE.md).

Orbit AI source uses [Apache-2.0](LICENSE). Keep [third-party notices](THIRD_PARTY_NOTICES.md) and the licenses under vendor when redistributing. This preview is configured for local use with registry publication disabled.

## 河の順序と他家の反応から聴牌を読む

Level 5・6では、リーチ済みの相手は聴牌確定とします。非リーチの相手にはOrbit AI同士の2,048半荘で集計した[巡目・副露別の統計](PROVENANCE.md)を使い、副露あり、捨て牌9枚以上、他家リーチありのいずれかなら、[手書きのルール](src/river_read.rs)で補正します。巡目、最終手出しからのツモ切り、河の中張牌の枚数、リーチ後の押し引きを組み合わせます。倍率は検証対局を見て調整した仮説です。

- Rustの観測には各席の河と同じ順・長さで `tsumogiri_flags` を設定します。trueがツモ切り、falseが手出しです。副露後は `scene_has_called` を立て、`scene_discards_since_last_call` は鳴き直後の打牌を1とします。
- `Observation::with_decision` に渡す公開履歴は、現在の局の `start_kyoku` から判断直前までのMJAI文字列の配列です。配牌を含まない開始マーカーだけでも構いません。全員の dahai（actor、pai、tsumogiri）、reach、reach_accepted、chi、pon、daiminkan、ankan、kakan を実際の順に含めます。ツモや相手の手牌は不要です。
- 現物は打牌直前までに各リーチ者に通った牌から判定します。複数リーチには共通現物を使います。現物を手から抜いた人が次に現物以外を手出しした場合、すでに通っていた牌を持っている見込みを下げます。続けて無筋を押した場合はこの補正を解除します。残りの牌は自分以外の手牌と山へ再配分します。
- 履歴と河が一致しない場合は順序を使った推測を止めます。対リーチの `scene_post_threat_*` は打牌数、共通現物数、ツモ切り数を表し、順序がなくても確定できる回数だけ使います。未記録なら0のままにします。簡易CLIは手出し履歴を扱わないため基準値を使います。
- `analyze` の `explanation.opponentReads` で、各席の `tenpaiProbability`（百分率）、`sceneReasons`、`sceneEvidence` を確認できます。相手の実際の手牌を参照する機能はありません。

読みの考え方には[キンマwebの反射読みの解説](https://kinmaweb.jp/archives/46364)と[麻雀数理研究会の副露聴牌率分析](https://note.com/mahjong_math/n/nd796dcc8e9b3)を参考にしました。記事の数表や学習モデルは収録していません。対戦相手の傾向によって推定精度は変わります。
