/// Public information that changes the value of winning or dealing in.
/// Player indices are stable match players; `dealer` identifies the current east seat.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MatchContext {
    pub player: usize,
    pub dealer: usize,
    pub round_wind: u8,
    pub round_index: u8,
    pub honba: u8,
    pub riichi_sticks: u32,
    pub scores: [i32; 4],
    pub raw_score_recovery: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct AxisWeights {
    pub speed: f64,
    pub value: f64,
    pub safety: f64,
}

/// Match-level intent chosen before looking at individual discard candidates.
///
/// This is deliberately coarser than a hand tactic. It answers what the hand
/// is trying to achieve in the hanchan; shanten, completion probability, hand
/// value, and tile safety are evaluated only after this objective is fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StrategicObjective {
    Balanced,
    ProtectPlacement,
    FastRankUp,
    BuildRequiredValue,
    RecoverRawScore,
}

impl StrategicObjective {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Balanced => "balanced",
            Self::ProtectPlacement => "protect-placement",
            Self::FastRankUp => "fast-rank-up",
            Self::BuildRequiredValue => "build-required-value",
            Self::RecoverRawScore => "recover-raw-score",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct StrategicPolicy {
    pub objective: StrategicObjective,
    pub axis_weights: AxisWeights,

    pub rank: usize,
    pub direct_ron_points: Option<i32>,
    /// Zero in East 1 and one in South 4. Candidate-level objective gates use
    /// this to avoid overfitting early hands to provisional seat-order ranks.
    pub phase_strength: f64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PlacementGoal {
    pub rank: usize,
    /// Minimum direct-ron value that creates a strictly higher score than the next player.
    pub direct_ron_points: Option<i32>,
    pub rank_up_bonus: i32,
    pub is_final_regular_hand: bool,
    pub dealer_win_keeps_condition_alive: bool,
}

/// How reachable the next placement is if the current scores are carried into South 4.
///
/// This is deliberately separate from `PlacementGoal`: that type describes the current
/// hand, while this value gives South 1–3 an option value for preserving or improving
/// the condition available in the final regular hand.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SouthFourCondition {
    pub direct_ron_points: Option<i32>,
    pub accessibility: f64,
    pub player_is_final_dealer: bool,
}

/// One public-information branch of a candidate action's round-end forecast.
/// Every action type can be reduced to the same pair: probability and scores
/// after the branch. The estimator is deliberately separate from this utility
/// conversion so rollout, statistical, and deterministic estimates can be
/// compared without changing the M.LEAGUE placement objective.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ScoreOutcome {
    pub probability: f64,
    pub scores_after: [i32; 4],
}

pub(crate) fn placement_goal(context: &MatchContext) -> PlacementGoal {
    let order = standings(&context.scores);
    let rank = order
        .iter()
        .position(|&player| player == context.player)
        .unwrap_or(3);
    let own_score = context.scores[context.player];
    let gap_to_next = rank.checked_sub(1).map(|index| {
        context.scores[order[index]]
            .saturating_sub(own_score)
            .max(0)
    });
    let direct_ron_points = gap_to_next.map(points_for_direct_overtake);
    let is_final_regular_hand = context.round_wind >= 1 && context.round_index >= 3;
    PlacementGoal {
        rank,
        direct_ron_points,
        rank_up_bonus: match rank {
            1 => 40_000,
            2 | 3 => 20_000,
            _ => 0,
        },
        is_final_regular_hand,
        dealer_win_keeps_condition_alive: is_final_regular_hand && context.player == context.dealer,
    }
}

pub(crate) fn south_four_condition(context: &MatchContext) -> Option<SouthFourCondition> {
    if context.round_wind != 1 || context.round_index >= 3 {
        return None;
    }

    let hands_until_final = 3usize.saturating_sub(usize::from(context.round_index));
    let final_dealer = (context.dealer + hands_until_final) % 4;
    let goal = placement_goal(context);
    let heuristic_accessibility: f64 = match goal.direct_ron_points {
        None => 1.0,
        Some(points) if points <= 1_000 => 0.96,
        Some(points) if points <= 2_000 => 0.90,
        Some(points) if points <= 3_900 => 0.78,
        Some(points) if points <= 8_000 => 0.58,
        Some(points) if points <= 12_000 => 0.38,
        Some(points) if points <= 16_000 => 0.22,
        Some(points) if points <= 32_000 => 0.08,
        Some(_) => 0.02,
    };
    let player_is_final_dealer = context.player == final_dealer;
    let accessibility = if player_is_final_dealer && goal.rank > 0 {
        heuristic_accessibility + 0.12
    } else {
        heuristic_accessibility
    };

    Some(SouthFourCondition {
        direct_ron_points: goal.direct_ron_points,
        accessibility: accessibility.min(1.0),
        player_is_final_dealer,
    })
}

