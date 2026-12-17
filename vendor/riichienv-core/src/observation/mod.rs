// Modified by Orbit AI from smly/RiichiEnv 0.4.8 (Apache-2.0). Standalone Rust subset.

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use serde::{Deserialize, Serialize};

use crate::action::{Action, ActionEncoder, ActionType};
use crate::errors::{RiichiError, RiichiResult};
use crate::types::Meld;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation {
    pub player_id: u8,
    pub hands: [Vec<u32>; 4],
    pub melds: [Vec<Meld>; 4],
    pub discards: [Vec<u32>; 4],
    /// Public equipment markers; river tiles still count as visible copies.
    #[serde(default)]
    pub barrier_protected_discards: [Vec<usize>; 4],
    #[serde(default)]
    pub barrier_armed_players: [bool; 4],
    pub dora_indicators: Vec<u32>,
    pub scores: [i32; 4],
    pub riichi_declared: [bool; 4],
    #[serde(default)]
    pub double_riichi_declared: [bool; 4],
    #[serde(default)]
    pub ippatsu_available: [bool; 4],

    pub(crate) _legal_actions: Vec<Action>,

    pub(crate) events: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    river_events: Vec<String>,

    /// Pre-computed progression tuples (set by GameState for O(1) access).
    /// When Some, encode_seq_progression() returns this directly.
    #[serde(skip)]
    #[allow(dead_code)]
    pub(crate) cached_progression: Option<Vec<[u16; 5]>>,

    pub honba: u8,
    pub riichi_sticks: u32,
    pub round_wind: u8,
    pub oya: u8,
    pub kyoku_index: u8,
    pub waits: Vec<u8>,
    pub is_tenpai: bool,
    pub tsumogiri_flags: [Vec<bool>; 4],
    /// Public action summaries for explainable scene understanding. These are
    /// derived from rivers, calls, and riichi timing only.
    #[serde(default)]
    pub scene_post_threat_discard_counts: [usize; 4],
    #[serde(default)]
    pub scene_post_threat_genbutsu_counts: [usize; 4],
    #[serde(default)]
    pub scene_post_threat_tsumogiri_counts: [usize; 4],
    #[serde(default)]
    pub scene_has_called: [bool; 4],
    #[serde(default)]
    pub scene_discards_since_last_call: [usize; 4],
    #[serde(default)]
    pub scene_tedashi_since_last_call: [usize; 4],
    /// Public types discarded and passed after each accepted riichi, in exact
    /// event order (calls may skip seats). Optional for older observations.
    #[serde(default)]
    pub riichi_passed_tile_types: Option<[Vec<u8>; 4]>,
    pub riichi_sutehais: [Option<u8>; 4],
    pub last_tedashis: [Option<u8>; 4],
    pub last_discard: Option<u32>,
    #[serde(default)]
    pub last_discard_player: Option<u8>,
    #[serde(default)]
    pub drawn_tile: Option<u8>,
    #[serde(default)]
    pub tiles_remaining: u8,
}

/// Pure Rust methods (no PyO3 dependency).
impl Observation {
    /// Most recent public MJAI event included in this observation.
    /// Consumers use this to recognize phase-local transitions such as the
    /// mandatory discard immediately following their own open call without
    /// exposing any concealed state.
    pub fn last_public_event(&self) -> Option<&str> {
        self.events.last().map(String::as_str)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        player_id: u8,
        hands: [Vec<u8>; 4],
        melds: [Vec<Meld>; 4],
        discards: [Vec<u8>; 4],
        dora_indicators: Vec<u8>,
        scores: [i32; 4],
        riichi_declared: [bool; 4],
        legal_actions: Vec<Action>,
        events: Vec<String>,
        honba: u8,
        riichi_sticks: u32,
        round_wind: u8,
        oya: u8,
        kyoku_index: u8,
        waits: Vec<u8>,
        is_tenpai: bool,
        riichi_sutehais: [Option<u8>; 4],
        last_tedashis: [Option<u8>; 4],
        last_discard: Option<u32>,
        drawn_tile: Option<u8>,
    ) -> Self {
        let hands_u32 = hands.map(|h| h.into_iter().map(|x| x as u32).collect());
        let discards_u32 = discards.map(|d| d.into_iter().map(|x| x as u32).collect());
        let dora_u32 = dora_indicators.iter().map(|&x| x as u32).collect();

        Self {
            player_id,
            hands: hands_u32,
            melds,
            discards: discards_u32,
            barrier_protected_discards: Default::default(),
            barrier_armed_players: [false; 4],
            dora_indicators: dora_u32,
            scores,
            riichi_declared,
            double_riichi_declared: [false; 4],
            ippatsu_available: [false; 4],
            _legal_actions: legal_actions,
            events,
            river_events: Vec::new(),
            cached_progression: None,
            honba,
            riichi_sticks,
            round_wind,
            oya,
            kyoku_index,
            waits,
            is_tenpai,
            tsumogiri_flags: Default::default(),
            scene_post_threat_discard_counts: [0; 4],
            scene_post_threat_genbutsu_counts: [0; 4],
            scene_post_threat_tsumogiri_counts: [0; 4],
            scene_has_called: [false; 4],
            scene_discards_since_last_call: [0; 4],
            scene_tedashi_since_last_call: [0; 4],
            riichi_passed_tile_types: None,
            riichi_sutehais,
            last_tedashis,
            last_discard,
            last_discard_player: None,
            drawn_tile,
            tiles_remaining: 0,
        }
    }

