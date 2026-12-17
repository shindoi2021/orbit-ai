//! NAGA80 V4: generalized, research-only continuation mechanisms.
//!
//! These change simulated choices and opponent windows, not case-specific
//! root bonuses. The one-cycle call head start is a structural hypothesis;
//! the learned call probability does not validate that causal effect.
use super::*;

#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq)]
pub(super) struct Mode {
    pub commitment: bool,
    pub safety: bool,
    pub calls: bool,
}

impl Mode {
    pub fn resolve(_: CpuCapabilities) -> Self {
        Self::default()
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub(super) struct Counters {
    pub tenpai_comparisons: u64,
    pub dama_selected: u64,
    pub fold_selected: u64,
    pub safety_comparisons: u64,
    pub safer_selected: u64,
    pub shape_advice_available: u64,
    pub shape_advice_used: u64,
    pub shape_advice_guarded: u64,
    pub shape_forecast_conserved_draws: u64,
    pub shape_forecast_call_fallback_draws: u64,
    pub shape_forecast_no_extra_draw: u64,
    pub shape_future_riichi_paid_paths: u64,
}

impl Counters {
    pub fn since(self, before: Self) -> Self {
        Self {
            tenpai_comparisons: self.tenpai_comparisons - before.tenpai_comparisons,
            dama_selected: self.dama_selected - before.dama_selected,
            fold_selected: self.fold_selected - before.fold_selected,
            safety_comparisons: self.safety_comparisons - before.safety_comparisons,
            safer_selected: self.safer_selected - before.safer_selected,
            shape_advice_available: self.shape_advice_available - before.shape_advice_available,
            shape_advice_used: self.shape_advice_used - before.shape_advice_used,
            shape_advice_guarded: self.shape_advice_guarded - before.shape_advice_guarded,
            shape_forecast_conserved_draws: self.shape_forecast_conserved_draws
                - before.shape_forecast_conserved_draws,
            shape_forecast_call_fallback_draws: self.shape_forecast_call_fallback_draws
                - before.shape_forecast_call_fallback_draws,
            shape_forecast_no_extra_draw: self.shape_forecast_no_extra_draw
                - before.shape_forecast_no_extra_draw,
            shape_future_riichi_paid_paths: self.shape_future_riichi_paid_paths
                - before.shape_future_riichi_paid_paths,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub(super) struct Diagnostics {
    pub counters: Counters,
    pub root_call_probabilities: [f64; 4],
    pub first_window_hazard_increase: f64,
}

/// Non-winning mass that has actually paid a future 1,000-point stick.
/// Winning branches recover their own stick and have no net deposit cost.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub(super) struct FutureRiichiCost {
    pub deal_in: [f64; 4],
    pub other_win: f64,
    pub exhaustive_tenpai: f64,
    pub exhaustive_noten: f64,
}

impl FutureRiichiCost {
    pub fn total(self) -> f64 {
        self.deal_in.iter().sum::<f64>()
            + self.other_win
            + self.exhaustive_tenpai
            + self.exhaustive_noten
    }

    pub fn scale(&mut self, scale: f64) {
        self.deal_in.iter_mut().for_each(|p| *p *= scale);
        self.other_win *= scale;
        self.exhaustive_tenpai *= scale;
        self.exhaustive_noten *= scale;
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct TenpaiKey {
    hand: Vec<u32>,
    melds: Vec<(bool, Vec<u8>)>,
    seen: [u8; 34],
    furiten: [bool; 34],
    discard: u8,
    cycle: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Commitment {
    Dama,
    Riichi,
    Fold,
}

/// Compare dama, riichi and finite-inventory retreat over the remaining
/// calibrated windows. Unlike H030-v18 this does not transplant the staged
/// base-policy weights into every hypothetical discard. Future dama remains
/// free to rebuild in the outer simulation. The fixed-wait comparator itself
/// adds no speculative improvement bonus to either attacking branch.
pub(super) fn choose_future_commitment(
    observation: &Observation,
    decision: &CpuDecisionContext,
    state: &FullCompletionRolloutState,
    cycle: usize,
) -> Commitment {
    if !decision.abstract_mode.commitment {
        return if state.melds.iter().all(|meld| !meld.opened) {
            Commitment::Riichi
        } else {
            Commitment::Dama
        };
    }
    let mut hand = state.hand.clone();
    hand.sort_unstable();
    let key = TenpaiKey {
        hand,
        melds: state
            .melds
            .iter()
            .map(|m| (m.opened, m.tiles.clone()))
            .collect(),
        seen: state.future_seen,
        furiten: state.future_furiten,
        discard: state.current_discard_type,
        cycle,
    };
    decision.abstract_counters.borrow_mut().tenpai_comparisons += 1;
    if let Some(&chosen) = decision.abstract_tenpai_cache.borrow().get(&key) {
        count_commitment(decision, chosen);
        return chosen;
    }
    let dama = fixed_wait_return(observation, decision, state, cycle, false);
    let riichi = if state.melds.iter().any(|meld| meld.opened)
        || decision.public.match_context.scores[usize::from(observation.player_id)] < 1_000
        || usize::from(observation.tiles_remaining) < cycle.saturating_mul(4).saturating_add(4)
    {
        f64::NEG_INFINITY
    } else {
        fixed_wait_return(observation, decision, state, cycle, true)
    };
    let fold = fixed_wait_return_with_fold(observation, decision, state, cycle);
    let chosen = if fold > dama.max(riichi) {
        Commitment::Fold
    } else if riichi > dama {
        Commitment::Riichi
    } else {
        Commitment::Dama
    };
    decision
        .abstract_tenpai_cache
        .borrow_mut()
        .insert(key, chosen);
    count_commitment(decision, chosen);
    chosen
}

fn count_commitment(decision: &CpuDecisionContext, choice: Commitment) {
    let mut counters = decision.abstract_counters.borrow_mut();
    match choice {
        Commitment::Dama => counters.dama_selected += 1,
        Commitment::Fold => counters.fold_selected += 1,
        Commitment::Riichi => {}
    }
}

/// Conservative retreat comparison: the current discard still has its risk,
/// and each later cycle spends a different tile from the known inventory.
/// Once it is exhausted, expected draw risk replaces that inventory. There is
/// no zero-risk fold assumption and no infinitely reusable genbutsu. Winning
/// before the first retreat discard remains possible; later improvement is
/// reserved for the outer sampled simulation rather than credited twice.
pub(super) fn fixed_wait_return_with_fold(
    observation: &Observation,
    decision: &CpuDecisionContext,
    state: &FullCompletionRolloutState,
    start_cycle: usize,
) -> f64 {
    let cycles = usize::from(observation.tiles_remaining.div_ceil(4)).clamp(1, 18);
    let values = rollout_tenpai_values(observation, state, decision);
    let profile = rollout_wait_profile(observation, state, decision);
    let wall = (decision.public.live_wall_total
        - state.future_seen.iter().map(|&n| f64::from(n)).sum::<f64>())
    .max(1.0);
    let mut inventory = state.hand.clone();
    let mut projection = FullCompletionProjection::default();
    let mut active = 1.0;
    for cycle in start_cycle..cycles {
        let calibration = completion_cycle_calibration(
            observation,
            if state.melds.iter().all(|m| !m.opened) {
                CompletionRoute::Closed
            } else {
                CompletionRoute::Open
            },
            cycle,
            Some(decision),
        );
        if cycle == start_cycle
            && let Some(profile) = profile
        {
            let ron = active
                * candidate_ron_hazard(
                    calibration,
                    profile.ron_public_copies,
                    f64::from(profile.ron_wait_types),
                    f64::from(profile.permanent_furiten as u8),
                );
            projection.ron += ron;
            projection
                .ron_score_mass
                .add_scaled(&values.ron.score_mass, ron);
            accumulate_win_objective_outcomes(
                observation,
                &mut projection,
                ron,
                &values.ron,
                false,
            );
            active -= ron;
        }
        let discard_type = if cycle == start_cycle {
            Some(state.current_discard_type)
        } else {
            let risk = risk_vector(observation, decision, cycle);
            let index = inventory
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    risk[(**a / 4) as usize].total_cmp(&risk[(**b / 4) as usize])
                })
                .map(|(i, _)| i);
            index.map(|index| (inventory.remove(index) / 4) as u8)
        };
        let (share, targets) = discard_type
            .map(|tile| continuation_deal_in_distribution(observation, tile, cycle, decision))
            .unwrap_or_else(|| {
                expected_draw_deal_in_distribution(observation, decision, state, cycle)
            });
        let end = active * calibration.opponent_win_before_next_draw;
        projection.deal_in += end * share;
        for target in 0..4 {
            projection.deal_in_by_target[target] += end * share * targets[target];
        }
        projection.other_win += end * (1.0 - share);
        active -= end;
        let exhaustive = active * calibration.exhaustive_before_next_draw;
        if cycle == start_cycle {
            projection.exhaustive_tenpai += exhaustive;
        } else {
            projection.exhaustive_noten += exhaustive;
        }
        active -= exhaustive;
        if cycle == start_cycle
            && let Some(profile) = profile
        {
            let tsumo = active * (profile.tsumo_live_copies / wall).clamp(0.0, 1.0);
            projection.tsumo += tsumo;
            projection
                .tsumo_score_mass
                .add_scaled(&values.tsumo.score_mass, tsumo);
            accumulate_win_objective_outcomes(
                observation,
                &mut projection,
                tsumo,
                &values.tsumo,
                true,
            );
            active -= tsumo;
        }
    }
    if start_cycle >= cycles {
        projection.exhaustive_tenpai += active;
    } else {
        projection.exhaustive_noten += active;
    }
    let action = Action::new(
        ActionType::Discard,
        Some(representative_non_red_tile(state.current_discard_type)),
        vec![],
        Some(observation.player_id),
    );
    full_completion_match_utility_with_declaration(
        observation,
        &action,
        decision,
        projection,
        false,
    )
}

fn expected_draw_deal_in_distribution(
    observation: &Observation,
    decision: &CpuDecisionContext,
    state: &FullCompletionRolloutState,
    cycle: usize,
) -> (f64, [f64; 4]) {
    let mut total = 0.0;
    let mut risk = [0.0; 4];
    for tile_type in 0..34 {
        let live = (decision.attack_live_copies(tile_type)
            - f64::from(state.future_seen[tile_type]))
        .max(0.0);
        let (share, targets) =
            continuation_deal_in_distribution(observation, tile_type as u8, cycle, decision);
        for target in 0..4 {
            risk[target] += live * share * targets[target];
        }
        total += live;
    }
    let risk_total = risk.iter().sum::<f64>();
    if total <= 1e-12 || risk_total <= 1e-12 {
        return (0.0, [0.0; 4]);
    }
    (risk_total / total, risk.map(|r| r / risk_total))
}

fn continuation_deal_in_distribution(
    observation: &Observation,
    tile_type: u8,
    cycle: usize,
    decision: &CpuDecisionContext,
) -> (f64, [f64; 4]) {
    // This research comparator uses the public opponent continuation model,
    // as frozen v9 and the product do. The legacy table-wide 8% floor would
    // create impossible genbutsu deal-ins when no global CLI mode is set.
    rollout_deal_in_distribution_with_mode(observation, tile_type, cycle, decision, true)
}

pub(super) fn resolve_fold(
    observation: &Observation,
    decision: &CpuDecisionContext,
    candidates: &[Continuation],
    cycle: usize,
) -> usize {
    let risk = risk_vector(observation, decision, cycle);
    candidates
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            risk[usize::from(a.discard / 4)]
                .total_cmp(&risk[usize::from(b.discard / 4)])
                .then_with(|| a.shanten.cmp(&b.shanten))
                .then_with(|| b.quality.total_cmp(&a.quality))
                .then_with(|| a.discard.cmp(&b.discard))
        })
        .map(|(index, _)| index)
        .unwrap_or(0)
}

pub(super) fn fixed_wait_return(
    observation: &Observation,
    decision: &CpuDecisionContext,
    initial: &FullCompletionRolloutState,
    start_cycle: usize,
    riichi: bool,
) -> f64 {
    let Some(projection) =
        fixed_wait_projection(observation, decision, initial, start_cycle, riichi)
    else {
        return if riichi { -1_000.0 } else { 0.0 };
    };
    let action = Action::new(
        ActionType::Discard,
        Some(representative_non_red_tile(initial.current_discard_type)),
        vec![],
        Some(observation.player_id),
    );
    full_completion_match_utility_with_declaration(
        observation,
        &action,
        decision,
        projection,
        riichi,
    )
}

pub(super) fn fixed_wait_projection(
    observation: &Observation,
    decision: &CpuDecisionContext,
    initial: &FullCompletionRolloutState,
    start_cycle: usize,
    riichi: bool,
) -> Option<FullCompletionProjection> {
    let mut state = initial.clone();
    state.assumed_riichi = riichi;
    let profile = rollout_wait_profile(observation, &state, decision)?;
    let values = rollout_tenpai_values(observation, &state, decision);
    let cycles = usize::from(observation.tiles_remaining.div_ceil(4)).clamp(1, 18);
    let mut projection = FullCompletionProjection::default();
    let mut active = 1.0;
    let wall = (decision.public.live_wall_total
        - state.future_seen.iter().map(|&n| f64::from(n)).sum::<f64>())
    .max(1.0);
    for cycle in start_cycle..cycles {
        let calibration = completion_cycle_calibration(
            observation,
            rollout_completion_route(&state),
            cycle,
            Some(decision),
        );
        let ron = active
            * candidate_ron_hazard(
                calibration,
                profile.ron_public_copies,
                f64::from(profile.ron_wait_types),
                f64::from(profile.permanent_furiten as u8),
            );
        projection.ron += ron;
        projection
            .ron_score_mass
            .add_scaled(&values.ron.score_mass, ron);
        accumulate_win_objective_outcomes(observation, &mut projection, ron, &values.ron, false);
        active -= ron;
        // The current discard is already known and common to dama, riichi
        // and fold. Price that tile before averaging unknown later draws.
        // Later risks are advanced to their own cycle rather than frozen at
        // the first window.
        let (share, targets) = if cycle == start_cycle {
            continuation_deal_in_distribution(
                observation,
                state.current_discard_type,
                cycle,
                decision,
            )
        } else {
            expected_draw_deal_in_distribution(observation, decision, &state, cycle)
        };
        let end = active * calibration.opponent_win_before_next_draw;
        projection.deal_in += end * share;
        for target in 0..4 {
            projection.deal_in_by_target[target] += end * share * targets[target];
        }
        projection.other_win += end * (1.0 - share);
        active -= end;
        let draw_end = active * calibration.exhaustive_before_next_draw;
        projection.exhaustive_tenpai += draw_end;
        active -= draw_end;
        let tsumo = active * (profile.tsumo_live_copies / wall).clamp(0.0, 1.0);
        projection.tsumo += tsumo;
        projection
            .tsumo_score_mass
            .add_scaled(&values.tsumo.score_mass, tsumo);
        accumulate_win_objective_outcomes(observation, &mut projection, tsumo, &values.tsumo, true);
        active -= tsumo;
    }
    projection.exhaustive_tenpai += active;
    projection.conditional_ron_points = values.ron.expected_points();
    projection.conditional_tsumo_points = values.tsumo.expected_points();
    Some(projection)
}

#[derive(Clone, Debug)]
pub(super) struct Continuation {
    pub hand: Vec<u32>,
    pub discard: u8,
    pub shanten: i32,
    pub quality: f64,
    pub effective: f64,
    pub value: f64,
}

pub(super) fn offense_dominates(candidate: &Continuation, baseline: &Continuation) -> bool {
    candidate.shanten <= baseline.shanten
        && candidate.quality + 1e-9 >= baseline.quality
        && candidate.effective + 1e-9 >= baseline.effective
        && candidate.value + 1e-9 >= baseline.value
}

/// Preserve a safer immediate discard and emergency inventory only when the
/// candidate does not lose shanten, live progress or the existing hand value.
/// This is a Pareto resolver; there is no 6th-turn trigger or safety bonus.
pub(super) fn resolve_safety(
    observation: &Observation,
    decision: &CpuDecisionContext,
    candidates: &[Continuation],
    baseline: usize,
    cycle: usize,
) -> usize {
    if !decision.abstract_mode.safety {
        return baseline;
    }
    decision.abstract_counters.borrow_mut().safety_comparisons += 1;
    if candidates
        .iter()
        .filter(|c| offense_dominates(c, &candidates[baseline]))
        .count()
        <= 1
    {
        return baseline;
    }
    let risk = risk_vector(observation, decision, cycle);
    let reserve_risk = risk_vector(observation, decision, cycle + 1);
    let reserve = |c: &Continuation| {
        c.hand
            .iter()
            .map(|&tile| reserve_risk[(tile / 4) as usize])
            .fold(1.0, f64::min)
    };
    let current = &candidates[baseline];
    let current_risk = risk[usize::from(current.discard / 4)];
    let current_reserve = reserve(current);
    let selected = candidates
        .iter()
        .enumerate()
        .filter(|(_, c)| offense_dominates(c, current))
        .filter(|(_, c)| {
            risk[usize::from(c.discard / 4)] <= current_risk + 1e-9
                && reserve(c) <= current_reserve + 1e-9
        })
        .min_by(|(_, a), (_, b)| {
            (risk[usize::from(a.discard / 4)] + reserve(a))
                .total_cmp(&(risk[usize::from(b.discard / 4)] + reserve(b)))
                .then_with(|| b.quality.total_cmp(&a.quality))
                .then_with(|| a.discard.cmp(&b.discard))
        })
        .map_or(baseline, |(index, _)| index);
    // Identical safety is not permission to change the frozen tie-break.
    let winner = &candidates[selected];
    let improves = risk[usize::from(winner.discard / 4)] < current_risk - 1e-9
        || reserve(winner) < current_reserve - 1e-9;
    if selected != baseline && improves {
        decision.abstract_counters.borrow_mut().safer_selected += 1;
        selected
    } else {
        baseline
    }
}

fn risk_vector(
    observation: &Observation,
    decision: &CpuDecisionContext,
    cycle: usize,
) -> [f64; 34] {
    if let Some(&cached) = decision.abstract_risk_cache.borrow().get(&cycle) {
        return cached;
    }
    let risk = std::array::from_fn(|tile_type| {
        rollout_direct_ron_distribution(observation, tile_type as u8, cycle, decision).0
    });
    decision
        .abstract_risk_cache
        .borrow_mut()
        .insert(cycle, risk);
    risk
}

/// Split a non-winning score outcome by whether a future stick was paid.
/// A winner takes it; an exhaustive draw carries it to the next hand.
pub(super) fn append_deposit_outcome(
    outcomes: &mut Vec<ScoreOutcome>,
    probability: f64,
    deposit_mass: f64,
    scores: [i32; 4],
    player: usize,
    winner: Option<usize>,
) {
    let paid = deposit_mass.clamp(0.0, probability.max(0.0));
    if probability > paid {
        outcomes.push(ScoreOutcome {
            probability: probability - paid,
            scores_after: scores,
        });
    }
    if paid > 0.0 {
        let mut scores = scores;
        scores[player] = scores[player].saturating_sub(1_000);
        if let Some(winner) = winner {
            scores[winner] = scores[winner].saturating_add(1_000);
        }
        outcomes.push(ScoreOutcome {
            probability: paid,
            scores_after: scores,
        });
    }
}
