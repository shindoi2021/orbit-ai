//! Finite wait-shape inference shared by product safety and validation.
//!
//! This module separates three claims that must not be conflated:
//! - a route is physically impossible from public copy counts;
//! - a route can form, but its whole wait is furiten;
//! - a route remains possible, but the target's discard order makes it less likely.
//!
//! Exact impossibility is part of the shipping safety policy.  The probabilistic
//! route and discard-order weights remain validation-only until they improve on
//! development, validation, and fresh replay groups.

use serde::Serialize;

use crate::opponent_value::HandReadEvidence;

const YAOCHU: [u8; 13] = [0, 8, 9, 17, 18, 26, 27, 28, 29, 30, 31, 32, 33];

/// Exact, public-copy-count feasibility of the principal ron routes.
///
/// `false` is a proof that no concealed hand following that route can exist.
/// `true` only means that at least one hand is physically possible; it is not
/// a claim that the opponent actually holds it.  This asymmetry lets product
/// code turn only fully disproved tiles into a 0% ron probability.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RonRouteFeasibility {
    pub tanki: bool,
    pub shanpon: bool,
    pub sequence: bool,
    pub chiitoitsu: bool,
    pub kokushi_single: bool,
    pub kokushi_thirteen_sided: bool,
}

/// Explainable discard-order observations. None of these is a proof: duplicate
/// copies and later redraws can recreate every ordinary shape, so they may only
/// change likelihood after exact route feasibility has been established.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiscardOrderSignals {
    pub declaration_matagi: bool,
    pub recent_matagi: bool,
    pub early_urasuji: bool,
    pub early_outside: bool,
    pub ordered_aida_yonken: bool,
    pub both_adjacent_tedashi: bool,
    pub recent_required_component_release: bool,
    pub consecutive_required_component_release: bool,
}

pub(crate) fn discard_order_signals(
    evidence: &HandReadEvidence,
    candidate: u8,
) -> DiscardOrderSignals {
    if candidate >= 27 {
        return DiscardOrderSignals::default();
    }
    let cutoff = evidence
        .riichi_discard_index
        .unwrap_or_else(|| evidence.discards.len().saturating_sub(1));
    let tedashi = evidence
        .discards
        .iter()
        .copied()
        .enumerate()
        .filter(|(index, _)| {
            *index <= cutoff
                && !evidence
                    .tsumogiri_flags
                    .get(*index)
                    .copied()
                    .unwrap_or(false)
        })
        .collect::<Vec<_>>();
    let declaration_matagi = evidence
        .riichi_discard_index
        .filter(|index| {
            !evidence
                .tsumogiri_flags
                .get(*index)
                .copied()
                .unwrap_or(false)
        })
        .and_then(|index| evidence.discards.get(index))
        .is_some_and(|&discard| is_matagi_target(discard, candidate));
    let recent_matagi = tedashi
        .iter()
        .rev()
        .take(3)
        .any(|(_, discard)| is_matagi_target(*discard, candidate));
    let early_urasuji = tedashi
        .iter()
        .take_while(|(index, _)| *index <= 5)
        .any(|(_, discard)| is_urasuji_target(*discard, candidate));
    let early_outside = tedashi
        .iter()
        .take_while(|(index, _)| *index <= 5)
        .any(|(_, discard)| is_outside_of(candidate, *discard));
    let ordered_aida_yonken = tedashi.windows(2).any(|pair| {
        let first = pair[0].1;
        let second = pair[1].1;
        if first >= 27 || second >= 27 || first / 9 != second / 9 {
            return false;
        }
        let first_rank = first % 9 + 1;
        let second_rank = second % 9 + 1;
        let candidate_rank = candidate % 9 + 1;
        let first_is_outer = matches!(first_rank, 1 | 2 | 8 | 9);
        first_is_outer
            && first_rank.abs_diff(second_rank) == 5
            && candidate / 9 == first / 9
            && matches!(candidate_rank, rank if rank == first_rank.min(second_rank) + 1 || rank == first_rank.min(second_rank) + 4)
    });

    let left = candidate.saturating_sub(1);
    let right = candidate + 1;
    let both_adjacent_tedashi = candidate % 9 > 0
        && candidate % 9 < 8
        && [left, right]
            .into_iter()
            .all(|tile| tedashi.iter().any(|(_, discard)| *discard == tile));

    let mut component_pairs = Vec::new();
    for_each_sequence_route(candidate, |route| {
        if let WaitRoute::Sequence { first, second, .. } = route {
            component_pairs.push((first, second));
        }
    });
    let recent_required_component_release = tedashi.iter().rev().take(3).any(|(_, discard)| {
        component_pairs
            .iter()
            .any(|&(first, second)| *discard == first || *discard == second)
    });
    let consecutive_required_component_release = tedashi.windows(2).any(|pair| {
        component_pairs.iter().any(|&(first, second)| {
            (pair[0].1 == first && pair[1].1 == second)
                || (pair[0].1 == second && pair[1].1 == first)
        })
    });
    DiscardOrderSignals {
        declaration_matagi,
        recent_matagi,
        early_urasuji,
        early_outside,
        ordered_aida_yonken,
        both_adjacent_tedashi,
        recent_required_component_release,
        consecutive_required_component_release,
    }
}

