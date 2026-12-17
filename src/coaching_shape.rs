//! Read-only, one-draw coaching geometry. This never scores or selects a CPU action.
use crate::opponent_value::public_visible_type_counts;
use riichienv_core::{
    hand_evaluator::HandEvaluator, observation::Observation, shanten::calculate_shanten,
};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CoachingShapeProjection {
    pub shanten: i32,
    pub good_shape_draws: u16,
    pub tenpai_draws: u16,
    pub current_good_shape: Option<bool>,
}

/// Conditional share of *public unseen copies* that admit a good legal tenpai
/// after the next improving draw and one discard. It is route availability,
/// not a calibrated win probability or a claim about the live wall.
pub(crate) fn project(
    observation: &Observation,
    hand: &[u32],
    initial_discard: u32,
    legal_ron: impl Fn(&Observation, &[u32], u8) -> bool,
) -> Option<CoachingShapeProjection> {
    let shanten = calculate_shanten(hand);
    if !(0..=1).contains(&shanten) {
        return None;
    }
    let player = usize::from(observation.player_id);
    let mut future = observation.clone();
    future.hands[player] = hand.to_vec();
    future.record_simulated_discard(player, initial_discard);
    if shanten == 0 {
        let good = good_wait(&future, hand, &legal_ron);
        return Some(CoachingShapeProjection {
            shanten,
            good_shape_draws: 0,
            tenpai_draws: 0,
            current_good_shape: Some(good),
        });
    }
    let visible = public_visible_type_counts(observation);
    let mut good_shape_draws = 0;
    let mut tenpai_draws = 0;
    for draw in 0..34u8 {
        let remaining = 4u8.saturating_sub(visible[usize::from(draw)]);
        if remaining == 0 {
            continue;
        }
        let mut drawn = hand.to_vec();
        drawn.push(u32::from(draw * 4 + 1)); // ordinary five, no invented red bonus
        let mut found_tenpai = false;
        let mut found_good = false;
        let mut seen = [false; 34];
        for index in 0..drawn.len() {
            let discard_type = (drawn[index] / 4) as usize;
            if seen[discard_type] {
                continue;
            }
            seen[discard_type] = true;
            let mut tenpai = drawn.clone();
            let discarded = tenpai.remove(index);
            if calculate_shanten(&tenpai) != 0 {
                continue;
            }
            found_tenpai = true;
            let mut continuation = future.clone();
            continuation.hands[player] = tenpai.clone();
            continuation.record_simulated_discard(player, discarded);
            // The drawn copy and the subsequent discard must both remain seen.
            // They are represented by the hand + future river, without subtraction.
            if good_wait(&continuation, &tenpai, &legal_ron) {
                found_good = true;
                break;
            }
        }
        if found_tenpai {
            tenpai_draws += u16::from(remaining);
        }
        if found_good {
            good_shape_draws += u16::from(remaining);
        }
    }
    Some(CoachingShapeProjection {
        shanten,
        good_shape_draws,
        tenpai_draws,
        current_good_shape: None,
    })
}

fn good_wait(
    observation: &Observation,
    hand: &[u32],
    legal_ron: &impl Fn(&Observation, &[u32], u8) -> bool,
) -> bool {
    let player = usize::from(observation.player_id);
    let evaluator = HandEvaluator::new(
        hand.iter().map(|&t| t as u8).collect(),
        observation.melds[player].clone(),
    );
    let waits = evaluator.get_waits_u8();
    // A discarded member of the *whole* wait makes every ron route furiten.
    if waits.iter().any(|wait| {
        observation
            .furiten_discards(player)
            .any(|tile| tile / 4 == u32::from(*wait))
    }) {
        return false;
    }
    let visible = public_visible_type_counts(observation);
    let live_legal: Vec<u8> = waits
        .into_iter()
        .filter(|&wait| visible[usize::from(wait)] < 4 && legal_ron(observation, hand, wait))
        .collect();
    if live_legal.len() >= 3 {
        return true;
    } // three or more live legal wait types
    if live_legal.len() < 2 {
        return false;
    }
    let mut counts = evaluator.hand.counts;
    for suit in 0..3 {
        for first in 1..=6 {
            // 23..78 blocks; exclude 12 and 89 edge waits
            let a = suit * 9 + first;
            let b = a + 1;
            if counts[a] == 0
                || counts[b] == 0
                || !live_legal.contains(&((a - 1) as u8))
                || !live_legal.contains(&((b + 1) as u8))
            {
                continue;
            }
            counts[a] -= 1;
            counts[b] -= 1;
            let good = complete_melds_and_pair(&mut counts, false);
            counts[a] += 1;
            counts[b] += 1;
            if good {
                return true;
            }
        }
    }
    false
}

fn complete_melds_and_pair(counts: &mut [u8; 34], pair_used: bool) -> bool {
    let Some(i) = counts.iter().position(|&c| c > 0) else {
        return pair_used;
    };
    if !pair_used && counts[i] >= 2 {
        counts[i] -= 2;
        let ok = complete_melds_and_pair(counts, true);
        counts[i] += 2;
        if ok {
            return true;
        }
    }
    if counts[i] >= 3 {
        counts[i] -= 3;
        let ok = complete_melds_and_pair(counts, pair_used);
        counts[i] += 3;
        if ok {
            return true;
        }
    }
    if i < 27 && i % 9 <= 6 && counts[i + 1] > 0 && counts[i + 2] > 0 {
        for j in i..=i + 2 {
            counts[j] -= 1;
        }
        let ok = complete_melds_and_pair(counts, pair_used);
        for j in i..=i + 2 {
            counts[j] += 1;
        }
        if ok {
            return true;
        }
    }
    false
}