/// Adapts the three CPU priorities to the value of the whole hanchan.
///
/// The base hand evaluator still decides how fast, valuable, and safe an action is.
/// This layer only changes how much each axis matters given the round and standings.
/// It intentionally grows stronger toward South 4, following the global-reward idea
/// that a locally attractive hand can be wrong when it damages final placement.
pub(crate) fn situation_axis_weights(context: &MatchContext) -> AxisWeights {
    let order = standings(&context.scores);
    let goal = placement_goal(context);
    let rank = goal.rank;
    let own_score = context.scores[context.player];
    let gap_below = order
        .get(rank + 1)
        .map(|&player| own_score.saturating_sub(context.scores[player]));
    let phase = phase_importance(context);

    let mut weights = AxisWeights {
        speed: 1.0,
        value: 1.0,
        safety: 1.0,
    };

    match rank {
        // A late leader values avoiding a rank-changing deal-in. With a narrow lead,
        // a quick inexpensive win remains useful, so speed is not simply discarded.
        0 => {
            let lead = gap_below.unwrap_or(0).max(0) as f64;
            let lead_strength = (lead / 12_000.0).clamp(0.0, 1.0);
            weights.safety += phase * (0.20 + 0.28 * lead_strength);
            weights.speed += phase * 0.18 * (1.0 - lead_strength);
            weights.value -= phase * (0.10 + 0.10 * lead_strength);
        }
        // Last place needs different priorities for a cheap overtake and a large gap.
        3 => {
            let required_points = goal.direct_ron_points.unwrap_or(0) as f64;
            let final_child = goal.is_final_regular_hand && !goal.dealer_win_keeps_condition_alive;
            if final_child && required_points > 32_000.0 {
                // A normal single hand no longer provides a realistic rank-up route.
                // Keep playing positive-EV mahjong for raw-score recovery instead of
                // forcing an implausible yakuman chase or abandoning the hand entirely.
                weights.speed += phase * 0.06;
                weights.value += phase * 0.12;
                weights.safety += phase * 0.02;
            } else if required_points <= 2_000.0 {
                weights.speed += phase * 0.30;
                weights.value += phase * 0.06;
                weights.safety -= phase * 0.16;
            } else if required_points <= 3_900.0 {
                weights.speed += phase * 0.16;
                weights.value += phase * 0.24;
                weights.safety -= phase * 0.24;
            } else {
                let large_gap = ((required_points - 3_900.0) / 12_100.0).clamp(0.0, 1.0);
                weights.speed -= phase * 0.04 * large_gap;
                weights.value += phase * (0.34 + 0.12 * large_gap);
                if goal.is_final_regular_hand && !goal.dealer_win_keeps_condition_alive {
                    // In the final child hand there is no later condition left to
                    // preserve. Accept more risk when a substantial hand is the only
                    // placement route, while keeping the lower clamp as a guardrail.
                    weights.safety -= phase * (0.24 + 0.08 * large_gap);
                } else {
                    // Before the final hand, another deal-in can erase the remaining
                    // route. Preserve that option instead of pushing unconditionally.
                    weights.safety += phase * (0.05 + 0.05 * large_gap);
                }
            }
        }
        // In the middle ranks, the distance to the next rank decides whether a quick
        // hand or a valuable hand is more useful. A close pursuer adds protection value.
        _ => {
            let required_points = goal.direct_ron_points.unwrap_or(0) as f64;
            if required_points <= 2_000.0 {
                weights.speed += phase * 0.22;
                weights.value += phase * 0.05;
            } else if required_points <= 3_900.0 {
                weights.speed += phase * 0.12;
                weights.value += phase * 0.18;
            } else {
                weights.value += phase * 0.28;
            }

            if let Some(gap) = gap_below {
                let close_pursuer = (1.0 - f64::from(gap.max(0)) / 6_000.0).clamp(0.0, 1.0);
                weights.safety += phase * 0.16 * close_pursuer;
            }
        }
    }

    // South 1–3 have value beyond the current hand: their result defines which
    // comeback or placement-preservation routes remain in South 4. The influence
    // grows toward South 3, but never replaces speed/value/safety hand evaluation.
    if let Some(condition) = south_four_condition(context) {
        let option = south_four_option_importance(context);
        match rank {
            0 => {
                // Entering the final hand in first place is itself a valuable option.
                // A narrow lead still keeps some speed value through the main weights.
                weights.safety += option * 0.10;
                weights.speed += option * 0.03;
            }
            3 => {
                let required_points = condition.direct_ron_points.unwrap_or(0);
                if required_points <= 3_900 {
                    // Preserve a cheap, realistic last-hand condition. A fast current
                    // win improves it, while a needless deal-in can destroy it.
                    weights.speed += option * 0.10;
                    weights.value += option * 0.03;
                    weights.safety += option * 0.10;
                } else if required_points <= 8_000 {
                    weights.speed += option * 0.05;
                    weights.value += option * 0.12;
                    weights.safety += option * 0.09;
                } else if required_points <= 16_000 {
                    // Improve a difficult condition now, without treating every push
                    // as mandatory: losing more points can make South 4 unrealistic.
                    weights.value += option * 0.18;
                    weights.safety += option * 0.08;
                } else {
                    // When the route is already remote, prefer balanced raw recovery
                    // over blindly forcing a single huge hand before South 4.
                    weights.value += option * 0.12;
                    weights.safety += option * 0.12;
                }

                if condition.player_is_final_dealer {
                    // A South-4 dealer can continue after a cheap win, so the current
                    // hand need not force all required value at once.
                    weights.speed += option * 0.07;
                    weights.value -= option * 0.04;
                    weights.safety += option * 0.03;
                }
            }
            _ => {
                // Middle places improve the route upward while protecting against a
                // lower player turning South 4 into a comeback hand against us.
                weights.speed += option * 0.05 * condition.accessibility;
                weights.value += option * 0.13 * (1.0 - condition.accessibility);
                weights.safety += option * 0.06;
                if condition.player_is_final_dealer {
                    weights.speed += option * 0.04;
                }
            }
        }
    }

    // Dealer wins are worth more and repeat the dealer turn, so both speed and value
    // rise slightly. This is deliberately smaller than the South-4 placement effects.
    if context.player == context.dealer {
        weights.speed += 0.08;
        weights.value += 0.10;
        weights.safety -= 0.06;
    }
    if goal.dealer_win_keeps_condition_alive && rank > 0 {
        // In South 4, any dealer win preserves another hand. A cheap win can therefore
        // keep a future rank-up condition alive instead of ending the hanchan in place.
        weights.speed += 0.18;
    }

    // Honba makes a deal-in more expensive; riichi sticks make winning the current hand
    // more valuable. Both are bounded so they cannot dominate hand quality.
    weights.safety += f64::from(context.honba.min(5)) * 0.012;
    weights.speed += f64::from(context.riichi_sticks.min(4)) * 0.02;

    AxisWeights {
        speed: weights.speed.clamp(0.72, 1.48),
        value: weights.value.clamp(0.72, 1.52),
        safety: weights.safety.clamp(0.62, 1.55),
    }
}