/// A bounded, auditable candidate prior built from the named signals above.
/// Coefficients are intentionally small; replay splits choose only the global
/// strength, and no coefficient can turn a possible route into an impossible
/// one or revive a route whose exact feasibility is zero.
pub(crate) fn discard_order_multiplier(
    evidence: &HandReadEvidence,
    candidate: u8,
    strength: f64,
) -> f64 {
    let signals = discard_order_signals(evidence, candidate);
    let mut log_weight = 0.0;
    log_weight += if signals.declaration_matagi {
        0.18
    } else {
        0.0
    };
    log_weight += if signals.recent_matagi && !signals.declaration_matagi {
        0.10
    } else {
        0.0
    };
    log_weight += if signals.early_urasuji { 0.06 } else { 0.0 };
    log_weight += if signals.ordered_aida_yonken {
        0.12
    } else {
        0.0
    };
    log_weight -= if signals.early_outside { 0.05 } else { 0.0 };
    log_weight -= if signals.both_adjacent_tedashi {
        0.12
    } else {
        0.0
    };
    log_weight -= if signals.recent_required_component_release {
        0.08
    } else {
        0.0
    };
    log_weight -= if signals.consecutive_required_component_release {
        0.14
    } else {
        0.0
    };
    (log_weight * strength.clamp(0.0, 2.0))
        .exp()
        .clamp(0.65, 1.45)
}

fn is_matagi_target(discarded: u8, candidate: u8) -> bool {
    discarded < 27
        && candidate < 27
        && discarded / 9 == candidate / 9
        && matches!(discarded.abs_diff(candidate), 1 | 2)
}

fn is_outside_of(candidate: u8, discarded: u8) -> bool {
    if candidate >= 27 || discarded >= 27 || candidate / 9 != discarded / 9 {
        return false;
    }
    let candidate_rank = candidate % 9 + 1;
    let discarded_rank = discarded % 9 + 1;
    (discarded_rank <= 5 && candidate_rank < discarded_rank)
        || (discarded_rank >= 5 && candidate_rank > discarded_rank)
}

fn is_urasuji_target(discarded: u8, candidate: u8) -> bool {
    if discarded >= 27 || candidate >= 27 || discarded / 9 != candidate / 9 {
        return false;
    }
    let rank = discarded % 9 + 1;
    let candidate_rank = candidate % 9 + 1;
    let targets: &[u8] = match rank {
        1 => &[2, 5],
        2 => &[3, 6],
        3 => &[4, 7],
        4 => &[5, 8],
        5 => &[1, 4, 6, 9],
        6 => &[2, 5],
        7 => &[3, 6],
        8 => &[4, 7],
        9 => &[5, 8],
        _ => &[],
    };
    targets.contains(&candidate_rank)
}

