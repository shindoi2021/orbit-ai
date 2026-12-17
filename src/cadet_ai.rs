//! Earth-only Lv.0: matches pairs and neighbouring tiles, with no search,
//! opponent reading, wall inference, placement strategy or scoring model.
use riichienv_core::action::{Action, ActionType};
use riichienv_core::observation::Observation;

pub(crate) fn choose(observation: &Observation) -> Option<Action> {
    let actions = observation.legal_actions_method();
    for kind in [ActionType::Tsumo, ActionType::Ron, ActionType::Riichi] {
        if let Some(action) = actions.iter().find(|action| action.action_type == kind) {
            return Some(action.clone());
        }
    }
    // Calling a dragon or own/round wind triplet is the one open-hand idea
    // the cadets know. They do not consider chi, kan, value or defence.
    if let Some(action) = actions.iter().find(|action| {
        action.action_type == ActionType::Pon
            && action.tile.is_some_and(|tile| {
                let kind = tile / 4;
                kind >= 31
                    || kind == 27 + observation.round_wind
                    || kind == 27 + (observation.player_id + 4 - observation.oya) % 4
            })
    }) {
        return Some(action.clone());
    }
    let mut counts = [0u8; 34];
    for &tile in &observation.hands[observation.player_id as usize] {
        counts[tile as usize / 4] += 1;
    }
    actions
        .iter()
        .filter(|action| action.action_type == ActionType::Discard)
        .min_by_key(|action| {
            let tile = action.tile.unwrap_or(0);
            let kind = usize::from(tile / 4);
            let mut connection = i32::from(counts[kind].saturating_sub(1)) * 4;
            if kind < 27 {
                let rank = kind % 9;
                if rank > 0 {
                    connection += i32::from(counts[kind - 1].min(1)) * 2;
                }
                if rank < 8 {
                    connection += i32::from(counts[kind + 1].min(1)) * 2;
                }
            }
            // Stable physical-tile order makes replay exact. No unseen tiles
            // or random weakness injection can change the dealt wall.
            (connection, tile)
        })
        .cloned()
        .or_else(|| {
            actions
                .iter()
                .find(|action| action.action_type == ActionType::Pass)
                .cloned()
        })
        .or_else(|| actions.first().cloned())
}
