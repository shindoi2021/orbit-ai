//! Run the bundled exercise or pass 14 MJAI tiles, with the draw last.
use orbit_ai::{DiscardPosition, analyze, discard_position, tile_name};
use serde::Deserialize;
use std::process::ExitCode;

#[derive(Deserialize)]
struct Example {
    position: DiscardPosition,
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let tiles: Vec<_> = std::env::args().skip(1).collect();
    let position = match tiles.len() {
        0 => {
            let line = include_str!("hands.jsonl")
                .lines()
                .next()
                .ok_or("サンプルが空です")?;
            serde_json::from_str::<Example>(line)?.position
        }
        14 => DiscardPosition::new(tiles),
        _ => return Err("手牌13枚とツモ牌1枚を空白で区切って指定してください。".into()),
    };
    let obs = discard_position(&position)?;
    let advice = analyze(&obs)?;
    let discard = advice.action.tile.ok_or("打牌を選べませんでした")?;
    println!("手牌　{}", position.hand[..13].join(" "));
    println!("ツモ　{}", position.hand[13]);
    println!("推奨打牌　{}", tile_name(discard));
    if let Some(reasons) = advice.explanation["handReasons"].as_array() {
        for reason in reasons.iter().filter_map(|reason| reason.as_str()) {
            println!("・{reason}");
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}\n入力例は README.md の「自分の手牌で試す」を参照してください。");
            ExitCode::FAILURE
        }
    }
}