impl RonRouteFeasibility {
    pub(crate) fn any(self) -> bool {
        self.tanki
            || self.shanpon
            || self.sequence
            || self.chiitoitsu
            || self.kokushi_single
            || self.kokushi_thirteen_sided
    }

    pub(crate) fn kokushi_only(self) -> bool {
        (self.kokushi_single || self.kokushi_thirteen_sided)
            && !self.tanki
            && !self.shanpon
            && !self.sequence
            && !self.chiitoitsu
    }
}

/// Other terminal/honor types that a kokushi single-wait hypothesis would
/// need, but which are already completely accounted for in public knowledge.
/// The proposed winning tile is deliberately excluded: the discard itself may
/// be the fourth visible copy and can still fill kokushi's one missing type.
pub(crate) fn kokushi_blocking_yaochu(evidence: &HandReadEvidence, winning_tile: u8) -> Vec<u8> {
    if !is_terminal_or_honor(winning_tile) {
        return Vec::new();
    }
    YAOCHU
        .iter()
        .copied()
        .filter(|&tile| tile != winning_tile)
        .filter(|&tile| evidence.available[usize::from(tile)] == 0)
        .collect()
}

/// Proves which complete-hand families can ron on `winning_tile`.
///
/// The candidate tile is public (normally in Orbit's hand), so `available`
/// counts only copies the target may already hold.  Every standard route also
/// has to be extendable to the target's remaining concealed melds and pair.
/// Permanent furiten is applied to waits intrinsic to the route: the proposed
/// tile, the other shanpon tile, the other side of a ryanmen, and all thirteen
/// kokushi tiles for the thirteen-sided wait.
pub(crate) fn ron_route_feasibility(
    evidence: &HandReadEvidence,
    winning_tile: u8,
) -> RonRouteFeasibility {
    route_feasibility(evidence, winning_tile, true)
}

fn route_feasibility(
    evidence: &HandReadEvidence,
    winning_tile: u8,
    require_ron_eligible: bool,
) -> RonRouteFeasibility {
    if winning_tile >= 34
        || evidence.meld_count > 4
        || (require_ron_eligible && evidence.has_furiten_discard(winning_tile))
    {
        return RonRouteFeasibility::default();
    }
    let concealed_melds = 4usize.saturating_sub(usize::from(evidence.meld_count));
    let expected_slots = concealed_melds.saturating_mul(3).saturating_add(1);
    if usize::from(evidence.concealed_slots) != expected_slots {
        return RonRouteFeasibility::default();
    }

    let mut result = RonRouteFeasibility::default();

    // Tanki: the pre-ron hand contains one copy of the winning tile and all
    // remaining concealed groups are complete melds.
    let mut capacity = evidence.available;
    if take_tile(&mut capacity, winning_tile, 1) {
        result.tanki = can_select_melds(&mut capacity, concealed_melds, 0);
    }

    // Shanpon: two copies of the winning tile plus a different pair.  The
    // other pair is also a winning tile, so a river copy makes that particular
    // hypothesis furiten.
    if concealed_melds >= 1 {
        let mut base = evidence.available;
        if take_tile(&mut base, winning_tile, 2) {
            for pair in 0..34u8 {
                if pair == winning_tile
                    || (require_ron_eligible && evidence.has_furiten_discard(pair))
                {
                    continue;
                }
                let mut capacity = base;
                if take_tile(&mut capacity, pair, 2)
                    && can_select_melds(&mut capacity, concealed_melds - 1, 0)
                {
                    result.shanpon = true;
                    break;
                }
            }
        }
    }

    // Sequence completion: reserve the two concealed components, then prove
    // that a pair and every other concealed meld can coexist with them.
    if concealed_melds >= 1 && winning_tile < 27 {
        for_each_sequence_route(winning_tile, |route| {
            if result.sequence {
                return;
            }
            let WaitRoute::Sequence {
                first,
                second,
                alternate_wait,
                ..
            } = route
            else {
                return;
            };
            if require_ron_eligible
                && alternate_wait.is_some_and(|tile| evidence.has_furiten_discard(tile))
            {
                return;
            }
            let mut base = evidence.available;
            if !take_tile(&mut base, first, 1) || !take_tile(&mut base, second, 1) {
                return;
            }
            for pair in 0..34u8 {
                let mut capacity = base;
                if take_tile(&mut capacity, pair, 2)
                    && can_select_melds(&mut capacity, concealed_melds - 1, 0)
                {
                    result.sequence = true;
                    break;
                }
            }
        });
    }

    if evidence.meld_count == 0 {
        // Chiitoitsu: the pre-ron hand has one winning tile and six distinct
        // pairs.  No discard other than the winning tile is part of this wait.
        if evidence.available[usize::from(winning_tile)] >= 1 {
            let pair_types = (0..34u8)
                .filter(|&tile| tile != winning_tile)
                .filter(|&tile| evidence.available[usize::from(tile)] >= 2)
                .count();
            result.chiitoitsu = pair_types >= 6;
        }

        if is_terminal_or_honor(winning_tile) {
            // Kokushi single wait: x is the one missing type.  Every other
            // yaochu must exist and one of those twelve must supply the pair.
            result.kokushi_single = YAOCHU
                .iter()
                .copied()
                .filter(|&tile| tile != winning_tile)
                .all(|tile| evidence.available[usize::from(tile)] >= 1)
                && YAOCHU
                    .iter()
                    .copied()
                    .any(|tile| tile != winning_tile && evidence.available[usize::from(tile)] >= 2);

            // Thirteen-sided kokushi needs one concealed copy of every yaochu.
            // Its wait contains all thirteen, so any yaochu in the river makes
            // the whole route permanently furiten.
            result.kokushi_thirteen_sided = YAOCHU
                .iter()
                .copied()
                .all(|tile| evidence.available[usize::from(tile)] >= 1)
                && (!require_ron_eligible
                    || !evidence
                        .furiten_discards()
                        .any(|discard| YAOCHU.contains(discard)));
        }
    }
    result
}