/// Chooses one explicit match objective, then attaches the already calibrated
/// speed/value/safety weights. Keeping classification separate from candidate
/// scoring makes the decision hierarchy inspectable without discarding the
/// placement calibration that has survived paired-seed tests.
pub(crate) fn strategic_policy(context: &MatchContext) -> StrategicPolicy {
    strategic_policy_with_raw_recovery(context, context.raw_score_recovery)
}

/// Research override; product defaults are resolved per seat capability.
/// OFF removes raw-only recovery in the final regular hand, not the value of
/// points that can still improve placement in earlier hands.
pub(crate) fn raw_score_recovery_enabled() -> bool {
    true
}

fn strategic_policy_with_raw_recovery(
    context: &MatchContext,
    raw_recovery: bool,
) -> StrategicPolicy {
    let goal = placement_goal(context);
    let phase_strength = phase_importance(context);
    let required = goal.direct_ron_points;
    let final_child = goal.is_final_regular_hand && !goal.dealer_win_keeps_condition_alive;
    let objective = if final_child && required.is_some_and(|points| points > 32_000) {
        // No realistic ordinary one-hand route remains. Keep positive raw-score
        // expectation instead of forcing a nominal yakuman-only policy.
        if raw_recovery {
            StrategicObjective::RecoverRawScore
        } else {
            StrategicObjective::BuildRequiredValue
        }
    } else if context.round_wind >= 1 && goal.rank == 0 {
        StrategicObjective::ProtectPlacement
    } else if phase_strength >= 0.30 && required.is_some_and(|points| points <= 3_900) {
        StrategicObjective::FastRankUp
    } else if phase_strength >= 0.45
        && required.is_some_and(|points| (4_000..=32_000).contains(&points))
    {
        StrategicObjective::BuildRequiredValue
    } else {
        StrategicObjective::Balanced
    };

    StrategicPolicy {
        objective,
        axis_weights: situation_axis_weights(context),
        rank: goal.rank,
        direct_ron_points: required,
        phase_strength,
    }
}

