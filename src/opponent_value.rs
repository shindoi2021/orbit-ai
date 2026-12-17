use std::cmp::Ordering;

use riichienv_core::observation::Observation;
use riichienv_core::score::calculate_score;
use riichienv_core::types::MeldType;
use serde::{Deserialize, Serialize};

use crate::strategy_context::{
    MatchContext, deal_in_consequence, deal_in_consequence_for_points, rank_of,
    situation_axis_weights,
};

const MAX_HAN: usize = 12;

/// Match-start input describing how consistently a player turns private
/// information into public actions. These values are never inferred or
/// mutated during a hand; only the concealed-tile belief changes.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OpponentProfile {
    pub strength: u8,
    pub tile_efficiency: u8,
    pub defense_literacy: u8,
    pub deception: u8,
    pub speed_bias: i8,
    pub value_bias: i8,
    #[serde(default)]
    pub call_bias: i8,
    #[serde(default)]
    pub safety_bias: i8,
    #[serde(default)]
    pub placement_bias: i8,
}

#[cfg_attr(not(test), allow(dead_code))]
impl OpponentProfile {
    pub(crate) const fn beginner() -> Self {
        Self {
            strength: 32,
            tile_efficiency: 35,
            defense_literacy: 24,
            deception: 2,
            speed_bias: 0,
            value_bias: 0,
            call_bias: 0,
            safety_bias: 0,
            placement_bias: 0,
        }
    }

    pub(crate) const fn standard() -> Self {
        Self {
            strength: 65,
            tile_efficiency: 68,
            defense_literacy: 60,
            deception: 6,
            speed_bias: 0,
            value_bias: 0,
            call_bias: 0,
            safety_bias: 0,
            placement_bias: 0,
        }
    }

    pub(crate) const fn advanced() -> Self {
        Self {
            strength: 78,
            tile_efficiency: 82,
            defense_literacy: 76,
            deception: 9,
            speed_bias: 0,
            value_bias: 0,
            call_bias: 0,
            safety_bias: 0,
            placement_bias: 0,
        }
    }

    pub(crate) const fn expert() -> Self {
        Self {
            strength: 92,
            tile_efficiency: 95,
            defense_literacy: 90,
            deception: 7,
            speed_bias: 0,
            value_bias: 0,
            call_bias: 0,
            safety_bias: 0,
            placement_bias: 0,
        }
    }

    pub(crate) const fn mortal_benchmark() -> Self {
        Self {
            strength: 100,
            tile_efficiency: 100,
            defense_literacy: 100,
            // The production coefficients were calibrated directly on this
            // model's actions, so any policy entropy is already present in the
            // calibration reference and must not be discounted a second time.
            deception: 0,
            speed_bias: 0,
            value_bias: 0,
            call_bias: 0,
            safety_bias: 0,
            placement_bias: 0,
        }
    }

    pub(crate) fn is_valid(self) -> bool {
        self.strength <= 100
            && self.tile_efficiency <= 100
            && self.defense_literacy <= 100
            && self.deception <= 100
            && (-100..=100).contains(&self.speed_bias)
            && (-100..=100).contains(&self.value_bias)
            && (-100..=100).contains(&self.call_bias)
            && (-100..=100).contains(&self.safety_bias)
            && (-100..=100).contains(&self.placement_bias)
    }

    fn action_reliability(self) -> f64 {
        let strength = f64::from(self.strength) / 100.0;
        let efficiency = f64::from(self.tile_efficiency) / 100.0;
        let deception = f64::from(self.deception) / 100.0;
        let precision = 0.54 * strength + 0.46 * efficiency;
        (0.24 + precision * 0.76) * (1.0 - deception * 0.34)
    }

    fn flush_intent_multiplier(self) -> f64 {
        let value_bias = f64::from(self.value_bias) / 100.0;
        let speed_bias = f64::from(self.speed_bias) / 100.0;
        (1.0 + value_bias * 0.22 - speed_bias * 0.10).clamp(0.76, 1.24)
    }
}