fn take_tile(capacity: &mut [u8; 34], tile: u8, copies: u8) -> bool {
    let Some(value) = capacity.get_mut(usize::from(tile)) else {
        return false;
    };
    if *value < copies {
        return false;
    }
    *value -= copies;
    true
}

/// Selects any multiset of complete melds from the remaining public capacity.
/// Canonical group order removes permutation duplicates; depth never exceeds 4.
fn can_select_melds(capacity: &mut [u8; 34], needed: usize, first_group: usize) -> bool {
    if needed == 0 {
        return true;
    }
    if capacity
        .iter()
        .map(|&count| usize::from(count))
        .sum::<usize>()
        < needed * 3
    {
        return false;
    }
    const GROUP_COUNT: usize = 34 + 3 * 7;
    for group in first_group..GROUP_COUNT {
        let tiles = if group < 34 {
            [group as u8, group as u8, group as u8]
        } else {
            let sequence = group - 34;
            let first = (sequence / 7 * 9 + sequence % 7) as u8;
            [first, first + 1, first + 2]
        };
        let required = if tiles[0] == tiles[1] {
            [(tiles[0], 3), (34, 0), (34, 0)]
        } else {
            [(tiles[0], 1), (tiles[1], 1), (tiles[2], 1)]
        };
        if required
            .iter()
            .any(|&(tile, copies)| copies > 0 && capacity[usize::from(tile)] < copies)
        {
            continue;
        }
        for tile in tiles {
            capacity[usize::from(tile)] -= 1;
        }
        if can_select_melds(capacity, needed - 1, group) {
            for tile in tiles {
                capacity[usize::from(tile)] += 1;
            }
            return true;
        }
        for tile in tiles {
            capacity[usize::from(tile)] += 1;
        }
    }
    false
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum SequenceWaitKind {
    Ryanmen,
    Kanchan,
    Penchan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub(crate) enum WaitRoute {
    Tanki,
    Shanpon,
    Chiitoitsu,
    Kokushi,
    Sequence {
        first: u8,
        second: u8,
        alternate_wait: Option<u8>,
        wait_kind: SequenceWaitKind,
    },
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FiniteWaitParameters {
    /// Maximum likelihood loss after a required component was released.
    pub component_release_penalty: f64,
    /// Maximum loss when a hand discard rejected a demonstrably wider block.
    pub counterfactual_penalty: f64,
}

pub(crate) const FINITE_WAIT_STRUCTURE_ONLY: FiniteWaitParameters = FiniteWaitParameters {
    component_release_penalty: 0.0,
    counterfactual_penalty: 0.0,
};

pub(crate) const FINITE_WAIT_CONSERVATIVE: FiniteWaitParameters = FiniteWaitParameters {
    component_release_penalty: 0.18,
    counterfactual_penalty: 0.10,
};

pub(crate) const FINITE_WAIT_BALANCED: FiniteWaitParameters = FiniteWaitParameters {
    component_release_penalty: 0.30,
    counterfactual_penalty: 0.18,
};

pub(crate) const FINITE_WAIT_STRONG: FiniteWaitParameters = FiniteWaitParameters {
    component_release_penalty: 0.46,
    counterfactual_penalty: 0.30,
};

/// Enumerates every minimal standard wait route completed by `winning_tile`.
/// Special closed-hand routes are included separately so callers never treat
/// "standard sequence/pair" as exhaustive for chiitoitsu or kokushi.
pub(crate) fn enumerate_wait_routes(winning_tile: u8) -> Vec<WaitRoute> {
    if winning_tile >= 34 {
        return Vec::new();
    }
    let mut routes = vec![WaitRoute::Tanki, WaitRoute::Shanpon];
    if winning_tile < 27 {
        for_each_sequence_route(winning_tile, |route| routes.push(route));
    }
    routes.push(WaitRoute::Chiitoitsu);
    if is_terminal_or_honor(winning_tile) {
        routes.push(WaitRoute::Kokushi);
    }
    routes
}

/// Examples for coaching, not a new risk model. Check each concrete sequence
/// against the same public capacities and river used by shipping safety.
/// Possible does not mean held, nor does enumeration assign probabilities.
pub(crate) fn coaching_wait_routes(
    evidence: &HandReadEvidence,
    winning_tile: u8,
) -> Vec<WaitRoute> {
    let feasible = ron_route_feasibility(evidence, winning_tile);
    if !feasible.any() {
        return Vec::new();
    }
    let concealed_melds = 4usize.saturating_sub(usize::from(evidence.meld_count));
    let mut routes = Vec::new();
    for_each_sequence_route(winning_tile, |route| {
        if winning_tile >= 27 || !feasible.sequence || concealed_melds == 0 {
            return;
        }
        if let WaitRoute::Sequence {
            first,
            second,
            alternate_wait,
            ..
        } = route
        {
            if alternate_wait.is_some_and(|tile| evidence.has_furiten_discard(tile)) {
                return;
            }
            let mut base = evidence.available;
            if !take_tile(&mut base, first, 1) || !take_tile(&mut base, second, 1) {
                return;
            }
            for pair in 0..34u8 {
                let mut capacity = base;
                if take_tile(&mut capacity, pair, 2)
                    && can_select_melds(&mut capacity, concealed_melds - 1, 0)
                {
                    routes.push(route);
                    break;
                }
            }
        }
    });
    if feasible.shanpon {
        routes.push(WaitRoute::Shanpon);
    }
    if feasible.tanki {
        routes.push(WaitRoute::Tanki);
    }
    if feasible.chiitoitsu {
        routes.push(WaitRoute::Chiitoitsu);
    }
    // Do not distract from ordinary waits with an always-possible rare hand.
    if feasible.kokushi_only() {
        routes.push(WaitRoute::Kokushi);
    }
    routes
}

/// Relative membership support for a tile being in the target's wait.
///
/// `expected_counts` is the public-information marginal holding posterior.
/// Copy-count impossibilities remain exact; discard-order evidence is always
/// a bounded soft likelihood because a component can be drawn again later.
pub(crate) fn wait_membership_support(
    evidence: &HandReadEvidence,
    expected_counts: &[f64; 34],
    winning_tile: u8,
    tanyao_probability: f64,
    parameters: FiniteWaitParameters,
    require_ron_eligible_route: bool,
) -> f64 {
    if winning_tile >= 34 {
        return 0.0;
    }
    if require_ron_eligible_route && evidence.has_furiten_discard(winning_tile) {
        return 0.0;
    }

    let feasibility = route_feasibility(evidence, winning_tile, require_ron_eligible_route);
    if !feasibility.any() {
        return 0.0;
    }

    let tanki = if feasibility.tanki {
        route_component_probability(evidence, expected_counts, winning_tile, 1)
            * component_history_compatibility(
                evidence,
                expected_counts,
                winning_tile,
                parameters.component_release_penalty,
            )
    } else {
        0.0
    };
    let shanpon = if feasibility.shanpon {
        route_component_probability(evidence, expected_counts, winning_tile, 2)
            * component_history_compatibility(
                evidence,
                expected_counts,
                winning_tile,
                parameters.component_release_penalty,
            )
    } else {
        0.0
    };

    // Tanki and shanpon are different hand families, not two independent
    // probabilities that may simply be added at full strength.
    let mut pair_support = tanki * 0.62 + shanpon * 0.38;
    if feasibility.chiitoitsu {
        // Chiitoitsu shares the one-copy requirement with tanki.  It adds only
        // a small route prior rather than duplicating all tanki mass.
        pair_support += tanki * 0.055;
    }

    if winning_tile >= 27 {
        return pair_support.max(kokushi_support(
            evidence,
            expected_counts,
            winning_tile,
            parameters.component_release_penalty,
            feasibility,
        ));
    }

    let mut sequence_support = 0.0;
    for_each_sequence_route(winning_tile, |route| {
        let WaitRoute::Sequence {
            first,
            second,
            alternate_wait,
            wait_kind,
        } = route
        else {
            return;
        };
        if !feasibility.sequence {
            return;
        }
        if require_ron_eligible_route
            && alternate_wait.is_some_and(|tile| evidence.has_furiten_discard(tile))
        {
            return;
        }
        let first_probability = route_component_probability(evidence, expected_counts, first, 1);
        let second_probability = route_component_probability(evidence, expected_counts, second, 1);
        if first_probability <= f64::EPSILON || second_probability <= f64::EPSILON {
            return;
        }
        let history = component_history_compatibility(
            evidence,
            expected_counts,
            first,
            parameters.component_release_penalty,
        ) * component_history_compatibility(
            evidence,
            expected_counts,
            second,
            parameters.component_release_penalty,
        );
        let counterfactual = if wait_kind == SequenceWaitKind::Kanchan {
            kanchan_counterfactual_compatibility(
                evidence,
                expected_counts,
                winning_tile,
                first,
                second,
                tanyao_probability,
                parameters.counterfactual_penalty,
            )
        } else {
            1.0
        };
        // A route with an additional live winning tile is intrinsically more
        // likely to survive ordinary efficiency choices.  The wait breadth is
        // counted once here; callers separately multiply by the number of live
        // copies of the proposed winning tile when scoring wall waits.
        let breadth = alternate_wait.map_or(0.72, |tile| {
            0.72 + 0.28 * f64::from(evidence.available[usize::from(tile)]) / 4.0
        });
        sequence_support +=
            first_probability * second_probability * history * counterfactual * breadth;
    });

    // Preserve the production model's broad sequence/pair mixture while
    // replacing its unlabelled component product with explicit finite routes.
    let ordinary = sequence_support * 0.78 + pair_support * 0.22;
    ordinary.max(kokushi_support(
        evidence,
        expected_counts,
        winning_tile,
        parameters.component_release_penalty,
        feasibility,
    ))
}

fn for_each_sequence_route(mut winning_tile: u8, mut visit: impl FnMut(WaitRoute)) {
    if winning_tile >= 27 {
        return;
    }
    let suit_start = winning_tile / 9 * 9;
    winning_tile %= 9;
    let rank = winning_tile + 1;

    if rank >= 3 {
        let first_rank = rank - 2;
        let second_rank = rank - 1;
        let alternate_wait = (rank >= 4).then(|| suit_start + rank - 4);
        visit(WaitRoute::Sequence {
            first: suit_start + first_rank - 1,
            second: suit_start + second_rank - 1,
            alternate_wait,
            wait_kind: if rank == 3 {
                SequenceWaitKind::Penchan
            } else {
                SequenceWaitKind::Ryanmen
            },
        });
    }
    if (2..=8).contains(&rank) {
        visit(WaitRoute::Sequence {
            first: suit_start + rank - 2,
            second: suit_start + rank,
            alternate_wait: None,
            wait_kind: SequenceWaitKind::Kanchan,
        });
    }
    if rank <= 7 {
        let first_rank = rank + 1;
        let second_rank = rank + 2;
        let alternate_wait = (rank <= 6).then_some(suit_start + rank + 2);
        visit(WaitRoute::Sequence {
            first: suit_start + first_rank - 1,
            second: suit_start + second_rank - 1,
            alternate_wait,
            wait_kind: if rank == 7 {
                SequenceWaitKind::Penchan
            } else {
                SequenceWaitKind::Ryanmen
            },
        });
    }
}

fn route_component_probability(
    evidence: &HandReadEvidence,
    expected_counts: &[f64; 34],
    tile_type: u8,
    required_copies: u8,
) -> f64 {
    let index = usize::from(tile_type);
    let available = evidence.available[index];
    if available < required_copies || required_copies == 0 {
        return 0.0;
    }
    let allocation_probability = (expected_counts[index] / f64::from(available)).clamp(0.0, 1.0);
    let p0 = (1.0 - allocation_probability).powi(i32::from(available));
    if required_copies == 1 {
        return 1.0 - p0;
    }
    let p1 = f64::from(available)
        * allocation_probability
        * (1.0 - allocation_probability).powi(i32::from(available.saturating_sub(1)));
    (1.0 - p0 - p1).clamp(0.0, 1.0)
}

fn component_history_compatibility(
    evidence: &HandReadEvidence,
    expected_counts: &[f64; 34],
    tile_type: u8,
    maximum_penalty: f64,
) -> f64 {
    if maximum_penalty <= f64::EPSILON || evidence.discards.is_empty() {
        return 1.0;
    }
    let Some((index, tsumogiri)) = evidence
        .discards
        .iter()
        .enumerate()
        .rev()
        .find(|(_, discard)| **discard == tile_type)
        .map(|(index, _)| {
            (
                index,
                evidence
                    .tsumogiri_flags
                    .get(index)
                    .copied()
                    .unwrap_or(false),
            )
        })
    else {
        return 1.0;
    };

    let turns_after = evidence.discards.len().saturating_sub(index + 1);
    let unseen_total: u32 = evidence
        .available
        .iter()
        .map(|&count| u32::from(count))
        .sum();
    let draw_probability = if unseen_total == 0 {
        0.0
    } else {
        f64::from(evidence.available[usize::from(tile_type)]) / f64::from(unseen_total)
    };
    let rebuilt = 1.0 - (1.0 - draw_probability).powi(turns_after.min(i32::MAX as usize) as i32);
    let one = route_component_probability(evidence, expected_counts, tile_type, 1);
    let two = route_component_probability(evidence, expected_counts, tile_type, 2);
    let duplicate_backup = if one > f64::EPSILON {
        (two / one).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let recovery = duplicate_backup + (1.0 - duplicate_backup) * rebuilt;
    let recency = (index + 1) as f64 / evidence.discards.len() as f64;
    let observation_strength = if tsumogiri { 0.45 } else { 1.0 };
    (1.0 - maximum_penalty.clamp(0.0, 0.80) * observation_strength * recency * (1.0 - recovery))
        .clamp(0.32, 1.0)
}

fn kanchan_counterfactual_compatibility(
    evidence: &HandReadEvidence,
    expected_counts: &[f64; 34],
    winning_tile: u8,
    first: u8,
    second: u8,
    tanyao_probability: f64,
    maximum_penalty: f64,
) -> f64 {
    if maximum_penalty <= f64::EPSILON {
        return 1.0;
    }
    let suit_start = winning_tile / 9 * 9;
    let rank = winning_tile % 9 + 1;
    let mut compatibility = 1.0;
    let candidates = [
        (rank >= 4).then_some((suit_start + rank - 3, suit_start + rank - 4, first)),
        (rank <= 6).then_some((suit_start + rank + 1, suit_start + rank + 2, second)),
    ];
    for (alternative, other_wait, shared_component) in candidates.into_iter().flatten() {
        let Some((index, _)) =
            evidence
                .discards
                .iter()
                .enumerate()
                .rev()
                .find(|(index, discard)| {
                    **discard == alternative
                        && !evidence
                            .tsumogiri_flags
                            .get(*index)
                            .copied()
                            .unwrap_or(false)
                })
        else {
            continue;
        };
        let live_extra_wait = f64::from(evidence.available[usize::from(other_wait)]) / 4.0;
        if live_extra_wait <= f64::EPSILON {
            continue;
        }
        let coexisted = route_component_probability(evidence, expected_counts, shared_component, 1);
        let recency = (index + 1) as f64 / evidence.discards.len().max(1) as f64;
        let dora_adjustment = if evidence.dora_types.contains(&alternative) {
            1.18
        } else if evidence.dora_types.contains(&first) || evidence.dora_types.contains(&second) {
            0.78
        } else {
            1.0
        };
        let loses_tanyao_on_extra_wait = is_terminal_or_honor(other_wait);
        let yaku_adjustment = if loses_tanyao_on_extra_wait {
            1.0 - 0.55 * tanyao_probability.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let loss = maximum_penalty.clamp(0.0, 0.65)
            * live_extra_wait
            * coexisted
            * recency.powi(2)
            * dora_adjustment
            * yaku_adjustment;
        compatibility *= 1.0 - loss.clamp(0.0, 0.65);
    }
    compatibility.clamp(0.35, 1.0)
}

fn kokushi_support(
    evidence: &HandReadEvidence,
    expected_counts: &[f64; 34],
    winning_tile: u8,
    component_release_penalty: f64,
    feasibility: RonRouteFeasibility,
) -> f64 {
    if !feasibility.kokushi_single && !feasibility.kokushi_thirteen_sided {
        return 0.0;
    }
    let mut single_wait = 1.0;
    let mut no_duplicate = 1.0;
    for tile_type in YAOCHU {
        if tile_type != winning_tile {
            single_wait *= route_component_probability(evidence, expected_counts, tile_type, 1)
                * component_history_compatibility(
                    evidence,
                    expected_counts,
                    tile_type,
                    component_release_penalty,
                );
            no_duplicate *=
                1.0 - route_component_probability(evidence, expected_counts, tile_type, 2);
        }
    }
    single_wait *= 1.0 - no_duplicate;
    let mut thirteen_sided = 1.0;
    for tile_type in YAOCHU {
        thirteen_sided *= route_component_probability(evidence, expected_counts, tile_type, 1)
            * component_history_compatibility(
                evidence,
                expected_counts,
                tile_type,
                component_release_penalty,
            );
    }
    // Both kokushi routes are real but rare enough that they must not dominate
    // the ordinary wait prior merely because many terminal types are unseen.
    (if feasibility.kokushi_thirteen_sided {
        thirteen_sided
    } else {
        0.0
    } + if feasibility.kokushi_single {
        single_wait * 0.35
    } else {
        0.0
    }) * 0.012
}

fn is_terminal_or_honor(tile_type: u8) -> bool {
    tile_type >= 27 || matches!(tile_type % 9 + 1, 1 | 9)
}
