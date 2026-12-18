//! Offline four-player riichi mahjong decisions. See [`discard_position`] for
//! a self-contained example or [`choose`] to evaluate a host engine's legal actions.
#![recursion_limit = "256"]
include!("engine.rs");
mod input;
use cpu_policy::CpuStrengthLevel;
pub use input::{DiscardPosition, discard_position};
use opponent_value::OpponentProfiles;
pub use riichienv_core::{
    action::{Action, ActionType},
    observation::Observation,
    parser::tid_to_mjai as tile_name,
    types::{Meld, MeldType},
};
use serde::Serialize;

/// Errors indicate invalid input or the absence of a legal recommendation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error(pub &'static str);
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Error {}

/// Select one of the supplied legal actions at difficulty 1 through 7.
///
/// Use an observation from a trusted four-player rules engine. The host must
/// enforce yaku, furiten, turn order and action legality. Only the acting
/// player's hand may be present. Do not pass raw omniscient logs.
pub fn choose(obs: &Observation, level: u8) -> Result<Action, Error> {
    let strength = match level {
        1 => CpuStrengthLevel::Level1,
        2 => CpuStrengthLevel::Level2,
        3 => CpuStrengthLevel::Level3,
        4 => CpuStrengthLevel::Level4,
        5 => CpuStrengthLevel::Level5,
        6 => CpuStrengthLevel::Level6,
        7 => CpuStrengthLevel::Level7,
        _ => return Err(Error("level must be 1..=7")),
    };
    input::validate(obs)?;
    let legal = obs.legal_actions_method();
    cpu_ai::choose_cpu_action_with_profiles_and_strength(
        obs,
        OpponentProfiles::product_defaults(),
        strength,
    )
    .filter(|a| legal.contains(a))
    .ok_or(Error("no legal recommendation"))
}

/// One physical action and the coaching estimates for that action.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub action: Action,
    pub summary: String,
    pub score: u8,
    pub shanten_after: Option<i32>,
    pub effective_tiles: Option<i32>,
    pub inferred_effective_tiles: Option<f64>,
    /// Relative danger index, not a probability.
    pub danger_score: Option<u8>,
}

/// Decision and Japanese explanation for the same action.
#[derive(Debug, Serialize)]
pub struct Analysis {
    pub action: Action,
    pub candidates: Vec<Candidate>,
    /// Structured diagnostics including policyId, policyReasons, handReasons,
    /// positionReasons, dangerDetails and opponentReads. Experimental schema.
    pub explanation: serde_json::Value,
}

/// Analyze a trusted public observation. Defaults to Level 6 for compatibility.
pub fn analyze(obs: &Observation) -> Result<Analysis, Error> {
    analyze_with_level(obs, 6)
}

/// Explain a Level 6 or 7 recommendation using the same policy as [`choose`].
pub fn analyze_with_level(obs: &Observation, level: u8) -> Result<Analysis, Error> {
    let strength = match level {
        6 => CpuStrengthLevel::Level6,
        7 => CpuStrengthLevel::Level7,
        _ => return Err(Error("analysis requires level 6 or 7")),
    };
    let action = choose(obs, level)?;
    let legal = obs.legal_actions_method();
    let rows = cpu_ai::training_action_snapshots_with_profiles_and_capabilities(
        obs,
        &legal,
        OpponentProfiles::product_defaults(),
        cpu_policy::CpuCapabilities::resolve(strength),
    );
    if rows.len() != legal.len() {
        return Err(Error("candidate count mismatch"));
    }
    let candidates = legal
        .into_iter()
        .zip(rows)
        .map(|(action, row)| Candidate {
            action,
            summary: row.summary,
            score: row.score,
            shanten_after: row.shanten_after,
            effective_tiles: row.effective_tiles,
            inferred_effective_tiles: row.inferred_effective_tiles,
            danger_score: row.danger_score,
        })
        .collect();
    let mut explanation = cpu_ai::explain_at_strength(obs, &action, strength);
    explanation.opponent_reads =
        cpu_ai::coaching_opponent_reads(obs, OpponentProfiles::product_defaults(), action.tile);
    let explanation =
        serde_json::to_value(explanation).map_err(|_| Error("invalid explanation"))?;
    Ok(Analysis {
        action,
        candidates,
        explanation,
    })
}
