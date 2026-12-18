use orbit_ai::{DiscardPosition, analyze_with_level, choose, discard_position, tile_name};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
enum Request {
    Choose {
        level: u8,
        position: DiscardPosition,
    },
    Analyze {
        #[serde(default = "default_analysis_level")]
        level: u8,
        position: DiscardPosition,
    },
}

fn default_analysis_level() -> u8 {
    6
}

fn respond(line: &str) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(match serde_json::from_str(line)? {
        Request::Choose { level, position } => {
            let action = choose(&discard_position(&position)?, level)?;
            json!({"action":action,"tile":action.tile.map(tile_name)})
        }
        Request::Analyze { level, position } => {
            let analysis = analyze_with_level(&discard_position(&position)?, level)?;
            let mut value = serde_json::to_value(&analysis)?;
            value["tile"] = json!(analysis.action.tile.map(tile_name));
            value
        }
    })
}

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let response = respond(&line?).unwrap_or_else(|e| json!({"error":e.to_string()}));
        writeln!(out, "{response}")?;
        out.flush()?;
    }
    Ok(())
}