/// Scales danger against a specific opponent by the damage that an ordinary ron would
/// do to the player's match result. A direct rival who can cross us in South 4 therefore
/// matters more than an opponent whose win cannot change our placement.
pub(crate) fn deal_in_consequence(context: &MatchContext, target: usize) -> f64 {
    if target == context.player || target >= 4 {
        return 1.0;
    }
    let ron_points = if target == context.dealer {
        12_000
    } else {
        8_000
    } + i32::from(context.honba) * 300;
    deal_in_consequence_for_points(context, target, ron_points)
}

/// Placement and future-condition damage for a concrete ron payment.
///
/// The original entry point keeps the conventional mangan-sized reference.
/// Public-information hand reading can call this variant for every branch of
/// its estimated point distribution.
pub(crate) fn deal_in_consequence_for_points(
    context: &MatchContext,
    target: usize,
    ron_points: i32,
) -> f64 {
    if target == context.player || target >= 4 || ron_points <= 0 {
        return 1.0;
    }
    let mut after_scores = context.scores;
    after_scores[context.player] = after_scores[context.player].saturating_sub(ron_points);
    after_scores[target] = after_scores[target].saturating_add(ron_points);
    let placement_delta = expected_match_utility_delta(
        context,
        &[ScoreOutcome {
            probability: 1.0,
            scores_after: after_scores,
        }],
    );
    let relative_damage = ((-placement_delta) / f64::from(ron_points) - 1.0).clamp(0.0, 1.6);
    let final_condition_damage = south_four_condition(context)
        .map(|before_condition| {
            let mut after_context = *context;
            after_context.scores = after_scores;
            let after_accessibility = south_four_condition(&after_context)
                .map(|condition| condition.accessibility)
                .unwrap_or(before_condition.accessibility);
            (before_condition.accessibility - after_accessibility).max(0.0)
        })
        .unwrap_or(0.0);
    1.0 + phase_importance(context) * relative_damage
        + south_four_option_importance(context) * final_condition_damage * 1.35
}

/// Converts any complete candidate outcome distribution to one common unit:
/// expected raw points plus M.LEAGUE placement points relative to now.
pub(crate) fn expected_match_utility_delta(
    context: &MatchContext,
    outcomes: &[ScoreOutcome],
) -> f64 {
    let before = placement_utility(&context.scores, context.player);
    outcomes
        .iter()
        .filter(|outcome| outcome.probability.is_finite() && outcome.probability > 0.0)
        .map(|outcome| {
            outcome.probability.clamp(0.0, 1.0)
                * (placement_utility(&outcome.scores_after, context.player) - before)
        })
        .sum()
}

pub(crate) fn rank_of(scores: &[i32; 4], player: usize) -> usize {
    standings(scores)
        .iter()
        .position(|&candidate| candidate == player)
        .unwrap_or(3)
}

fn points_for_direct_overtake(gap: i32) -> i32 {
    let half_swing = (gap.saturating_add(100) + 1) / 2;
    ((half_swing + 99) / 100) * 100
}

fn phase_importance(context: &MatchContext) -> f64 {
    let hand_index =
        usize::from(context.round_wind.min(1)) * 4 + usize::from(context.round_index.min(3));
    let progress = hand_index as f64 / 7.0;
    0.12 + 0.88 * progress.powf(1.7)
}

fn south_four_option_importance(context: &MatchContext) -> f64 {
    if context.round_wind != 1 {
        return 0.0;
    }
    match context.round_index {
        0 => 0.30,
        1 => 0.60,
        2 => 0.92,
        _ => 0.0,
    }
}

fn standings(scores: &[i32; 4]) -> [usize; 4] {
    let mut players = [0, 1, 2, 3];
    players.sort_by(|&left, &right| {
        scores[right]
            .cmp(&scores[left])
            .then_with(|| left.cmp(&right))
    });
    players
}

fn placement_utility(scores: &[i32; 4], player: usize) -> f64 {
    // M.LEAGUE's placement points (+50/+10/-10/-30) expressed as match points.
    const PLACEMENT_POINTS: [f64; 4] = [50_000.0, 10_000.0, -10_000.0, -30_000.0];
    let order = standings(scores);
    let rank = order
        .iter()
        .position(|&candidate| candidate == player)
        .unwrap_or(3);
    f64::from(scores[player]) + PLACEMENT_POINTS[rank]
}