    pub fn furiten_discards(&self, player: usize) -> impl Iterator<Item = &u32> {
        self.discards[player]
            .iter()
            .enumerate()
            .filter(move |(index, _)| !self.barrier_protected_discards[player].contains(index))
            .map(|(_, tile)| tile)
    }

    /// A hypothetical action consumes the same one-discard shield as real play.
    pub fn record_simulated_discard(&mut self, player: usize, tile: u32) {
        if self.barrier_armed_players[player] {
            self.barrier_protected_discards[player].push(self.discards[player].len());
            self.barrier_armed_players[player] = false;
        }
        self.discards[player].push(tile);
    }

    pub fn legal_actions_method(&self) -> Vec<Action> {
        self._legal_actions.clone()
    }

    pub fn find_action(&self, action_id: usize) -> Option<Action> {
        let encoder = ActionEncoder::FourPlayer;
        // Prefer non-red-five candidates so that 5m/5p/5s discards do not
        // accidentally drop the akadora when a normal 5 is also legal.
        let mut fallback: Option<&Action> = None;
        for action in &self._legal_actions {
            let Ok(idx) = encoder.encode(action) else {
                continue;
            };
            if (idx as usize) != action_id {
                continue;
            }
            if is_red_five_discard(action) {
                fallback.get_or_insert(action);
            } else {
                return Some(action.clone());
            }
        }
        fallback.cloned()
    }

    /// Return absolute player indices in relative order: [self, shimocha, toimen, kamicha].

    #[allow(dead_code)]
    pub(crate) fn rel_order(&self) -> [usize; 4] {
        let pid = self.player_id as usize;
        [pid, (pid + 1) % 4, (pid + 2) % 4, (pid + 3) % 4]
    }

    pub fn new_events(&self) -> Vec<String> {
        self.events.clone()
    }

    /// Serialize this Observation to a base64-encoded JSON string.
    pub fn serialize_to_base64(&self) -> RiichiResult<String> {
        let json = serde_json::to_vec(self).map_err(|e| RiichiError::Serialization {
            message: format!("serialization failed: {e}"),
        })?;
        Ok(BASE64.encode(&json))
    }

    /// Deserialize an Observation from a base64-encoded JSON string.
    pub fn deserialize_from_base64(s: &str) -> RiichiResult<Self> {
        let bytes = BASE64.decode(s).map_err(|e| RiichiError::Serialization {
            message: format!("base64 decode failed: {e}"),
        })?;
        let obs: Observation =
            serde_json::from_slice(&bytes).map_err(|e| RiichiError::Serialization {
                message: format!("JSON deserialize failed: {e}"),
            })?;
        Ok(obs)
    }
}

fn is_red_five_discard(action: &Action) -> bool {
    matches!(action.action_type, ActionType::Discard)
        && matches!(action.tile, Some(16) | Some(52) | Some(88))
}

impl Observation {
    /// Replace decisions and public event history from a trusted host.
    pub fn with_decision(mut self, legal: Vec<Action>, events: Vec<String>) -> Self {
        self._legal_actions = legal;
        self.events = events;
        self.river_events.clear();
        self
    }

    /// Validate incremental messages even when a separate river history is present.
    pub fn all_events(&self) -> impl Iterator<Item = &String> {
        self.events.iter().chain(&self.river_events)
    }

    /// Borrow the whole public river if provided, otherwise the host's event list.
    pub fn public_events(&self) -> &[String] {
        if self.river_events.is_empty() { &self.events } else { &self.river_events }
    }
}