impl Default for OpponentProfile {
    fn default() -> Self {
        Self::standard()
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OpponentProfiles {
    pub seats: [OpponentProfile; 4],
}

impl OpponentProfiles {
    pub(crate) const fn product_defaults() -> Self {
        Self {
            seats: [
                OpponentProfile::standard(),
                OpponentProfile {
                    speed_bias: 8,
                    ..OpponentProfile::advanced()
                },
                OpponentProfile {
                    value_bias: 8,
                    ..OpponentProfile::advanced()
                },
                OpponentProfile {
                    defense_literacy: 84,
                    speed_bias: -4,
                    ..OpponentProfile::advanced()
                },
            ],
        }
    }

    pub(crate) fn profile(self, target: usize) -> OpponentProfile {
        self.seats.get(target).copied().unwrap_or_default()
    }

    pub(crate) fn is_valid(self) -> bool {
        self.seats.into_iter().all(OpponentProfile::is_valid)
    }
}

impl Default for OpponentProfiles {
    fn default() -> Self {
        Self::product_defaults()
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HandReadingParameters {
    pub flush_suited_gain: f64,
    pub flush_honor_gain: f64,
    pub flush_off_suit_discount: f64,
    pub discarded_tsumogiri_factor: f64,
    pub discarded_tedashi_base: f64,
    pub discarded_tedashi_recency: f64,
    pub adjacent_base: f64,
    pub adjacent_recency: f64,
    pub early_off_suit_gain: f64,
    pub same_suit_discard_penalty: f64,
    pub evidence_strength: f64,
    #[serde(skip_serializing_if = "is_false")]
    pub sequence_flush_reading: bool,
}

pub(crate) const PRODUCTION_HAND_READING_PARAMETERS: HandReadingParameters =
    HandReadingParameters {
        flush_suited_gain: 1.2,
        flush_honor_gain: 0.2,
        flush_off_suit_discount: 0.2,
        discarded_tsumogiri_factor: 0.9,
        discarded_tedashi_base: 0.7,
        discarded_tedashi_recency: 0.14,
        adjacent_base: 0.0,
        adjacent_recency: 0.0,
        early_off_suit_gain: 0.025,
        same_suit_discard_penalty: 0.1,
        evidence_strength: 1.0,
        sequence_flush_reading: false,
    };

fn is_false(value: &bool) -> bool {
    !*value
}

mod sequence_flush_reading;

pub(crate) const WAIT_SUPPORT_BLEND: f64 = 0.24;

#[derive(Clone, Debug)]
pub(crate) struct HandReadEvidence {
    pub available: [u8; 34],
    /// Capacity visible to all seats; unlike `available`, excludes the
    /// observer's concealed hand when interpreting an opponent's decisions.
    pub table_available: [u8; 34],
    pub concealed_slots: u8,
    pub meld_suits: Vec<u8>,
    pub meld_groups: Vec<Vec<u8>>,
    pub honor_meld: bool,
    pub meld_count: u8,
    pub has_chi: bool,
    pub discards: Vec<u8>,
    pub barrier_protected_discards: Vec<usize>,
    pub tsumogiri_flags: Vec<bool>,
    /// River index of the physical riichi declaration tile when known.
    pub riichi_discard_index: Option<usize>,
    pub dora_types: Vec<u8>,
    pub value_honor_types: Vec<u8>,
    /// Public match-state prior for this opponent. These remain soft weights;
    /// the river and meld evidence are always the primary observation.
    pub situation_speed_weight: f64,
    pub situation_value_weight: f64,
}

impl HandReadEvidence {
    pub fn furiten_discards(&self) -> impl Iterator<Item = &u8> {
        self.discards
            .iter()
            .enumerate()
            .filter(|(index, _)| !self.barrier_protected_discards.contains(index))
            .map(|(_, tile)| tile)
    }
    pub fn has_furiten_discard(&self, tile: u8) -> bool {
        self.furiten_discards().any(|&t| t == tile)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PointMass {
    pub probability: f64,
    pub points: i32,
}

#[derive(Clone, Debug)]

pub(crate) struct TileBelief {
    pub expected_counts: [f64; 34],
    pub flush_suit: Option<u8>,
    pub flush_probability: f64,
    pub pure_flush_probability: f64,
    pub all_triplets_probability: f64,
    pub yaku_intent: YakuIntentProbabilities,
}

#[derive(Clone, Copy, Debug, Default)]

pub(crate) struct YakuIntentProbabilities {
    pub tanyao: f64,
    pub outside_hand: f64,
    pub straight: f64,
    pub three_color: f64,
    pub seven_pairs: f64,
}

#[derive(Clone, Debug)]

pub(crate) struct OpponentBeliefSnapshot {
    /// Best calibrated per-opponent posterior, used for wait and value risk.
    pub beliefs: [TileBelief; 4],
    /// Globally conserved version, used only when all hidden destinations must
    /// share the same physical copies (live-wall and hidden-wall estimates).
    pub joint_opponent_counts: [[f64; 34]; 4],
    pub tactical: [OpponentTacticalBelief; 4],
    pub wait_support: [[f64; 34]; 4],
    /// Expected copies in the live wall. Unlike the old residual heuristic,
    /// these values share one globally conserved allocation with all three
    /// opponent hands and the dead wall.
    pub drawable_copies: [f64; 34],
    pub dead_wall_copies: [f64; 34],
    pub no_live_copy_probability: [f64; 34],
}

#[derive(Clone, Copy, Debug, Default)]

pub(crate) struct OpponentTacticalBelief {
    pub expected_concealed_dora: f64,
    pub any_concealed_dora_probability: f64,
    pub two_or_more_concealed_dora_probability: f64,
    pub value_honor_pair_probability: f64,
    pub value_honor_triplet_probability: f64,
    pub yaku_intent: YakuIntentProbabilities,
}

#[derive(Clone, Debug)]

pub(crate) struct OpponentValueEstimate {
    pub expected_points: f64,
    pub mangan_or_more_probability: f64,
    pub haneman_or_more_probability: f64,
    pub expected_hidden_dora: f64,

    pub flush_probability: f64,
    pub all_triplets_probability: f64,
    pub distribution: Vec<PointMass>,
}

/// Distributes the opponent's concealed slots over the unseen tile copies.
///
/// This is not a claim that the exact hand is known. It is a bounded public-
/// information belief: early off-suit tedashi and same-suit calls concentrate
/// a flush suit, while recent tedashi changes nearby shape weights. The sum of
/// expected counts remains the opponent's possible concealed hand size.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn infer_tile_belief(observation: &Observation, target: usize) -> TileBelief {
    infer_tile_belief_with_profile(observation, target, OpponentProfile::advanced())
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn infer_tile_belief_with_profile(
    observation: &Observation,
    target: usize,
    profile: OpponentProfile,
) -> TileBelief {
    let Some(evidence) = hand_read_evidence(observation, target) else {
        return empty_belief();
    };
    infer_tile_belief_from_evidence_with_profile(
        &evidence,
        PRODUCTION_HAND_READING_PARAMETERS,
        profile,
    )
}

pub(crate) fn hand_read_evidence(
    observation: &Observation,
    target: usize,
) -> Option<HandReadEvidence> {
    if target >= 4 || target == observation.player_id as usize {
        return None;
    }
    let visible = public_visible_type_counts(observation);
    let available: [u8; 34] =
        std::array::from_fn(|tile_type| 4u8.saturating_sub(visible[tile_type]));
    let mut table_available = available;
    for &tile in &observation.hands[usize::from(observation.player_id)] {
        let kind = (tile / 4) as usize;
        if kind < 34 {
            table_available[kind] = table_available[kind].saturating_add(1).min(4);
        }
    }
    let mut meld_suits = Vec::new();
    let mut meld_groups = Vec::new();
    let mut honor_meld = false;
    let mut has_chi = false;
    for meld in &observation.melds[target] {
        has_chi |= matches!(meld.meld_type, MeldType::Chi);
        meld_groups.push(meld.tiles.iter().map(|tile| tile / 4).collect());
        for &tile in &meld.tiles {
            let tile_type = tile / 4;
            if tile_type >= 27 {
                honor_meld = true;
            } else {
                meld_suits.push(tile_type / 9);
            }
        }
    }
    let (situation_speed_weight, situation_value_weight) =
        opponent_situation_weights(observation, target);
    Some(HandReadEvidence {
        available,
        table_available,
        concealed_slots: 13usize.saturating_sub(observation.melds[target].len() * 3) as u8,
        meld_suits,
        meld_groups,
        honor_meld,
        meld_count: observation.melds[target].len().min(u8::MAX as usize) as u8,
        has_chi,
        discards: observation.discards[target]
            .iter()
            .map(|tile| (tile / 4) as u8)
            .collect(),
        barrier_protected_discards: observation.barrier_protected_discards[target].clone(),
        tsumogiri_flags: observation.tsumogiri_flags[target].clone(),
        riichi_discard_index: observation.riichi_sutehais[target].and_then(|declaration| {
            observation.discards[target]
                .iter()
                .rposition(|&discard| discard == u32::from(declaration))
        }),
        dora_types: dora_types(observation),
        value_honor_types: (27..34)
            .filter(|&tile_type| is_value_honor_for(observation, target, tile_type))
            .collect(),
        situation_speed_weight,
        situation_value_weight,
    })
}

/// Converts the target player's round, dealer seat, scores, and rank-up
/// requirement into the same bounded speed/value axes used by our own policy.
/// It is public information and therefore safe to condition hand reading on.
pub(crate) fn opponent_situation_weights(observation: &Observation, target: usize) -> (f64, f64) {
    let context = MatchContext {
        player: target,
        dealer: observation.oya as usize,
        round_wind: observation.round_wind,
        round_index: observation.kyoku_index,
        honba: observation.honba,
        riichi_sticks: observation.riichi_sticks,
        scores: observation.scores,
        raw_score_recovery: true,
    };
    let weights = situation_axis_weights(&context);
    (weights.speed, weights.value)
}

pub(crate) fn infer_tile_belief_from_evidence_with_profile(
    evidence: &HandReadEvidence,
    parameters: HandReadingParameters,
    profile: OpponentProfile,
) -> TileBelief {
    let (flush_suit, mut flush_probability, mut pure_flush_probability) =
        infer_flush_profile(evidence, parameters);
    let action_reliability = profile.action_reliability().clamp(0.20, 1.0);
    let public_call_floor = if evidence.meld_count > 0 { 0.58 } else { 0.0 };
    let intent_reliability = action_reliability.max(public_call_floor);
    flush_probability =
        (flush_probability * intent_reliability * profile.flush_intent_multiplier())
            .clamp(0.0, 0.94);
    pure_flush_probability =
        (pure_flush_probability * intent_reliability * profile.flush_intent_multiplier())
            .min(flush_probability);
    let all_triplets =
        (all_triplets_probability_from_evidence(evidence) * intent_reliability).clamp(0.0, 0.90);
    let yaku_intent = infer_yaku_intent(evidence, intent_reliability);
    let discards = &evidence.discards;
    let flags = &evidence.tsumogiri_flags;
    let mut weights = [1.0; 34];

    if let Some(suit) = flush_suit {
        let concentration = flush_probability;
        for (tile_type, weight) in weights.iter_mut().enumerate() {
            let tile_type = tile_type as u8;
            let flush_weight = if tile_type >= 27 {
                1.0 + concentration * parameters.flush_honor_gain
            } else if tile_type / 9 == suit {
                1.0 + concentration * parameters.flush_suited_gain
            } else {
                (1.0 - concentration * parameters.flush_off_suit_discount).max(0.08)
            };
            *weight *= flush_weight;
        }
    }

    if all_triplets > 0.0 {
        for (tile_type, weight) in weights.iter_mut().enumerate() {
            if tile_type >= 27 || matches!(tile_type % 9 + 1, 1 | 9) {
                *weight *= 1.0 + all_triplets * 0.35;
            }
        }
    }

    // Yaku-related evidence is intentionally modest. It should improve the
    // probability of relevant holdings without turning a possible yaku into
    // a deterministic declaration of the opponent's hand.
    for (tile_type, weight) in weights.iter_mut().enumerate() {
        let tile_type = tile_type as u8;
        let rank = tile_type % 9 + 1;
        let simple = tile_type < 27 && (2..=8).contains(&rank);
        let outside = tile_type >= 27 || matches!(rank, 1 | 9);
        if simple {
            *weight *= 1.0 + yaku_intent.tanyao * 0.18;
        }
        if outside {
            *weight *= 1.0 + yaku_intent.outside_hand * 0.18;
        }
        let (straight_affinity, three_color_affinity) = sequence_yaku_affinity(evidence, tile_type);
        *weight *= 1.0
            + yaku_intent.straight * 0.16 * straight_affinity
            + yaku_intent.three_color * 0.14 * three_color_affinity;

        if evidence.dora_types.contains(&tile_type) && !discards.contains(&tile_type) {
            let value_bias = (f64::from(profile.value_bias) / 100.0).max(0.0);
            *weight *= 1.0 + action_reliability * 0.08 + value_bias * 0.05;
        }
        if evidence.value_honor_types.contains(&tile_type) && !discards.contains(&tile_type) {
            *weight *= 1.0 + action_reliability * 0.06;
        }
    }

    for (index, &tile_type) in discards.iter().enumerate() {
        let tsumogiri = flags.get(index).copied().unwrap_or(false);
        let recency = index as f64 / discards.len().max(1) as f64;
        weights[usize::from(tile_type)] *= if tsumogiri {
            parameters.discarded_tsumogiri_factor
        } else {
            parameters.discarded_tedashi_base - recency * parameters.discarded_tedashi_recency
        };
        if !tsumogiri && tile_type < 27 {
            for candidate in 0..27u8 {
                if candidate / 9 != tile_type / 9 {
                    continue;
                }
                let distance = (i16::from(candidate % 9) - i16::from(tile_type % 9)).abs();
                if distance == 1 || distance == 2 {
                    // Recent hand discards often came from a changing local
                    // block. This is the hand-reading counterpart of matagi.
                    weights[usize::from(candidate)] *=
                        1.0 + parameters.adjacent_base + recency * parameters.adjacent_recency;
                }
            }
        }
    }

    let available = evidence.available.map(f64::from);
    let neutral =
        capped_weighted_allocation(available, [1.0; 34], f64::from(evidence.concealed_slots));
    let inferred =
        capped_weighted_allocation(available, weights, f64::from(evidence.concealed_slots));
    let strength = (parameters.evidence_strength * action_reliability).clamp(0.0, 1.0);
    let expected_counts =
        std::array::from_fn(|index| neutral[index] + (inferred[index] - neutral[index]) * strength);
    TileBelief {
        expected_counts,
        flush_suit,
        flush_probability,
        pure_flush_probability,
        all_triplets_probability: all_triplets,
        yaku_intent,
    }
}

fn situation_value_intent_multiplier_for_weights(speed: f64, value: f64) -> f64 {
    let value_over_speed = (value - speed).clamp(-0.60, 0.60);
    (1.0 + value_over_speed * 0.10 * situation_prior_scale()).clamp(0.94, 1.06)
}

fn situation_commitment_multiplier(evidence: &HandReadEvidence) -> f64 {
    let commitment = (evidence
        .situation_speed_weight
        .max(evidence.situation_value_weight)
        - 1.0)
        .clamp(-0.30, 0.60);
    (1.0 + commitment * 0.05 * situation_prior_scale()).clamp(0.985, 1.03)
}

fn situation_prior_scale() -> f64 {
    1.0
}

fn empty_belief() -> TileBelief {
    TileBelief {
        expected_counts: [0.0; 34],
        flush_suit: None,
        flush_probability: 0.0,
        pure_flush_probability: 0.0,
        all_triplets_probability: 0.0,
        yaku_intent: YakuIntentProbabilities::default(),
    }
}

fn infer_yaku_intent(
    evidence: &HandReadEvidence,
    intent_reliability: f64,
) -> YakuIntentProbabilities {
    let chi = chi_signatures(evidence);
    let meld_count = f64::from(evidence.meld_count);
    let all_open_groups_simple = !evidence.meld_groups.is_empty()
        && evidence.meld_groups.iter().all(|group| {
            group
                .iter()
                .all(|&tile_type| tile_type < 27 && (2..=8).contains(&(tile_type % 9 + 1)))
        });
    let all_open_groups_outside = !evidence.meld_groups.is_empty()
        && evidence.meld_groups.iter().all(|group| {
            group
                .iter()
                .any(|&tile_type| tile_type >= 27 || matches!(tile_type % 9 + 1, 1 | 9))
        });
    let early = evidence
        .discards
        .iter()
        .take(7)
        .copied()
        .collect::<Vec<_>>();
    let early_outer_ratio = if early.is_empty() {
        0.0
    } else {
        early
            .iter()
            .filter(|&&tile_type| tile_type >= 27 || matches!(tile_type % 9 + 1, 1 | 9))
            .count() as f64
            / early.len() as f64
    };
    let early_simple_ratio = if early.is_empty() {
        0.0
    } else {
        early
            .iter()
            .filter(|&&tile_type| tile_type < 27 && (2..=8).contains(&(tile_type % 9 + 1)))
            .count() as f64
            / early.len() as f64
    };
    let straight_evidence = chi.iter().enumerate().any(|(index, &(suit, start))| {
        chi.iter()
            .skip(index + 1)
            .any(|&(other_suit, other_start)| {
                suit == other_suit
                    && matches!(start, 0 | 3 | 6)
                    && matches!(other_start, 0 | 3 | 6)
                    && start != other_start
            })
    });
    let three_color_evidence = chi.iter().enumerate().any(|(index, &(suit, start))| {
        chi.iter()
            .skip(index + 1)
            .any(|&(other_suit, other_start)| suit != other_suit && start == other_start)
    });

    YakuIntentProbabilities {
        tanyao: (if all_open_groups_simple {
            0.28 + meld_count * 0.12
        } else if evidence.meld_count == 0 {
            0.08 + early_outer_ratio * 0.26
        } else {
            0.02
        } * intent_reliability)
            .clamp(0.0, 0.82),
        outside_hand: (if all_open_groups_outside {
            0.22 + meld_count * 0.13
        } else if evidence.meld_count == 0 {
            0.05 + early_simple_ratio * 0.16
        } else {
            0.02
        } * intent_reliability)
            .clamp(0.0, 0.78),
        straight: (if straight_evidence {
            0.58
        } else if !chi.is_empty() {
            0.14
        } else {
            0.035
        } * intent_reliability)
            .clamp(0.0, 0.78),
        three_color: (if three_color_evidence {
            0.56
        } else if !chi.is_empty() {
            0.13
        } else {
            0.035
        } * intent_reliability)
            .clamp(0.0, 0.76),
        seven_pairs: (if evidence.meld_count == 0 { 0.055 } else { 0.0 } * intent_reliability)
            .clamp(0.0, 0.12),
    }
}

fn chi_signatures(evidence: &HandReadEvidence) -> Vec<(u8, u8)> {
    evidence
        .meld_groups
        .iter()
        .filter_map(|group| {
            let mut types = group.clone();
            types.sort_unstable();
            types.dedup();
            if types.len() != 3 || types[0] >= 27 || types[0] / 9 != types[2] / 9 {
                return None;
            }
            let ranks = [types[0] % 9, types[1] % 9, types[2] % 9];
            (ranks[1] == ranks[0] + 1 && ranks[2] == ranks[1] + 1)
                .then_some((types[0] / 9, ranks[0]))
        })
        .collect()
}

fn sequence_yaku_affinity(evidence: &HandReadEvidence, tile_type: u8) -> (f64, f64) {
    if tile_type >= 27 {
        return (0.0, 0.0);
    }
    let suit = tile_type / 9;
    let rank = tile_type % 9;
    let segment = rank / 3;
    let signatures = chi_signatures(evidence);
    let straight = signatures
        .iter()
        .filter(|&&(called_suit, called_start)| {
            called_suit == suit && matches!(called_start, 0 | 3 | 6) && called_start / 3 != segment
        })
        .count()
        .min(2) as f64;
    let three_color = signatures
        .iter()
        .filter(|&&(called_suit, called_start)| {
            called_suit != suit && (called_start..=called_start + 2).contains(&rank)
        })
        .count()
        .min(2) as f64;
    (straight, three_color)
}

/// How much the inferred concealed-tile distribution supports wait shapes on
/// this tile. Exact genbutsu and complete-hand feasibility are applied before
/// this value is exposed to the decision policy.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn wait_support_multiplier(
    observation: &Observation,
    target: usize,
    winning_tile_type: u8,
) -> f64 {
    wait_support_multiplier_with_profile(
        observation,
        target,
        winning_tile_type,
        OpponentProfile::advanced(),
    )
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn wait_support_multiplier_with_profile(
    observation: &Observation,
    target: usize,
    winning_tile_type: u8,
    profile: OpponentProfile,
) -> f64 {
    let Some(evidence) = hand_read_evidence(observation, target) else {
        return 1.0;
    };
    wait_support_multiplier_from_evidence_with_profile(
        &evidence,
        winning_tile_type,
        PRODUCTION_HAND_READING_PARAMETERS,
        WAIT_SUPPORT_BLEND,
        profile,
    )
}

pub(crate) fn wait_support_multiplier_from_evidence_with_profile(
    evidence: &HandReadEvidence,
    winning_tile_type: u8,
    parameters: HandReadingParameters,
    blend: f64,
    profile: OpponentProfile,
) -> f64 {
    let belief = infer_tile_belief_from_evidence_with_profile(evidence, parameters, profile);
    wait_support_multiplier_from_belief(evidence, &belief, winning_tile_type, blend)
}

fn wait_support_vector_from_belief(evidence: &HandReadEvidence, belief: &TileBelief) -> [f64; 34] {
    let production = std::array::from_fn(|tile_type| {
        let tile_type = tile_type as u8;
        if !exact_ron_feasibility_enabled()
            || crate::wait_shape_inference::ron_route_feasibility(evidence, tile_type).any()
        {
            wait_support_multiplier_from_belief(evidence, belief, tile_type, WAIT_SUPPORT_BLEND)
        } else {
            0.0
        }
    });

    production
}

fn exact_ron_feasibility_enabled() -> bool {
    true
}

fn wait_support_multiplier_from_belief(
    evidence: &HandReadEvidence,
    belief: &TileBelief,
    winning_tile_type: u8,
    blend: f64,
) -> f64 {
    let neutral = neutral_expected_counts(evidence);
    if winning_tile_type >= 27 {
        return blended_ratio(
            belief.expected_counts[usize::from(winning_tile_type)],
            neutral[usize::from(winning_tile_type)],
            blend,
        );
    }
    let suit_start = winning_tile_type / 9 * 9;
    let rank = (winning_tile_type % 9 + 1) as i8;
    let mut inferred_support = 0.0;
    let mut neutral_support = 0.0;
    for (left, right) in [
        (rank - 2, rank - 1),
        (rank - 1, rank + 1),
        (rank + 1, rank + 2),
    ] {
        if left < 1 || right > 9 {
            continue;
        }
        let left = usize::from(suit_start + left as u8 - 1);
        let right = usize::from(suit_start + right as u8 - 1);
        inferred_support +=
            (belief.expected_counts[left] + 0.12) * (belief.expected_counts[right] + 0.12);
        neutral_support += (neutral[left] + 0.12) * (neutral[right] + 0.12);
    }
    let pair_support = blended_ratio(
        belief.expected_counts[usize::from(winning_tile_type)],
        neutral[usize::from(winning_tile_type)],
        blend,
    );
    let sequence_support = blended_ratio(inferred_support, neutral_support, blend);
    (sequence_support * 0.78 + pair_support * 0.22).clamp(0.70, 1.42)
}

pub(crate) fn opponent_belief_snapshot(
    observation: &Observation,
    profiles: OpponentProfiles,
) -> OpponentBeliefSnapshot {
    opponent_belief_snapshot_with_sequence_reading(observation, profiles, false, false)
}

pub(crate) fn opponent_belief_snapshot_with_sequence_reading(
    observation: &Observation,
    profiles: OpponentProfiles,
    sequence_flush_reading: bool,
    river_reading: bool,
) -> OpponentBeliefSnapshot {
    let observer = observation.player_id as usize;
    let evidences: [Option<HandReadEvidence>; 4] =
        std::array::from_fn(|target| hand_read_evidence(observation, target));
    let mut beliefs: [TileBelief; 4] = std::array::from_fn(|target| {
        evidences[target]
            .as_ref()
            .map_or_else(empty_belief, |evidence| {
                infer_tile_belief_from_evidence_with_profile(
                    evidence,
                    HandReadingParameters {
                        sequence_flush_reading: sequence_flush_reading
                            && !observation.riichi_declared[target]
                            && observation.melds[target].iter().any(|meld| meld.opened),
                        ..PRODUCTION_HAND_READING_PARAMETERS
                    },
                    profiles.profile(target),
                )
            })
    });
    let public_unseen = evidences
        .iter()
        .flatten()
        .next()
        .map_or([0.0; 34], |evidence| evidence.available.map(f64::from));
    let reflected = river_reading
        && crate::river_read::discount_skipped(observation, observer, &mut beliefs);
    let allocation = joint_hidden_allocation(
        &evidences,
        &beliefs,
        public_unseen,
        observer,
        observation.tiles_remaining,
    );
    if reflected {
        for (seat, belief) in beliefs.iter_mut().enumerate() {
            belief.expected_counts = allocation.opponent_counts[seat];
        }
    }
    let tactical = std::array::from_fn(|target| {
        evidences[target]
            .as_ref()
            .map_or_else(OpponentTacticalBelief::default, |evidence| {
                tactical_belief_from_evidence(evidence, &beliefs[target])
            })
    });
    let wait_support = std::array::from_fn(|target| {
        evidences[target].as_ref().map_or([1.0; 34], |evidence| {
            wait_support_vector_from_belief(evidence, &beliefs[target])
        })
    });
    OpponentBeliefSnapshot {
        beliefs,
        joint_opponent_counts: allocation.opponent_counts,
        tactical,
        wait_support,
        drawable_copies: allocation.live_wall_counts,
        dead_wall_copies: allocation.dead_wall_counts,
        no_live_copy_probability: allocation.no_live_copy_probability,
    }
}

/// Exchangeable hidden-state baseline for public-belief robustness checks.
///
/// This snapshot keeps every public fact and every physical copy constraint,
/// but deliberately removes the structured interpretation of river order,
/// suit intent, wait shape, and concealed value.  It is not a second guess at
/// the opponent's actual hand.  Together with `opponent_belief_snapshot`, it
/// provides two auditable support points: "the hand read is informative" and
/// "the unseen copies are exchangeable".  A decision that only works under
/// the former can therefore be identified without exposing any private tile.
pub(crate) fn public_only_opponent_belief_snapshot(
    observation: &Observation,
) -> OpponentBeliefSnapshot {
    let observer = observation.player_id as usize;
    let evidences: [Option<HandReadEvidence>; 4] =
        std::array::from_fn(|target| hand_read_evidence(observation, target));
    let beliefs: [TileBelief; 4] = std::array::from_fn(|target| {
        evidences[target]
            .as_ref()
            .map_or_else(empty_belief, |evidence| TileBelief {
                expected_counts: neutral_expected_counts(evidence),
                flush_suit: None,
                flush_probability: 0.0,
                pure_flush_probability: 0.0,
                all_triplets_probability: 0.0,
                yaku_intent: YakuIntentProbabilities::default(),
            })
    });
    let public_unseen = evidences
        .iter()
        .flatten()
        .next()
        .map_or([0.0; 34], |evidence| evidence.available.map(f64::from));
    let allocation = joint_hidden_allocation(
        &evidences,
        &beliefs,
        public_unseen,
        observer,
        observation.tiles_remaining,
    );
    OpponentBeliefSnapshot {
        beliefs,
        joint_opponent_counts: allocation.opponent_counts,
        tactical: [OpponentTacticalBelief::default(); 4],
        wait_support: [[1.0; 34]; 4],
        drawable_copies: allocation.live_wall_counts,
        dead_wall_copies: allocation.dead_wall_counts,
        no_live_copy_probability: allocation.no_live_copy_probability,
    }
}

fn tactical_belief_from_evidence(
    evidence: &HandReadEvidence,
    belief: &TileBelief,
) -> OpponentTacticalBelief {
    let mut tactical = tactical_holding_belief(evidence, &belief.expected_counts);
    tactical.yaku_intent = belief.yaku_intent;
    tactical
}

pub(crate) fn tactical_holding_belief(
    evidence: &HandReadEvidence,
    expected_counts: &[f64; 34],
) -> OpponentTacticalBelief {
    let situation_commitment = situation_commitment_multiplier(evidence);
    tactical_holding_belief_with_scales(
        evidence,
        expected_counts,
        [
            targeted_probability_scale("RIICHI_ORBIT_DORA_ANY_ODDS_SCALE", 1.05),
            targeted_probability_scale("RIICHI_ORBIT_DORA_TWO_ODDS_SCALE", 1.10),
            targeted_probability_scale("RIICHI_ORBIT_VALUE_PAIR_ODDS_SCALE", 1.45)
                * situation_commitment,
            targeted_probability_scale("RIICHI_ORBIT_VALUE_TRIPLET_ODDS_SCALE", 3.50)
                * situation_commitment,
        ],
    )
}

pub(crate) fn tactical_holding_belief_uncalibrated(
    evidence: &HandReadEvidence,
    expected_counts: &[f64; 34],
) -> OpponentTacticalBelief {
    tactical_holding_belief_with_scales(evidence, expected_counts, [1.0; 4])
}

fn tactical_holding_belief_with_scales(
    evidence: &HandReadEvidence,
    expected_counts: &[f64; 34],
    scales: [f64; 4],
) -> OpponentTacticalBelief {
    let mut dora_copy_probabilities = Vec::new();
    let mut expected_concealed_dora = 0.0;
    let mut distinct_dora_types = evidence.dora_types.clone();
    distinct_dora_types.sort_unstable();
    distinct_dora_types.dedup();
    for &tile_type in &distinct_dora_types {
        let available = f64::from(evidence.available[usize::from(tile_type)]);
        let expected = expected_counts[usize::from(tile_type)].min(available);
        expected_concealed_dora += expected
            * evidence
                .dora_types
                .iter()
                .filter(|&&dora| dora == tile_type)
                .count() as f64;
        let per_copy = if available > f64::EPSILON {
            (expected / available).clamp(0.0, 1.0)
        } else {
            0.0
        };
        dora_copy_probabilities.extend(std::iter::repeat_n(
            per_copy,
            evidence.available[usize::from(tile_type)] as usize,
        ));
    }
    let (any_concealed_dora_probability, two_or_more_concealed_dora_probability) =
        at_least_one_and_two_probabilities(&dora_copy_probabilities);

    let mut no_value_pair = 1.0;
    let mut no_value_triplet = 1.0;
    for &tile_type in &evidence.value_honor_types {
        let available = evidence.available[usize::from(tile_type)];
        let expected = expected_counts[usize::from(tile_type)];
        no_value_pair *= 1.0 - count_probability_at_least(expected, available, 2);
        no_value_triplet *= 1.0 - count_probability_at_least(expected, available, 3);
    }
    OpponentTacticalBelief {
        expected_concealed_dora,
        any_concealed_dora_probability: scale_probability_odds(
            any_concealed_dora_probability,
            scales[0],
        ),
        two_or_more_concealed_dora_probability: scale_probability_odds(
            two_or_more_concealed_dora_probability,
            scales[1],
        ),
        value_honor_pair_probability: scale_probability_odds(1.0 - no_value_pair, scales[2]),
        value_honor_triplet_probability: scale_probability_odds(1.0 - no_value_triplet, scales[3]),
        yaku_intent: YakuIntentProbabilities::default(),
    }
}

fn at_least_one_and_two_probabilities(copy_probabilities: &[f64]) -> (f64, f64) {
    let mut zero = 1.0;
    let mut one = 0.0;
    for &probability in copy_probabilities {
        let probability = probability.clamp(0.0, 1.0);
        one = one * (1.0 - probability) + zero * probability;
        zero *= 1.0 - probability;
    }
    (1.0 - zero, (1.0 - zero - one).max(0.0))
}

fn count_probability_at_least(expected: f64, available: u8, threshold: u8) -> f64 {
    if threshold == 0 {
        return 1.0;
    }
    if available < threshold || available == 0 {
        return 0.0;
    }
    let probability = (expected / f64::from(available)).clamp(0.0, 1.0);
    let mut mass = vec![0.0; usize::from(available) + 1];
    mass[0] = 1.0;
    for _ in 0..available {
        for count in (1..mass.len()).rev() {
            mass[count] = mass[count] * (1.0 - probability) + mass[count - 1] * probability;
        }
        mass[0] *= 1.0 - probability;
    }
    mass.into_iter().skip(usize::from(threshold)).sum()
}

fn scale_probability_odds(probability: f64, scale: f64) -> f64 {
    let probability = probability.clamp(0.0, 1.0);
    if probability <= 0.0 || probability >= 1.0 {
        return probability;
    }
    let odds = probability / (1.0 - probability) * scale.max(0.0);
    odds / (1.0 + odds)
}

fn targeted_probability_scale(_environment_key: &str, default: f64) -> f64 {
    default
}

#[derive(Clone, Debug)]
struct JointHiddenAllocation {
    opponent_counts: [[f64; 34]; 4],
    live_wall_counts: [f64; 34],
    dead_wall_counts: [f64; 34],
    no_live_copy_probability: [f64; 34],
}

/// Balances all hidden locations at once. Columns are the exact unseen copy
/// counts for each tile type; rows are the exact concealed slots of the three
/// opponents plus the still-unlocated wall pool. Iterative proportional fitting
/// keeps both constraints instead of letting three independent beliefs claim
/// the same physical copy.
fn joint_hidden_allocation(
    evidences: &[Option<HandReadEvidence>; 4],
    independent_beliefs: &[TileBelief; 4],
    public_unseen: [f64; 34],
    observer: usize,
    tiles_remaining: u8,
) -> JointHiddenAllocation {
    const POOL: usize = 4;
    let mut capacities = [0.0; 5];
    for target in 0..4 {
        if target != observer {
            capacities[target] = evidences[target]
                .as_ref()
                .map_or(0.0, |evidence| f64::from(evidence.concealed_slots));
        }
    }
    let public_total: f64 = public_unseen.iter().sum();
    let opponent_total: f64 = capacities[..4].iter().sum();
    capacities[POOL] = (public_total - opponent_total).max(0.0);
    let total_capacity: f64 = capacities.iter().sum();
    if total_capacity <= f64::EPSILON {
        return JointHiddenAllocation {
            opponent_counts: [[0.0; 34]; 4],
            live_wall_counts: [0.0; 34],
            dead_wall_counts: [0.0; 34],
            no_live_copy_probability: [1.0; 34],
        };
    }

    let mut matrix = [[0.0; 34]; 5];
    for tile_type in 0..34 {
        for target in 0..4 {
            if capacities[target] <= 0.0 {
                continue;
            }
            let neutral = evidences[target]
                .as_ref()
                .map(neutral_expected_counts)
                .map_or(0.0, |counts| counts[tile_type]);
            let preference = if neutral > 0.000_001 {
                (independent_beliefs[target].expected_counts[tile_type] / neutral).clamp(0.30, 3.20)
            } else {
                1.0
            }
            .powf(joint_evidence_power());
            matrix[target][tile_type] =
                public_unseen[tile_type] * capacities[target] / total_capacity * preference;
        }
        matrix[POOL][tile_type] = public_unseen[tile_type] * capacities[POOL] / total_capacity;
    }

    // The matrix is tiny (5 x 34). Thirty-two bounded passes are faster and
    // more predictable than combinatorial hand enumeration, while converging
    // well below the precision needed by the decision score.
    for _ in 0..32 {
        for tile_type in 0..34 {
            let column: f64 = matrix.iter().map(|row| row[tile_type]).sum();
            if column > f64::EPSILON {
                let scale = public_unseen[tile_type] / column;
                for row in &mut matrix {
                    row[tile_type] *= scale;
                }
            }
        }
        for destination in 0..5 {
            let row_total: f64 = matrix[destination].iter().sum();
            if row_total > f64::EPSILON {
                let scale = capacities[destination] / row_total;
                for value in &mut matrix[destination] {
                    *value *= scale;
                }
            }
        }
    }
    // End on the physical-copy constraint. Row errors after this pass are at
    // floating-point noise scale and are covered by conservation tests.
    for tile_type in 0..34 {
        let column: f64 = matrix.iter().map(|row| row[tile_type]).sum();
        if column > f64::EPSILON {
            let scale = public_unseen[tile_type] / column;
            for row in &mut matrix {
                row[tile_type] *= scale;
            }
        }
    }

    let pool_total = capacities[POOL];
    let live_total = f64::from(tiles_remaining).min(pool_total);
    let live_share = if pool_total > f64::EPSILON {
        live_total / pool_total
    } else {
        0.0
    };
    let live_wall_counts = std::array::from_fn(|tile_type| matrix[POOL][tile_type] * live_share);
    let dead_wall_counts =
        std::array::from_fn(|tile_type| matrix[POOL][tile_type] - live_wall_counts[tile_type]);
    let no_live_copy_probability = std::array::from_fn(|tile_type| {
        let unseen = public_unseen[tile_type];
        if unseen <= f64::EPSILON {
            1.0
        } else {
            let per_copy_live = (live_wall_counts[tile_type] / unseen).clamp(0.0, 1.0);
            (1.0 - per_copy_live).powf(unseen)
        }
    });
    JointHiddenAllocation {
        opponent_counts: std::array::from_fn(|target| matrix[target]),
        live_wall_counts,
        dead_wall_counts,
        no_live_copy_probability,
    }
}

fn joint_evidence_power() -> f64 {
    1.0
}

/// Estimates the point distribution conditional on this tile actually dealing
/// into the target. Tile danger and tenpai probability remain separate.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn estimate_opponent_value(
    observation: &Observation,
    target: usize,
    winning_tile: u8,
) -> OpponentValueEstimate {
    estimate_opponent_value_with_profile(
        observation,
        target,
        winning_tile,
        OpponentProfile::advanced(),
    )
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn estimate_opponent_value_with_profile(
    observation: &Observation,
    target: usize,
    winning_tile: u8,
    profile: OpponentProfile,
) -> OpponentValueEstimate {
    if target >= 4 || target == observation.player_id as usize {
        return empty_estimate();
    }
    let belief = infer_tile_belief_with_profile(observation, target, profile);
    estimate_opponent_value_with_belief(observation, target, winning_tile, &belief)
}

pub(crate) fn estimate_opponent_value_with_belief(
    observation: &Observation,
    target: usize,
    winning_tile: u8,
    belief: &TileBelief,
) -> OpponentValueEstimate {
    if target >= 4 || target == observation.player_id as usize {
        return empty_estimate();
    }
    let (situation_speed, situation_value) = opponent_situation_weights(observation, target);
    let situation_value_intent =
        situation_value_intent_multiplier_for_weights(situation_speed, situation_value);
    let closed = observation.melds[target].iter().all(|meld| !meld.opened);
    let visible_yaku = visible_yaku_han(observation, target);
    let mut han_mass = [0.0; MAX_HAN + 1];
    han_mass[usize::from(visible_yaku.max(1).min(MAX_HAN as u8))] = 1.0;

    let exact_bonus = exact_dora_han(observation, target, winning_tile)
        + u8::from(observation.ippatsu_available[target] && observation.riichi_declared[target])
        + u8::from(observation.tiles_remaining == 0);
    shift_han(&mut han_mass, exact_bonus);

    let (ordinary_one, ordinary_two) =
        ordinary_yaku_bonus(observation, target, winning_tile / 4, closed);
    convolve(
        &mut han_mass,
        &[
            (0, 1.0 - ordinary_one - ordinary_two),
            (1, ordinary_one),
            (2, ordinary_two),
        ],
    );

    let structural_one_han = (belief.yaku_intent.tanyao * 0.16
        + (belief.yaku_intent.outside_hand * 0.10
            + belief.yaku_intent.straight * 0.14
            + belief.yaku_intent.three_color * 0.14)
            * situation_value_intent)
        .clamp(0.0, 0.30);
    if structural_one_han > 0.0 {
        convolve(
            &mut han_mass,
            &[(0, 1.0 - structural_one_han), (1, structural_one_han)],
        );
    }
    if closed && belief.yaku_intent.seven_pairs > 0.0 {
        let seven_pairs = (belief.yaku_intent.seven_pairs * situation_value_intent).min(0.12);
        convolve(&mut han_mass, &[(0, 1.0 - seven_pairs), (2, seven_pairs)]);
    }

    let flush_probability = (belief.flush_probability * situation_value_intent).clamp(0.0, 0.94);
    let pure_flush_probability =
        (belief.pure_flush_probability * situation_value_intent).min(flush_probability);
    if flush_probability > 0.0 {
        let half_flush_han = if closed { 3 } else { 2 };
        let pure_flush_han = if closed { 6 } else { 5 };
        let fallback_yaku = u8::from(visible_yaku == 0);
        convolve(
            &mut han_mass,
            &[
                (0, 1.0 - flush_probability),
                (
                    half_flush_han - fallback_yaku,
                    (flush_probability - pure_flush_probability).max(0.0),
                ),
                (pure_flush_han - fallback_yaku, pure_flush_probability),
            ],
        );
    }

    let all_triplets = (belief.all_triplets_probability * situation_value_intent).clamp(0.0, 0.90);
    if all_triplets > 0.0 {
        convolve(
            &mut han_mass,
            &[
                (0, 1.0 - all_triplets),
                (2 - u8::from(visible_yaku == 0), all_triplets),
            ],
        );
    }

    let honor_yaku =
        concealed_value_honor_probability(observation, target, winning_tile / 4, belief);
    if visible_yaku > 0 && honor_yaku > 0.0 {
        convolve(&mut han_mass, &[(0, 1.0 - honor_yaku), (1, honor_yaku)]);
    }

    let expected_hidden_dora = expected_hidden_dora(observation, belief);
    convolve_poisson(&mut han_mass, expected_hidden_dora, 4);
    if observation.riichi_declared[target] {
        let ura_lambda = 0.40 * observation.dora_indicators.len().max(1) as f64;
        convolve_poisson(&mut han_mass, ura_lambda, 3);
    }
    normalize(&mut han_mass);

    let fu = estimated_fu(observation, target, winning_tile / 4, closed);
    let dealer = target == observation.oya as usize;
    let mut distribution: Vec<PointMass> = Vec::new();
    for (han, probability) in han_mass.into_iter().enumerate().skip(1) {
        if probability <= 0.0 {
            continue;
        }
        // M.LEAGUE uses kiriage mangan for 4 han 30 fu.
        let scoring_han = if han == 4 && fu == 30 { 5 } else { han as u8 };
        let points = calculate_score(
            scoring_han,
            fu,
            dealer,
            false,
            u32::from(observation.honba),
            4,
        )
        .pay_ron as i32;
        if let Some(existing) = distribution.iter_mut().find(|mass| mass.points == points) {
            existing.probability += probability;
        } else {
            distribution.push(PointMass {
                probability,
                points,
            });
        }
    }
    distribution.sort_by_key(|mass| mass.points);
    let mangan_threshold = if dealer { 12_000 } else { 8_000 } + i32::from(observation.honba) * 300;
    let haneman_threshold =
        if dealer { 18_000 } else { 12_000 } + i32::from(observation.honba) * 300;
    OpponentValueEstimate {
        expected_points: distribution
            .iter()
            .map(|mass| mass.probability * f64::from(mass.points))
            .sum(),
        mangan_or_more_probability: distribution
            .iter()
            .filter(|mass| mass.points >= mangan_threshold)
            .map(|mass| mass.probability)
            .sum(),
        haneman_or_more_probability: distribution
            .iter()
            .filter(|mass| mass.points >= haneman_threshold)
            .map(|mass| mass.probability)
            .sum(),
        expected_hidden_dora,

        flush_probability: belief.flush_probability,
        all_triplets_probability: all_triplets,
        distribution,
    }
}

/// Converts all point branches to the current M.LEAGUE match objective and
/// adds a bounded upper-tail term for rare placement-destroying outcomes.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn deal_in_impact_multiplier(
    observation: &Observation,
    context: &MatchContext,
    target: usize,
    winning_tile: u8,
) -> f64 {
    deal_in_impact_multiplier_with_profile(
        observation,
        context,
        target,
        winning_tile,
        OpponentProfile::advanced(),
    )
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn deal_in_impact_multiplier_with_profile(
    observation: &Observation,
    context: &MatchContext,
    target: usize,
    winning_tile: u8,
    profile: OpponentProfile,
) -> f64 {
    let belief = infer_tile_belief_with_profile(observation, target, profile);
    deal_in_impact_multiplier_with_belief(observation, context, target, winning_tile, &belief)
}

pub(crate) fn deal_in_impact_multiplier_with_belief(
    observation: &Observation,
    context: &MatchContext,
    target: usize,
    winning_tile: u8,
    belief: &TileBelief,
) -> f64 {
    let estimate = estimate_opponent_value_with_belief(observation, target, winning_tile, belief);
    if estimate.distribution.is_empty() {
        return 1.0;
    }
    let baseline_points = if target == context.dealer {
        12_000
    } else {
        8_000
    } + i32::from(context.honba) * 300;
    let mut impacts = estimate
        .distribution
        .iter()
        .map(|mass| {
            let consequence = deal_in_consequence_for_points(context, target, mass.points);
            let impact = f64::from(mass.points) / f64::from(baseline_points.max(1)) * consequence;
            (mass.probability, impact)
        })
        .collect::<Vec<_>>();
    let expected: f64 = impacts
        .iter()
        .map(|(probability, impact)| probability * impact)
        .sum();
    impacts.sort_by(|left, right| right.1.partial_cmp(&left.1).unwrap_or(Ordering::Equal));
    let tail_mean = upper_tail_mean(&impacts, 0.20);
    let hand_index =
        usize::from(context.round_wind.min(1)) * 4 + usize::from(context.round_index.min(3));
    let progress = hand_index as f64 / 7.0;
    let distribution_impact = expected + (tail_mean - expected).max(0.0) * (0.10 + progress * 0.14);
    let conventional_impact = deal_in_consequence(context, target);
    let open_melds = observation.melds[target]
        .iter()
        .filter(|meld| meld.opened)
        .count();
    let (confidence, floor) = if observation.riichi_declared[target] || open_melds == 0 {
        // A closed hand does not expose enough yaku/dora information to justify
        // pushing more merely because the mean estimate looks cheap. Its public
        // high-value signals may still raise risk above the old reference.
        (0.34, conventional_impact)
    } else if open_melds == 1 {
        (0.52, conventional_impact * 0.78)
    } else {
        // Two or more calls reveal enough of the yaku structure to recognize a
        // genuinely cheap hand, while flush/dora branches can lift this again.
        (0.78, conventional_impact * 0.58)
    };
    let confidence_adjusted =
        conventional_impact + (distribution_impact - conventional_impact) * confidence;
    confidence_adjusted.max(floor).clamp(0.40, 2.00)
}

/// Probability that a deal-in to `target` leaves Orbit at a strictly worse
/// rank. The posterior point distribution is confidence-discounted toward a
/// conventional public-information hand value. Closed hands never become
/// safer merely because an uncertain read happens to predict a cheap hand;
/// exposed structures can provide stronger evidence in either direction.
pub(crate) fn deal_in_rank_loss_probability_with_belief(
    observation: &Observation,
    context: &MatchContext,
    target: usize,
    winning_tile: u8,
    belief: &TileBelief,
) -> f64 {
    if target == context.player || target >= 4 {
        return 0.0;
    }
    let rank_before = rank_of(&context.scores, context.player);
    let rank_loss_for = |points: i32| {
        let mut scores = context.scores;
        scores[context.player] = scores[context.player].saturating_sub(points.max(0));
        scores[target] = scores[target].saturating_add(points.max(0));
        f64::from(rank_of(&scores, context.player) > rank_before)
    };
    let conventional_points = if target == context.dealer {
        12_000
    } else {
        8_000
    } + i32::from(context.honba) * 300;
    let public_prior = rank_loss_for(conventional_points);
    let estimate = estimate_opponent_value_with_belief(observation, target, winning_tile, belief);
    if estimate.distribution.is_empty() {
        return public_prior;
    }
    let posterior = estimate
        .distribution
        .iter()
        .map(|mass| mass.probability * rank_loss_for(mass.points))
        .sum::<f64>()
        .clamp(0.0, 1.0);
    let open_melds = observation.melds[target]
        .iter()
        .filter(|meld| meld.opened)
        .count();
    let confidence = if observation.riichi_declared[target] || open_melds == 0 {
        0.34
    } else if open_melds == 1 {
        0.52
    } else {
        0.78
    };
    let blended = public_prior + (posterior - public_prior) * confidence;
    if observation.riichi_declared[target] || open_melds == 0 {
        blended.max(public_prior).clamp(0.0, 1.0)
    } else {
        blended.clamp(0.0, 1.0)
    }
}

fn empty_estimate() -> OpponentValueEstimate {
    OpponentValueEstimate {
        expected_points: 0.0,
        mangan_or_more_probability: 0.0,
        haneman_or_more_probability: 0.0,
        expected_hidden_dora: 0.0,

        flush_probability: 0.0,
        all_triplets_probability: 0.0,
        distribution: Vec::new(),
    }
}

fn infer_flush_profile(
    evidence: &HandReadEvidence,
    parameters: HandReadingParameters,
) -> (Option<u8>, f64, f64) {
    let discards = &evidence.discards;
    let flags = &evidence.tsumogiri_flags;
    let suit = if let Some(&first) = evidence.meld_suits.first() {
        if evidence
            .meld_suits
            .iter()
            .any(|&candidate| candidate != first)
        {
            return (None, 0.0, 0.0);
        }
        first
    } else {
        let mut suit_discards = [0usize; 3];
        for &tile_type in discards {
            if tile_type < 27 {
                suit_discards[usize::from(tile_type / 9)] += 1;
            }
        }
        let (suit, &fewest) = suit_discards
            .iter()
            .enumerate()
            .min_by_key(|(_, count)| *count)
            .unwrap_or((0, &0));
        let other_discards = suit_discards.iter().sum::<usize>().saturating_sub(fewest);
        if other_discards < 5 || fewest > 2 {
            return (None, 0.0, 0.0);
        }
        suit as u8
    };

    let mut probability: f64 = match evidence.meld_count {
        3.. => 0.82,
        2 => 0.56,
        1 => 0.23,
        _ => 0.14,
    };
    let mut same_suit_discards = 0usize;
    let mut early_off_suit_tedashi = 0usize;
    for (index, &tile_type) in discards.iter().enumerate() {
        if tile_type < 27 && tile_type / 9 == suit {
            same_suit_discards += 1;
        } else if index <= 8 && !flags.get(index).copied().unwrap_or(false) {
            early_off_suit_tedashi += 1;
        }
    }
    probability += early_off_suit_tedashi.min(6) as f64 * parameters.early_off_suit_gain;
    let flush_rejection_evidence = if parameters.sequence_flush_reading {
        sequence_flush_reading::flush_rejection_evidence(evidence, suit)
    } else {
        same_suit_discards.min(5) as f64
    };
    probability -= flush_rejection_evidence * parameters.same_suit_discard_penalty;

    let suit_start = usize::from(suit) * 9;
    let remaining_in_suit: u8 = evidence.available[suit_start..suit_start + 9].iter().sum();
    if remaining_in_suit < 14 {
        probability *= 0.55;
    } else if remaining_in_suit < 20 {
        probability *= 0.78;
    }
    probability = probability.clamp(0.0, 0.94);
    let honor_discards = discards
        .iter()
        .filter(|&&tile_type| tile_type >= 27)
        .count();
    let pure_ratio = if evidence.honor_meld {
        0.0
    } else {
        (0.10 + honor_discards.min(6) as f64 * 0.04).clamp(0.10, 0.34)
    };
    (Some(suit), probability, probability * pure_ratio)
}

fn capped_weighted_allocation(available: [f64; 34], weights: [f64; 34], slots: f64) -> [f64; 34] {
    let mut result = [0.0; 34];
    let mut remaining_slots = slots;
    let mut active = [true; 34];
    for _ in 0..34 {
        if remaining_slots <= 0.000_001 {
            break;
        }
        let denominator: f64 = (0..34)
            .filter(|&index| active[index])
            .map(|index| available[index] * weights[index])
            .sum();
        if denominator <= 0.0 {
            break;
        }
        let mut capped_any = false;
        for index in 0..34 {
            if !active[index] {
                continue;
            }
            let allocation = remaining_slots * available[index] * weights[index] / denominator;
            if result[index] + allocation >= available[index] {
                let added = (available[index] - result[index]).max(0.0);
                result[index] += added;
                remaining_slots -= added;
                active[index] = false;
                capped_any = true;
            }
        }
        if !capped_any {
            for index in 0..34 {
                if active[index] {
                    result[index] +=
                        remaining_slots * available[index] * weights[index] / denominator;
                }
            }
            break;
        }
    }
    result
}

pub(crate) fn neutral_expected_counts(evidence: &HandReadEvidence) -> [f64; 34] {
    capped_weighted_allocation(
        evidence.available.map(f64::from),
        [1.0; 34],
        f64::from(evidence.concealed_slots),
    )
}

fn visible_yaku_han(observation: &Observation, target: usize) -> u8 {
    let mut han = if observation.double_riichi_declared[target] {
        2
    } else {
        u8::from(observation.riichi_declared[target])
    };
    for meld in &observation.melds[target] {
        let Some(&tile) = meld.tiles.first() else {
            continue;
        };
        if !matches!(meld.meld_type, MeldType::Chi)
            && is_value_honor_for(observation, target, tile / 4)
        {
            han = han.saturating_add(1);
        }
    }
    han
}

fn exact_dora_han(observation: &Observation, target: usize, winning_tile: u8) -> u8 {
    let dora_types = dora_types(observation);
    let mut han = dora_types
        .iter()
        .filter(|&&dora| dora == winning_tile / 4)
        .count() as u8
        + u8::from(is_red(winning_tile));
    for meld in &observation.melds[target] {
        for &tile in &meld.tiles {
            han = han
                .saturating_add(dora_types.iter().filter(|&&dora| dora == tile / 4).count() as u8);
            han = han.saturating_add(u8::from(is_red(tile)));
        }
    }
    han
}

fn expected_hidden_dora(observation: &Observation, belief: &TileBelief) -> f64 {
    let visible_physical = visible_physical_tiles(observation);
    let visible_types = public_visible_type_counts(observation);
    let dora_types = dora_types(observation);
    let mut expected = 0.0;
    for tile_type in 0..34usize {
        let normal_dora_han = dora_types
            .iter()
            .filter(|&&dora| usize::from(dora) == tile_type)
            .count() as f64;
        expected += belief.expected_counts[tile_type] * normal_dora_han;
        if matches!(tile_type, 4 | 13 | 22) {
            let red_id = [16usize, 52, 88][tile_type / 9];
            if !visible_physical[red_id] {
                let unseen_copies = 4usize.saturating_sub(usize::from(visible_types[tile_type]));
                if unseen_copies > 0 {
                    expected += belief.expected_counts[tile_type] / unseen_copies as f64;
                }
            }
        }
    }
    expected.clamp(0.0, 3.4)
}

fn ordinary_yaku_bonus(
    observation: &Observation,
    target: usize,
    winning_tile_type: u8,
    closed: bool,
) -> (f64, f64) {
    let flags = &observation.tsumogiri_flags[target];
    let early_tedashi = observation.discards[target]
        .iter()
        .enumerate()
        .filter(|(index, _)| *index <= 7 && !flags.get(*index).copied().unwrap_or(false))
        .map(|(_, tile)| (tile / 4) as u8)
        .collect::<Vec<_>>();
    let outer_ratio = if early_tedashi.is_empty() {
        0.0
    } else {
        early_tedashi
            .iter()
            .filter(|&&tile| is_terminal_or_honor(tile))
            .count() as f64
            / early_tedashi.len() as f64
    };
    let simple = winning_tile_type < 27 && !matches!(winning_tile_type % 9 + 1, 1 | 9);
    let one = (if closed { 0.23 } else { 0.12 } + if simple { outer_ratio * 0.16 } else { 0.0 })
        .clamp(0.08, 0.47);
    let two = (if closed { 0.05 } else { 0.025 } + outer_ratio * 0.025).clamp(0.01, 0.10);
    (one, two)
}

fn all_triplets_probability_from_evidence(evidence: &HandReadEvidence) -> f64 {
    if evidence.meld_count == 0 || evidence.has_chi {
        return 0.0;
    }
    match evidence.meld_count {
        1 => 0.18,
        2 => 0.52,
        3.. => 0.78,
        _ => 0.0,
    }
}

fn concealed_value_honor_probability(
    observation: &Observation,
    target: usize,
    winning_tile_type: u8,
    belief: &TileBelief,
) -> f64 {
    if !is_value_honor_for(observation, target, winning_tile_type) {
        return 0.0;
    }
    let expected = belief.expected_counts[usize::from(winning_tile_type)];
    let available =
        4u8.saturating_sub(public_visible_type_counts(observation)[usize::from(winning_tile_type)]);
    scale_probability_odds(
        count_probability_at_least(expected, available, 2),
        targeted_probability_scale("RIICHI_ORBIT_VALUE_PAIR_ODDS_SCALE", 1.45),
    )
    .min(0.72)
}

fn estimated_fu(
    observation: &Observation,
    target: usize,
    winning_tile_type: u8,
    closed: bool,
) -> u8 {
    let triplet_meld = observation.melds[target]
        .iter()
        .any(|meld| !matches!(meld.meld_type, MeldType::Chi));
    if closed || triplet_meld || is_terminal_or_honor(winning_tile_type) {
        40
    } else {
        30
    }
}

fn upper_tail_mean(values: &[(f64, f64)], tail_mass: f64) -> f64 {
    let mut remaining = tail_mass;
    let mut total = 0.0;
    for &(probability, value) in values {
        if remaining <= 0.0 {
            break;
        }
        let used = probability.min(remaining);
        total += used * value;
        remaining -= used;
    }
    total / (tail_mass - remaining).max(0.000_001)
}

fn blended_ratio(inferred: f64, neutral: f64, blend: f64) -> f64 {
    if neutral <= 0.000_001 {
        return 1.0;
    }
    (1.0 + (inferred / neutral - 1.0) * blend.clamp(0.0, 1.0)).clamp(0.80, 1.28)
}

fn visible_physical_tiles(observation: &Observation) -> [bool; 136] {
    let mut visible = [false; 136];
    for &tile in &observation.hands[observation.player_id as usize] {
        if let Ok(tile) = usize::try_from(tile)
            && tile < 136
        {
            visible[tile] = true;
        }
    }
    for river in &observation.discards {
        for &tile in river {
            if let Ok(tile) = usize::try_from(tile)
                && tile < 136
            {
                visible[tile] = true;
            }
        }
    }
    for melds in &observation.melds {
        for meld in melds {
            for &tile in &meld.tiles {
                visible[usize::from(tile)] = true;
            }
        }
    }
    for &tile in &observation.dora_indicators {
        if let Ok(tile) = usize::try_from(tile)
            && tile < 136
        {
            visible[tile] = true;
        }
    }
    visible
}

pub(crate) fn public_visible_type_counts(observation: &Observation) -> [u8; 34] {
    let mut visible = [0i16; 34];
    for &tile in &observation.hands[observation.player_id as usize] {
        if let Ok(tile_type) = usize::try_from(tile / 4)
            && tile_type < 34
        {
            visible[tile_type] += 1;
        }
    }
    for river in &observation.discards {
        for &tile in river {
            if let Ok(tile_type) = usize::try_from(tile / 4)
                && tile_type < 34
            {
                visible[tile_type] += 1;
            }
        }
    }
    for melds in &observation.melds {
        for meld in melds {
            for &tile in &meld.tiles {
                visible[usize::from(tile / 4)] += 1;
            }
            if let Some(called) = meld.called_tile {
                // The claimed tile is still represented in the source river.
                // It is one physical tile, even when a replay parser cannot
                // preserve unique IDs for duplicate normal tiles.
                visible[usize::from(called / 4)] -= 1;
            }
        }
    }
    for &tile in &observation.dora_indicators {
        if let Ok(tile_type) = usize::try_from(tile / 4)
            && tile_type < 34
        {
            visible[tile_type] += 1;
        }
    }
    std::array::from_fn(|tile_type| visible[tile_type].clamp(0, 4) as u8)
}

fn convolve(mass: &mut [f64; MAX_HAN + 1], increments: &[(u8, f64)]) {
    let previous = *mass;
    mass.fill(0.0);
    for (han, probability) in previous.into_iter().enumerate() {
        for &(increment, branch_probability) in increments {
            if probability <= 0.0 || branch_probability <= 0.0 {
                continue;
            }
            mass[(han + usize::from(increment)).min(MAX_HAN)] += probability * branch_probability;
        }
    }
}

fn convolve_poisson(mass: &mut [f64; MAX_HAN + 1], lambda: f64, max_bonus: u8) {
    if lambda <= 0.000_001 {
        return;
    }
    let mut branches = vec![(0, (-lambda).exp())];
    let mut accumulated = branches[0].1;
    for bonus in 1..max_bonus {
        let probability =
            branches.last().map(|branch| branch.1).unwrap_or(0.0) * lambda / f64::from(bonus);
        accumulated += probability;
        branches.push((bonus, probability));
    }
    branches.push((max_bonus, (1.0 - accumulated).max(0.0)));
    convolve(mass, &branches);
}

fn shift_han(mass: &mut [f64; MAX_HAN + 1], increment: u8) {
    if increment > 0 {
        convolve(mass, &[(increment, 1.0)]);
    }
}

fn normalize(mass: &mut [f64; MAX_HAN + 1]) {
    let total: f64 = mass.iter().sum();
    if total > 0.0 {
        for probability in mass {
            *probability /= total;
        }
    }
}

fn dora_types(observation: &Observation) -> Vec<u8> {
    observation
        .dora_indicators
        .iter()
        .map(|indicator| dora_type((indicator / 4) as u8))
        .collect()
}

pub(crate) fn dora_type(indicator: u8) -> u8 {
    match indicator {
        0..=7 => indicator + 1,
        8 => 0,
        9..=16 => indicator + 1,
        17 => 9,
        18..=25 => indicator + 1,
        26 => 18,
        27..=29 => indicator + 1,
        30 => 27,
        31..=32 => indicator + 1,
        33 => 31,
        _ => indicator,
    }
}

fn is_value_honor_for(observation: &Observation, target: usize, tile_type: u8) -> bool {
    if tile_type >= 31 {
        return true;
    }
    let seat_wind = 27 + (target as u8 + 4 - observation.oya) % 4;
    tile_type == seat_wind || tile_type == 27 + observation.round_wind
}

fn is_red(tile: u8) -> bool {
    matches!(tile, 16 | 52 | 88)
}

fn is_terminal_or_honor(tile_type: u8) -> bool {
    tile_type >= 27 || matches!(tile_type % 9 + 1, 1 | 9)
}
