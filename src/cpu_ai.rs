use std::cell::{Cell, OnceCell, RefCell};
use std::cmp::Ordering;
use std::collections::HashMap;

use riichienv_core::action::{Action, ActionType};
use riichienv_core::hand_evaluator::HandEvaluator;
use riichienv_core::observation::Observation;
use riichienv_core::parser::tid_to_mjai;
use riichienv_core::shanten::{calculate_shanten, calculate_shanten_after_draws};
use riichienv_core::types::{Conditions, Meld, MeldType, Wind};
use serde::Serialize;

use crate::cpu_policy::{CpuCapabilities, CpuStrengthLevel};

use crate::opponent_value::{
    HandReadEvidence, OpponentBeliefSnapshot, OpponentProfiles, TileBelief,
    deal_in_impact_multiplier_with_belief, deal_in_rank_loss_probability_with_belief,
    estimate_opponent_value_with_belief, hand_read_evidence, neutral_expected_counts,
    opponent_belief_snapshot_with_sequence_reading, public_only_opponent_belief_snapshot,
    public_visible_type_counts,
};

// The standalone policy has no equipment, private reveals or skill modifiers.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SkillSignals {
    known_opponent_tiles: [f64; 34],
}
impl SkillSignals {
    pub(crate) fn neutral() -> Self {
        Self {
            known_opponent_tiles: [0.; 34],
        }
    }
    fn multiplier(self, _seat: usize) -> f64 {
        1.0
    }
}

use crate::strategy_context::{
    AxisWeights, MatchContext, PlacementGoal, ScoreOutcome, StrategicObjective, StrategicPolicy,
    expected_match_utility_delta, placement_goal, rank_of, south_four_condition, strategic_policy,
};

mod abstract_planning;
mod explainable_unified;
mod shape_graph;

mod yaku_planning;
pub(crate) use yaku_planning::YakuPlanSnapshot;
use yaku_planning::yaku_plan_snapshots;

#[derive(Clone, Copy, Debug)]
struct CpuPersona {
    id: &'static str,
    name: &'static str,
    style: &'static str,
    speed_weight: f64,
    value_weight: f64,
    safety_weight: f64,
    /// Above 1.0 accepts a little more call utility; below 1.0 preserves menzen.
    call_weight: f64,
    /// Scales only the deviation created by standings/round context.
    placement_weight: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CpuPersonaSnapshot {
    pub player: u8,
    pub id: &'static str,
    pub name: &'static str,
    pub style: &'static str,
    pub speed_weight: u8,
    pub value_weight: u8,
    pub safety_weight: u8,
    pub call_weight: u8,
    pub placement_weight: u8,
}

#[derive(Clone, Copy, Debug)]

struct DiscardEvaluation {
    utility: f64,
    shanten: i32,
    ukeire: i32,
    effective_types: i32,
    inferred_ukeire: f64,
    value_access: f64,
    dora_access: f64,
    speed: f64,
    value: f64,
    danger: f64,
    safety_reserve: f64,
    agari_ease: Option<AgariEaseProjection>,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct KanEvaluation {
    utility: f64,
    projected_shanten: f64,
    projected_ukeire: f64,
    shape_gain: f64,
    dora_balance: f64,
    chankan_penalty: f64,
    riichi_dora_penalty: f64,
    yaku_penalty: f64,
    ippatsu_adjustment: f64,
    placement_adjustment: f64,
    daiminkan_commitment_penalty: f64,
    late_wall_penalty: f64,
    rinshan_completion_share: f64,
}

#[derive(Clone, Copy, Debug)]
struct KanDrawProjection {
    expected_utility: f64,
    expected_shanten: f64,
    expected_ukeire: f64,
    rinshan_completion_share: f64,
}

/// Certain public facts are frozen before any inference is made. Opponent
/// beliefs and our own action values are both conditioned on this same state,
/// preventing an inferred tile from silently replacing a visible fact.
#[derive(Clone, Copy, Debug)]
struct PublicDecisionState {
    match_context: MatchContext,
    visible_counts: [u8; 34],
    public_unseen_total: f64,
    live_wall_total: f64,
}

impl PublicDecisionState {
    fn new(observation: &Observation) -> Self {
        let visible_counts = public_visible_type_counts(observation);
        let public_unseen_total = visible_counts
            .iter()
            .map(|&visible| f64::from(4u8.saturating_sub(visible)))
            .sum();
        Self {
            match_context: match_context(observation),
            visible_counts,
            public_unseen_total,
            live_wall_total: f64::from(observation.tiles_remaining),
        }
    }

    fn public_remaining(self, tile_type: usize) -> f64 {
        f64::from(4u8.saturating_sub(self.visible_counts[tile_type]))
    }

    fn neutral_live_copies(self, tile_type: usize) -> f64 {
        if self.public_unseen_total <= f64::EPSILON {
            return 0.0;
        }
        self.public_remaining(tile_type) * self.live_wall_total / self.public_unseen_total
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct OffensiveProjection {
    inferred_ukeire: f64,
    value_access: f64,
    dora_access: f64,
}

/// Action-conditioned probability of reaching a legal ron or tsumo over time.
/// Early completion, eventual winability, and points conditional on winning
/// remain separate so that a quick cheap route cannot silently dominate a
/// slower route needed for placement recovery.
#[derive(Clone, Copy, Debug, Default)]

struct AgariEaseProjection {
    win_within_one_cycle: f64,
    win_within_three_cycles: f64,
    win_by_wall: f64,
    ron_by_wall: f64,
    tsumo_by_wall: f64,
    expected_cycles_given_win: f64,
    conditional_value: f64,
    expected_value: f64,
}

/// Public-information projection for shape development before tenpai.  It
/// enumerates every physically possible next draw, the legal discard variants
/// after that draw, and the remaining live copies.  Unlike `hand_connectivity`,
/// these values are probabilities/expectations rather than a fixed bonus for
/// holding a particular rank.
#[derive(Clone, Copy, Debug, Default)]
struct ShapeTransitionProjection {
    progress_within_one_draw: f64,
    progress_within_two_draws: f64,
    same_shanten_upgrade_probability: f64,
    /// Probability that the next physical draw either advances shanten or
    /// leaves the hand at the same shanten with strictly more live ukeire.
    /// This is the measurable counterpart of an early "soft" hand: no rank-5
    /// or middle-tile bonus is involved.
    productive_draw_probability: f64,
    /// Entropy-adjusted number of productive next-draw tile types. Two hands
    /// with equal productive mass are not equally flexible when one depends on
    /// a single tile type and the other can branch through several types.
    productive_draw_effective_types: f64,
    expected_next_ukeire: f64,
    /// Live-copy weighted lower quartile over every next-draw continuation.
    /// This separates average speed from resilience after an ordinary miss.
    lower_quartile_next_ukeire: f64,
    lower_quartile_following_progress: f64,
    /// Probability that the retained hand already has a value-honor pair (or
    /// better), or acquires a second copy of a retained singleton within the
    /// next four own draws. This is only a material-preservation diagnostic:
    /// it is deliberately not labelled a yaku, call, or win probability.
    value_honor_material_probability: f64,
    /// Expected number of distinct value-honor types that are already a pair
    /// (or meld), or become a pair within the same draw horizon. Unlike the
    /// probability above, this does not saturate when one yakuhai pair already
    /// exists and therefore preserves additional route diversity.
    expected_value_honor_material_types: f64,
    future_win_by_wall: f64,
    future_conditional_value: f64,
    call_progress_before_next_draw: f64,
}

impl ShapeTransitionProjection {
    fn combined_progress(self) -> f64 {
        1.0 - (1.0 - self.progress_within_two_draws).clamp(0.0, 1.0)
            * (1.0 - self.call_progress_before_next_draw).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ValueHonorMaterialProjection {
    any_probability: f64,
    expected_types: f64,
}

#[derive(Clone, Debug)]
struct ShapeDrawContinuation {
    hand: Vec<u32>,
    discarded: u8,
    shanten: i32,
    inferred_ukeire: f64,
    progress_by_following_draw: f64,
    agari_ease: Option<AgariEaseProjection>,
}

/// H028's action-conditioned forecast from the current discard until the hand
/// ends.  `tenpai_*` are reachability events; the six terminal fields are a
/// mutually exclusive distribution and therefore sum to one.
#[derive(Clone, Copy, Debug, Default)]
struct FullCompletionProjection {
    abstract_diagnostics: abstract_planning::Diagnostics,
    future_riichi_cost: abstract_planning::FutureRiichiCost,
    tenpai_within_three_cycles: f64,
    tenpai_by_wall: f64,
    ron: f64,
    tsumo: f64,
    deal_in: f64,
    other_win: f64,
    exhaustive_tenpai: f64,
    exhaustive_noten: f64,
    conditional_win_value: f64,
    expected_win_value: f64,
    expected_cycles_to_tenpai: f64,
    value_honor_call_by_wall: f64,
    deal_in_by_target: [f64; 4],
    conditional_ron_points: f64,
    conditional_tsumo_points: f64,
    /// Unconditional point-outcome masses. Keeping the discrete score tiers is
    /// necessary because an ura-dora that leaves a mangan unchanged has zero
    /// point value, while the same extra han can cross a placement boundary.
    ron_score_mass: WinScoreMass,
    tsumo_score_mass: WinScoreMass,
    /// Conditional-on-winning ura-dora diagnostics used by the explainable
    /// policy. These remain separate from point EV so the model can learn when
    /// a likely ura is capped and strategically irrelevant.
    conditional_expected_ura_han: f64,
    conditional_any_ura_probability: f64,
    conditional_ura_score_increase_probability: f64,
    conditional_ura_no_point_change_probability: f64,
    /// Unconditional probabilities from the same terminal rollout. These are
    /// hand-value/placement outcomes, not heuristic yaku bonuses.
    win_3900_or_more: f64,
    win_mangan_or_more: f64,
    win_haneman_or_more: f64,
    placement_gain_by_win: f64,
    /// Probability mass where Orbit deals in and finishes the branch at a
    /// worse rank. Opponent hand reading is allowed only in this safety path.
    deal_in_rank_loss: f64,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct CallOutcomeCacheKey {
    action_type: ActionType,
    tile: Option<u8>,
    consumed: Vec<u8>,
}

impl From<&Action> for CallOutcomeCacheKey {
    fn from(action: &Action) -> Self {
        Self {
            action_type: action.action_type,
            tile: action.tile,
            consumed: action.consume_tiles.clone(),
        }
    }
}

/// The call and pass branches share one normalized terminal vocabulary. This
/// keeps speed, winability, value, deal-in risk, and placement consequences
/// independently inspectable instead of hiding them in a single call bonus.
#[derive(Clone, Copy, Debug)]
struct CallOutcomeEvaluation {
    call: FullCompletionProjection,
    pass: FullCompletionProjection,
    call_match_utility: f64,
    pass_match_utility: f64,

    selected_discard: u8,

    selected_shanten: i32,
}

impl CallOutcomeEvaluation {
    fn advantage(self) -> f64 {
        self.call_match_utility - self.pass_match_utility
    }

    fn call_strictly_dominates(self) -> bool {
        self.call.win() >= self.pass.win() + 0.01
            && self.call.expected_win_value >= self.pass.expected_win_value
            && self.call.deal_in <= self.pass.deal_in + 0.002
            && self.call.deal_in_rank_loss <= self.pass.deal_in_rank_loss + 0.002
    }

    fn pass_strictly_dominates(self) -> bool {
        let expected_points_gain =
            (self.pass.expected_win_value - self.call.expected_win_value) * 100.0;
        self.pass.win() >= self.call.win() - 0.003
            && expected_points_gain >= 0.0
            && self.pass.deal_in <= self.call.deal_in + 0.002
            && self.pass.deal_in_rank_loss <= self.call.deal_in_rank_loss + 0.002
            && (self.pass.win() >= self.call.win() + 0.005
                || expected_points_gain >= 25.0
                || self.pass.deal_in <= self.call.deal_in - 0.005)
    }
}

#[derive(Clone, Copy, Debug)]
struct FullCompletionThresholds {
    utility_tolerance: f64,
    value_tolerance: f64,
    win_gain: f64,
    tenpai_gain: f64,
    expected_value_gain: f64,
    shape_progress_gain: f64,
    shape_upgrade_gain: f64,
    match_utility_margin: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct RolloutWinValues {
    ron: ProjectedWinScoreDistribution,
    tsumo: ProjectedWinScoreDistribution,
}

impl RolloutWinValues {
    fn blended_points(self) -> f64 {
        self.ron.expected_points() * 0.65 + self.tsumo.expected_points() * 0.35
    }
}

fn rollout_ron_terminal_points(values: RolloutWinValues, support_aware_ukeire: bool) -> f64 {
    if support_aware_ukeire {
        values.ron.expected_points()
    } else {
        values.blended_points()
    }
}

const MAX_URA_INDICATORS: usize = 5;
const MAX_URA_HAN: usize = 20;
const MAX_WIN_SCORE_OUTCOMES: usize = 24;

#[derive(Clone, Copy, Debug, Default)]
struct WinScoreOutcome {
    probability: f64,
    total_points: u32,
    ron_payment: u32,
    tsumo_oya_payment: u32,
    tsumo_ko_payment: u32,
}

#[derive(Clone, Copy, Debug)]
struct WinScoreMass {
    outcomes: [WinScoreOutcome; MAX_WIN_SCORE_OUTCOMES],
    len: u8,
}

impl Default for WinScoreMass {
    fn default() -> Self {
        Self {
            outcomes: [WinScoreOutcome::default(); MAX_WIN_SCORE_OUTCOMES],
            len: 0,
        }
    }
}

impl WinScoreMass {
    fn add(&mut self, outcome: WinScoreOutcome) {
        if outcome.probability <= 1.0e-15 {
            return;
        }
        if let Some(existing) = self.outcomes[..usize::from(self.len)]
            .iter_mut()
            .find(|existing| {
                existing.total_points == outcome.total_points
                    && existing.ron_payment == outcome.ron_payment
                    && existing.tsumo_oya_payment == outcome.tsumo_oya_payment
                    && existing.tsumo_ko_payment == outcome.tsumo_ko_payment
            })
        {
            existing.probability += outcome.probability;
            return;
        }
        let index = usize::from(self.len);
        if index < MAX_WIN_SCORE_OUTCOMES {
            self.outcomes[index] = outcome;
            self.len = self.len.saturating_add(1);
            return;
        }

        // There are at most 13 ordinary four-player score tiers, so this is a
        // defensive fallback for malformed/custom rules. Merge into the
        // closest tier instead of silently losing probability mass.
        let closest = self.outcomes[..MAX_WIN_SCORE_OUTCOMES]
            .iter()
            .enumerate()
            .min_by_key(|(_, existing)| existing.total_points.abs_diff(outcome.total_points))
            .map(|(index, _)| index)
            .unwrap_or(0);
        self.outcomes[closest].probability += outcome.probability;
    }

    fn add_scaled(&mut self, other: &Self, scale: f64) {
        for outcome in &other.outcomes[..usize::from(other.len)] {
            let mut scaled = *outcome;
            scaled.probability *= scale;
            self.add(scaled);
        }
    }

    fn scale(&mut self, scale: f64) {
        for outcome in &mut self.outcomes[..usize::from(self.len)] {
            outcome.probability *= scale;
        }
    }

    fn probability(self) -> f64 {
        self.outcomes[..usize::from(self.len)]
            .iter()
            .map(|outcome| outcome.probability)
            .sum()
    }

    fn expected_points(self) -> f64 {
        let total = self.probability();
        if total <= 1.0e-15 {
            return 0.0;
        }
        self.outcomes[..usize::from(self.len)]
            .iter()
            .map(|outcome| outcome.probability * f64::from(outcome.total_points))
            .sum::<f64>()
            / total
    }

    fn probability_at_least(self, minimum_points: u32) -> f64 {
        self.outcomes[..usize::from(self.len)]
            .iter()
            .filter(|outcome| outcome.total_points >= minimum_points)
            .map(|outcome| outcome.probability)
            .sum()
    }

    /// Probability is already unconditional when score masses live in a
    /// `FullCompletionProjection`, so deliberately do not normalize here.
    fn unconditional_capped_points(self, cap: u32) -> f64 {
        self.outcomes[..usize::from(self.len)]
            .iter()
            .map(|outcome| outcome.probability * f64::from(outcome.total_points.min(cap)))
            .sum()
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ProjectedWinScoreDistribution {
    score_mass: WinScoreMass,
    expected_ura_han: f64,
    any_ura_probability: f64,
    ura_score_increase_probability: f64,
    ura_no_point_change_probability: f64,
}

impl ProjectedWinScoreDistribution {
    fn expected_points(self) -> f64 {
        self.score_mass.expected_points()
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct ProjectedWinScoreCacheKey {
    hand: Vec<u8>,
    melds: Vec<u8>,
    future_seen: [u8; 34],
    win_tile: u8,
    tsumo: bool,
    assume_riichi: bool,
}

#[derive(Clone, Copy, Debug)]
struct UraIndicatorDistribution {
    mass_by_han: [f64; MAX_URA_HAN + 1],
}

impl Default for UraIndicatorDistribution {
    fn default() -> Self {
        let mut result = Self {
            mass_by_han: [0.0; MAX_URA_HAN + 1],
        };
        result.mass_by_han[0] = 1.0;
        result
    }
}

impl FullCompletionProjection {
    fn win(self) -> f64 {
        self.ron + self.tsumo
    }

    fn terminal_total(self) -> f64 {
        self.ron
            + self.tsumo
            + self.deal_in
            + self.other_win
            + self.exhaustive_tenpai
            + self.exhaustive_noten
    }

    fn win_probability_at_least(self, minimum_points: u32) -> f64 {
        self.ron_score_mass.probability_at_least(minimum_points)
            + self.tsumo_score_mass.probability_at_least(minimum_points)
    }

    fn unconditional_capped_point_ev(self, cap: u32) -> f64 {
        self.ron_score_mass.unconditional_capped_points(cap)
            + self.tsumo_score_mass.unconditional_capped_points(cap)
    }
}

#[derive(Clone, Debug)]
struct FullCompletionRolloutState {
    hand: Vec<u32>,
    melds: Vec<Meld>,
    shanten: i32,
    future_seen: [u8; 34],
    future_furiten: [bool; 34],
    barrier_pending: bool,
    current_discard_type: u8,
    reached_tenpai: bool,
    assumed_riichi: bool,
    riichi_response_evidence: bool,
    value_honor_called: bool,
    active: f64,
}

impl FullCompletionRolloutState {
    fn record_furiten_discard(&mut self, tile_type: usize) {
        if self.barrier_pending {
            self.barrier_pending = false;
        } else {
            self.future_furiten[tile_type] = true;
        }
    }
}

#[derive(Clone, Debug)]
struct RolloutCallOption {
    hand: Vec<u32>,
    melds: Vec<Meld>,
    shanten: i32,
    discard_type: u8,
    called_type: u8,
    hazard: f64,
    quality: f64,
}

#[derive(Clone, Copy, Debug)]
struct OneShantenValueProjection {
    conditional_tenpai_value: f64,
    improving_live_copies: f64,
    conditional_tenpai_live_waits: f64,
    conditional_ron_public_copies: f64,
    conditional_ron_wait_types: f64,
    conditional_furiten_share: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CompletionRoute {
    Closed,
    Open,
    Riichi,
    /// Validation-only declaration comparison using the probability-bounded
    /// opponent-response estimate. Keeping this route explicit prevents the
    /// H215 evidence policy from leaking into ordinary closed-hand discard
    /// rollouts that happen to assume a future riichi automatically.
    RiichiEvidence,
}

/// The declaration choice is evaluated before the separate discard event.
/// Keeping dama and rebuild distinct prevents "decline riichi" from silently
/// meaning both "stay ready" and "break tenpai" in different selectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RiichiPolicyChoice {
    Declare,
    Dama,
    Rebuild,
}

#[derive(Clone, Copy, Debug)]

struct RiichiDecisionEvaluation {
    choice: RiichiPolicyChoice,
    /// Match-EV difference between immediate riichi and dama, in points plus
    /// placement-point utility. Positive values favor declaration.
    riichi_over_dama: f64,
    riichi: FullCompletionProjection,
    dama: FullCompletionProjection,
    riichi_utility: f64,
    dama_utility: f64,
    tenpai_tile: Option<u8>,
    rebuild_tile: Option<u8>,
}

impl RiichiDecisionEvaluation {
    fn action_advantage(self) -> f64 {
        // The draw-turn arbiter compares declarations with kan advantages on
        // the evaluator's roughly 0...100 scale. The strategic decision itself
        // is still made on unscaled match EV; this conversion only arbitrates
        // two simultaneously legal non-discard actions.
        (self.riichi_over_dama / 100.0).clamp(0.01, 24.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InitialTenpaiCommitment {
    Automatic,
    Dama,
    Riichi,
    /// Same immediate declaration as `Riichi`, but with H215's bounded
    /// opponent-response evidence confined to this explicit comparison.
    RiichiEvidence,
}

/// Selects how a terminal rollout allocates the already-calibrated opponent
/// hand-end mass. `Current` is the frozen Level 5 behavior. The experimental
/// mode is passed only by the discard-vs-discard H135 shadow comparator; it is
/// never read from process-global state inside call/pass or riichi branches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TerminalRiskAllocation {
    Current,
    DiscardCompetingRiskV1,
}

#[derive(Clone, Copy, Debug, Default)]
struct TenpaiWaitProfile {
    tsumo_live_copies: f64,
    ron_public_copies: f64,
    ron_wait_types: u8,
    permanent_furiten: bool,
}

/// Public-information acceptance for one structural shanten transition.
///
/// A tile type already present in the player's river remains a valid draw and
/// therefore stays in `structural_*`.  It is classified as reacquisition so a
/// caller can explain the future furiten cost without incorrectly deleting the
/// remaining physical copies.  Legal ron/tsumo acceptance at tenpai continues
/// to be owned by `TenpaiWaitProfile`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct EffectiveTileProfile {
    structural_copies: i32,
    structural_types: i32,
    clean_copies: i32,
    clean_types: i32,
    reacquisition_copies: i32,
    reacquisition_types: i32,
}

#[derive(Clone, Copy, Debug)]
struct CompletionCycleCalibration {
    other_end_before_next_draw: f64,
    opponent_win_before_next_draw: f64,
    exhaustive_before_next_draw: f64,
    reference_ron_before_next_draw: f64,
}

impl OffensiveProjection {
    fn decision_ukeire(self) -> f64 {
        self.inferred_ukeire + self.value_access * value_access_ukeire_weight()
    }
}

#[derive(Clone, Copy, Debug)]
struct WinProjection {
    raw_gain: i32,
    rank_before: usize,
    rank_after: usize,
}

#[derive(Clone, Debug)]
struct CpuDecisionContext {
    shape_graph: OnceCell<std::sync::Arc<shape_graph::Prepared>>,
    abstract_mode: abstract_planning::Mode,
    abstract_counters: RefCell<abstract_planning::Counters>,
    abstract_tenpai_cache:
        RefCell<HashMap<abstract_planning::TenpaiKey, abstract_planning::Commitment>>,
    abstract_risk_cache: RefCell<HashMap<usize, [f64; 34]>>,
    public: PublicDecisionState,
    opponent_beliefs: OpponentBeliefSnapshot,
    /// The river read is invariant for one public decision. Cache the
    /// three opponent probabilities once instead of rebuilding 25 concepts in
    /// every rollout branch and future cycle.
    public_tenpai_probabilities: [f64; 4],
    attack_inference_confidence: f64,
    /// Target-local evidence confidence for branches whose tenpai is not a
    /// public fact. A declared riichi bypasses this shrinkage entirely.
    attack_inference_confidences: [f64; 4],
    capabilities: CpuCapabilities,
    skill_signals: SkillSignals,
    /// The rank-loss estimate is invariant within one public decision. Full
    /// completion rollouts revisit the same target/tile pair thousands of
    /// times, so compute the 4 x 34 table only on first use.
    rollout_rank_loss_probabilities: OnceCell<[[f64; 34]; 4]>,
    /// Normalizer for a tile-type ron probability. It depends only on the
    /// immutable belief snapshot and each opponent's public river, but H095-v2
    /// queries it once per rollout cycle and candidate. Cache it per decision.
    ron_wait_support_totals: OnceCell<[f64; 4]>,
    projected_win_score_cache:
        RefCell<HashMap<ProjectedWinScoreCacheKey, Option<ProjectedWinScoreDistribution>>>,
    pass_completion_projection: OnceCell<FullCompletionProjection>,
    call_outcome_cache: RefCell<HashMap<CallOutcomeCacheKey, Option<CallOutcomeEvaluation>>>,
    /// Shape concepts are consumed by the handcrafted selector, the full-hand
    /// confirmation, and the explainable model during the same decision.  The
    /// exhaustive next-draw enumeration is deterministic for that observation,
    /// so recomputing it for each layer only adds latency.
    shape_transition_cache: RefCell<HashMap<(u8, i32), ShapeTransitionProjection>>,
    /// H043 reuses the same complete terminal distribution after the existing
    /// H028 selector. Caching keeps an explainable benchmark layer from paying
    /// for an identical rollout twice in one decision.
    full_completion_discard_cache: RefCell<HashMap<(u8, bool, usize), FullCompletionProjection>>,
    batch_draw_shanten_enabled: bool,
}

impl CpuDecisionContext {
    fn new(observation: &Observation, profiles: OpponentProfiles) -> Self {
        Self::new_with_capabilities(
            observation,
            profiles,
            CpuCapabilities::resolve(CpuStrengthLevel::Level3),
        )
    }

    fn new_with_capabilities(
        observation: &Observation,
        profiles: OpponentProfiles,
        capabilities: CpuCapabilities,
    ) -> Self {
        Self::new_with_capabilities_and_skills(
            observation,
            profiles,
            capabilities,
            SkillSignals::neutral(),
        )
    }

    fn new_with_capabilities_and_skills(
        observation: &Observation,
        profiles: OpponentProfiles,
        capabilities: CpuCapabilities,
        skill_signals: SkillSignals,
    ) -> Self {
        let mut public = PublicDecisionState::new(observation);
        public.match_context.raw_score_recovery = raw_score_recovery_for_capabilities(capabilities);
        // Hidden-hand estimates may contain aggregate wall information while
        // remaining too uncertain for full-strength offensive use. Benchmark
        // variants can remove or shrink that channel; the beliefs themselves
        // stay available to the separate safety path.
        let attack_inference_confidence = attack_inference_confidence(observation, profiles)
            * strategy_attack_confidence_scale()
            * capabilities.opponent_reading_scale;
        let attack_inference_confidences = std::array::from_fn(|target| {
            target_attack_inference_confidence(observation, target, profiles)
                * strategy_attack_confidence_scale()
                * capabilities.opponent_reading_scale
        });
        let public_tenpai_probabilities = std::array::from_fn(|target| {
            calibrated_public_tenpai_probability_for_capability(
                observation,
                target,
                0,
                capabilities.river_reading,
            )
        });

        let batch_draw_shanten_enabled = capabilities.exact_batched_draw_shanten;
        let mut opponent_beliefs = opponent_belief_snapshot_with_sequence_reading(
            observation,
            profiles,
            capabilities.sequence_flush_reading,
            capabilities.river_reading,
        );
        for target in 0..4 {
            if target == usize::from(observation.player_id) || !observation.riichi_declared[target]
            {
                continue;
            }
            let passed = passed_tile_types_after_riichi(observation, target);
            for tile_type in 0..34 {
                if passed[tile_type] {
                    opponent_beliefs.wait_support[target][tile_type] = 0.0;
                }
            }
        }
        Self {
            public,
            shape_graph: OnceCell::new(),
            abstract_mode: abstract_planning::Mode::resolve(capabilities),
            abstract_counters: RefCell::new(Default::default()),
            abstract_tenpai_cache: RefCell::new(HashMap::new()),
            abstract_risk_cache: RefCell::new(HashMap::new()),
            opponent_beliefs,
            public_tenpai_probabilities,
            attack_inference_confidence,
            attack_inference_confidences,
            capabilities,
            skill_signals,
            rollout_rank_loss_probabilities: OnceCell::new(),
            ron_wait_support_totals: OnceCell::new(),
            projected_win_score_cache: RefCell::new(HashMap::new()),
            pass_completion_projection: OnceCell::new(),
            call_outcome_cache: RefCell::new(HashMap::new()),
            shape_transition_cache: RefCell::new(HashMap::new()),
            full_completion_discard_cache: RefCell::new(HashMap::new()),
            batch_draw_shanten_enabled,
        }
    }

    /// Creates an isolated cache set for one H095 worker. Immutable public
    /// state and beliefs remain identical, while mutable `RefCell` caches never
    /// cross a thread boundary. Already-computed entries are copied so worker
    /// scheduling changes latency, not the projected values.
    fn fork_for_parallel_projection(&self) -> Self {
        let fork = Self {
            public: self.public,
            shape_graph: self.shape_graph.clone(),
            abstract_mode: self.abstract_mode,
            abstract_counters: RefCell::new(Default::default()),
            abstract_tenpai_cache: RefCell::new(self.abstract_tenpai_cache.borrow().clone()),
            abstract_risk_cache: RefCell::new(self.abstract_risk_cache.borrow().clone()),
            opponent_beliefs: self.opponent_beliefs.clone(),
            public_tenpai_probabilities: self.public_tenpai_probabilities,
            attack_inference_confidence: self.attack_inference_confidence,
            attack_inference_confidences: self.attack_inference_confidences,
            capabilities: self.capabilities,
            skill_signals: self.skill_signals,
            rollout_rank_loss_probabilities: OnceCell::new(),
            ron_wait_support_totals: OnceCell::new(),
            projected_win_score_cache: RefCell::new(
                self.projected_win_score_cache.borrow().clone(),
            ),
            pass_completion_projection: OnceCell::new(),
            call_outcome_cache: RefCell::new(self.call_outcome_cache.borrow().clone()),
            shape_transition_cache: RefCell::new(self.shape_transition_cache.borrow().clone()),
            full_completion_discard_cache: RefCell::new(
                self.full_completion_discard_cache.borrow().clone(),
            ),
            batch_draw_shanten_enabled: self.batch_draw_shanten_enabled,
        };
        if let Some(value) = self.rollout_rank_loss_probabilities.get() {
            let _ = fork.rollout_rank_loss_probabilities.set(*value);
        }
        if let Some(value) = self.ron_wait_support_totals.get() {
            let _ = fork.ron_wait_support_totals.set(*value);
        }
        if let Some(value) = self.pass_completion_projection.get() {
            let _ = fork.pass_completion_projection.set(*value);
        }
        fork
    }

    /// Rebuilds only the hidden-state side of one decision for an auditable
    /// public-belief counterfactual. Public facts, the scene tenpai estimate,
    /// match objective, capability profile, and legal actions stay fixed.
    /// Belief-dependent caches must start empty so posterior values never leak
    /// into the exchangeable-hidden-state branch.
    fn fork_for_public_only_belief(&self, observation: &Observation) -> Self {
        Self {
            public: self.public,
            shape_graph: OnceCell::new(),
            abstract_mode: self.abstract_mode,
            abstract_counters: RefCell::new(Default::default()),
            abstract_tenpai_cache: RefCell::new(HashMap::new()),
            abstract_risk_cache: RefCell::new(HashMap::new()),
            opponent_beliefs: public_only_opponent_belief_snapshot(observation),
            public_tenpai_probabilities: self.public_tenpai_probabilities,
            attack_inference_confidence: 0.0,
            attack_inference_confidences: [0.0; 4],
            capabilities: self.capabilities,
            skill_signals: self.skill_signals,
            rollout_rank_loss_probabilities: OnceCell::new(),
            ron_wait_support_totals: OnceCell::new(),
            projected_win_score_cache: RefCell::new(HashMap::new()),
            pass_completion_projection: OnceCell::new(),
            call_outcome_cache: RefCell::new(HashMap::new()),
            shape_transition_cache: RefCell::new(HashMap::new()),
            full_completion_discard_cache: RefCell::new(HashMap::new()),
            batch_draw_shanten_enabled: self.batch_draw_shanten_enabled,
        }
    }

    /// Expected copies obtainable directly from the live wall. The neutral
    /// public estimate remains the anchor; hand-reading divergence is blended
    /// only by its evidence confidence.
    fn attack_live_copies(&self, tile_type: usize) -> f64 {
        let known = self.skill_signals.known_opponent_tiles[tile_type];
        let neutral = (self.public.neutral_live_copies(tile_type) - known).max(0.0);
        let inferred = (self.opponent_beliefs.drawable_copies[tile_type] - known).max(0.0);
        (neutral + (inferred - neutral) * self.attack_inference_confidence).clamp(
            0.0,
            (self.public.public_remaining(tile_type) - known).max(0.0),
        )
    }

    fn rollout_rank_loss_probability(
        &self,
        observation: &Observation,
        target: usize,
        tile_type: u8,
    ) -> f64 {
        self.rollout_rank_loss_probabilities.get_or_init(|| {
            std::array::from_fn(|candidate_target| {
                std::array::from_fn(|candidate_type| {
                    if candidate_target == observation.player_id as usize {
                        0.0
                    } else {
                        deal_in_rank_loss_probability_with_belief(
                            observation,
                            &self.public.match_context,
                            candidate_target,
                            representative_non_red_tile(candidate_type as u8),
                            &self.opponent_beliefs.beliefs[candidate_target],
                        )
                    }
                })
            })
        })[target][usize::from(tile_type)]
    }

    fn ron_wait_support_total(&self, observation: &Observation, target: usize) -> f64 {
        self.ron_wait_support_totals.get_or_init(|| {
            std::array::from_fn(|candidate_target| {
                let discarded = observation.discards[candidate_target]
                    .iter()
                    .map(|tile| (tile / 4) as u8)
                    .collect::<Vec<_>>();
                (0..34u8)
                    .filter(|candidate| !discarded.contains(candidate))
                    .map(|candidate| {
                        self.opponent_beliefs.wait_support[candidate_target][usize::from(candidate)]
                            .max(0.0)
                    })
                    .sum::<f64>()
            })
        })[target]
    }

    fn public_tenpai_probability(
        &self,
        observation: &Observation,
        target: usize,
        future_cycle: usize,
    ) -> f64 {
        let current = self
            .public_tenpai_probabilities
            .get(target)
            .copied()
            .unwrap_or(0.0);
        advance_public_tenpai_probability(observation, target, current, future_cycle)
    }
}

fn raw_score_recovery_for_capabilities(capabilities: CpuCapabilities) -> bool {
    !capabilities.v10_planning
}

fn strategy_first_policy_enabled() -> bool {
    false
}

fn strategy_attack_confidence_scale() -> f64 {
    1.0
}

fn strategy_objective_selection_enabled_for(decision: &CpuDecisionContext) -> bool {
    strategy_objective_selection_enabled() && decision.capabilities.strategy_objective_selection
}

fn strategy_rank_loss_safety_enabled() -> bool {
    false
}

fn strategy_objective_selection_enabled() -> bool {
    // H031: untouched 8-seed/96-seat holdout improved average rank by 0.0104,
    // score by 265, win rate by 0.23pt, and deal-in rate by 0.45pt. The direct
    // rank-safety weight was rejected; only the terminal-probability guard and
    // strategy objective are enabled in product.
    true
}

fn attack_inference_confidence(observation: &Observation, profiles: OpponentProfiles) -> f64 {
    let observer = observation.player_id as usize;
    let opponents = (0..4).filter(|&target| target != observer);
    let mut phase_evidence = 0.0;
    let mut profile_reliability = 0.0;
    let mut count = 0.0;
    for target in opponents {
        let river_phase = observation.discards[target].len().min(15) as f64 / 15.0;
        let open_evidence = observation.melds[target].len().min(3) as f64 / 3.0;
        phase_evidence += river_phase * 0.78 + open_evidence * 0.22;
        let profile = profiles.profile(target);
        let precision = (f64::from(profile.strength) + f64::from(profile.tile_efficiency)) / 200.0;
        let deception = f64::from(profile.deception) / 100.0;
        profile_reliability += (0.48 + precision * 0.52) * (1.0 - deception * 0.30);
        count += 1.0;
    }
    if count <= 0.0 {
        return 0.0;
    }
    let evidence = phase_evidence / count;
    let reliability = profile_reliability / count;
    (((0.16 + evidence * 0.52) * reliability).clamp(0.08, 0.68)
        * attack_inference_confidence_scale())
    .clamp(0.0, 0.68)
}

fn target_attack_inference_confidence(
    observation: &Observation,
    target: usize,
    profiles: OpponentProfiles,
) -> f64 {
    if target >= 4 || target == usize::from(observation.player_id) {
        return 0.0;
    }
    let river_phase = observation.discards[target].len().min(15) as f64 / 15.0;
    let open_evidence = observation.melds[target].len().min(3) as f64 / 3.0;
    let evidence = river_phase * 0.78 + open_evidence * 0.22;
    let profile = profiles.profile(target);
    let precision = (f64::from(profile.strength) + f64::from(profile.tile_efficiency)) / 200.0;
    let deception = f64::from(profile.deception) / 100.0;
    let reliability = (0.48 + precision * 0.52) * (1.0 - deception * 0.30);
    (((0.16 + evidence * 0.52) * reliability).clamp(0.08, 0.68)
        * attack_inference_confidence_scale())
    .clamp(0.0, 0.68)
}

fn attack_inference_confidence_scale() -> f64 {
    1.0
}

fn value_access_ukeire_weight() -> f64 {
    0.08
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TrainingActionSnapshot {
    pub score: u8,
    pub recommended: bool,
    pub summary: String,
    pub shanten_after: Option<i32>,
    pub effective_tiles: Option<i32>,
    pub inferred_effective_tiles: Option<f64>,
    pub future_shape_explored: Option<bool>,
    pub speed_score: Option<u8>,
    pub value_score: Option<u8>,
    pub danger_score: Option<u8>,
    pub safety_reserve_score: Option<u8>,
    pub projected_win_within_three_cycles: Option<u8>,
    pub projected_win_by_wall: Option<u8>,
    pub projected_conditional_points: Option<i32>,
    pub projected_expected_points: Option<i32>,
    pub projected_expected_ura_han: Option<f32>,
    pub projected_any_ura_probability: Option<u8>,
    pub projected_ura_score_increase_probability: Option<u8>,
    pub projected_placement_gain_probability: Option<u8>,
    pub yaku_plans: Vec<YakuPlanSnapshot>,
}

/// The match-level objective chosen before any individual action is scored.
///
/// This is part of the product coaching contract: the client must not infer a
/// whole-match strategy from shanten or from whichever discard happened to win
/// the candidate comparison.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StrategicContextSnapshot {
    pub objective: &'static str,
    /// Human-readable 1-based placement.
    pub rank: u8,
    pub required_ron_points: Option<i32>,
    pub phase_strength: u8,
    /// 100 is the neutral weight for each independent hand-evaluation axis.
    pub speed_weight: u8,
    pub value_weight: u8,
    pub safety_weight: u8,
    pub reasons: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DecisionExplanationSnapshot {
    /// Stable product policy identifier. This lets the client prove that the
    /// recommendation and the explanation came from the same promoted policy.
    pub policy_id: &'static str,
    pub evaluation_scope: &'static str,
    pub policy_reasons: Vec<String>,
    pub hand_reasons: Vec<String>,
    pub position_reasons: Vec<String>,
    pub danger_details: Vec<DangerExplanationSnapshot>,
    pub opponent_reads: Vec<CoachingOpponentReadSnapshot>,
    pub projected_points: Option<i32>,
    pub shape_projection: Option<crate::coaching_shape::CoachingShapeProjection>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DangerExplanationSnapshot {
    pub player: u8,
    pub danger_score: u8,
    /// Estimated probability that this physical discard passes a declared
    /// riichi opponent. None for non-riichi threats, where tenpai and yaku are
    /// not both known. This is separate from the 0-100 danger index.
    pub pass_probability: Option<u8>,
    pub expected_points: i32,
    pub mangan_probability: u8,
    pub reasons: Vec<String>,
    /// Publicly possible shapes, never the opponent's actual concealed hand.
    pub wait_examples: Vec<CoachingWaitExample>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CoachingWaitExample {
    pub kind: &'static str,
    pub component_tiles: Vec<String>,
    pub wait_tiles: Vec<String>,
    pub component_remaining: Vec<u8>,
    pub wait_remaining: Vec<u8>,
    /// Relative component-holding support from the shipped public posterior.
    /// This is not a calibrated probability of this wait or of dealing in.
    pub support_index: u8,
    pub one_chance_tiles: Vec<String>,
}

fn coaching_wait_examples_with_belief(
    observation: &Observation,
    target: usize,
    tile_type: u8,
    belief: &TileBelief,
) -> Vec<CoachingWaitExample> {
    use crate::wait_shape_inference::{SequenceWaitKind, WaitRoute, coaching_wait_routes};
    let Some(evidence) = hand_read_evidence(observation, target) else {
        return Vec::new();
    };
    let mut ranked = coaching_wait_routes(&evidence, tile_type)
        .into_iter()
        .map(|route| {
            let (kind, components, mut waits) = match route {
                WaitRoute::Sequence {
                    first,
                    second,
                    alternate_wait,
                    wait_kind,
                } => (
                    match wait_kind {
                        SequenceWaitKind::Ryanmen => "ryanmen",
                        SequenceWaitKind::Kanchan => "kanchan",
                        SequenceWaitKind::Penchan => "penchan",
                    },
                    vec![first, second],
                    std::iter::once(tile_type)
                        .chain(alternate_wait)
                        .collect::<Vec<_>>(),
                ),
                WaitRoute::Tanki => ("tanki", vec![tile_type], vec![tile_type]),
                WaitRoute::Shanpon => ("shanpon", vec![tile_type, tile_type], vec![tile_type]),
                WaitRoute::Chiitoitsu => ("chiitoitsu", vec![tile_type], vec![tile_type]),
                WaitRoute::Kokushi => ("kokushi", Vec::new(), vec![tile_type]),
            };
            waits.sort_unstable();
            waits.dedup();
            let mut required = [0u8; 34];
            for &tile in &components {
                required[usize::from(tile)] += 1;
            }
            // Component marginal support only: do not promote validation-only
            // finite-wait/discard-order policy coefficients to the product.
            let mut support = 1.0;
            for (tile, &copies) in required.iter().enumerate().filter(|(_, c)| **c > 0) {
                let n = f64::from(evidence.available[tile]);
                let p = (belief.expected_counts[tile] / n.max(1.0)).clamp(0.0, 1.0);
                let p0 = (1.0 - p).powf(n);
                support *= if copies == 1 {
                    1.0 - p0
                } else {
                    1.0 - p0 - n * p * (1.0 - p).powf((n - 1.0).max(0.0))
                };
            }
            if kind == "chiitoitsu" {
                support *= belief.yaku_intent.seven_pairs;
            }
            let mut one_chance = components
                .iter()
                .copied()
                .filter(|&t| evidence.available[usize::from(t)] == 1)
                .collect::<Vec<_>>();
            one_chance.sort_unstable();
            one_chance.dedup();
            let code = |t: u8| tid_to_mjai(t * 4 + 1);
            let example = CoachingWaitExample {
                kind,
                component_remaining: components
                    .iter()
                    .map(|&t| evidence.available[usize::from(t)])
                    .collect(),
                wait_remaining: waits
                    .iter()
                    .map(|&t| evidence.available[usize::from(t)])
                    .collect(),
                component_tiles: components.into_iter().map(code).collect(),
                wait_tiles: waits.into_iter().map(code).collect(),
                support_index: 0,
                one_chance_tiles: one_chance.into_iter().map(code).collect(),
            };
            (support.max(0.0), example)
        })
        .collect::<Vec<_>>();
    ranked.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then_with(|| a.1.kind.cmp(b.1.kind))
            .then_with(|| a.1.component_tiles.cmp(&b.1.component_tiles))
    });
    let max = ranked.first().map_or(0.0, |r| r.0);
    let mut seen = std::collections::HashSet::new();
    ranked
        .into_iter()
        .filter_map(|(support, mut example)| {
            let key = (
                example.kind,
                example.component_tiles.clone(),
                example.wait_tiles.clone(),
            );
            if !seen.insert(key) {
                return None;
            }
            example.support_index = if max > 0.0 {
                (support / max * 100.0).round().clamp(0.0, 100.0) as u8
            } else {
                0
            };
            Some(example)
        })
        .collect()
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CoachingOpponentReadSnapshot {
    pub player: u8,
    pub confidence: u8,
    /// Product Level 5's current public-information estimate. This is not a
    /// peek at the concealed hand and is deliberately labelled as probability.
    pub tenpai_probability: u8,
    pub readiness_label: String,
    pub scene_model: String,
    pub scene_reasons: Vec<String>,
    pub scene_evidence: Vec<String>,
    pub likely_tiles: Vec<String>,
    pub likely_tile_reasons: Vec<String>,
    pub value_label: String,
    pub expected_points: i32,
    pub mangan_probability: u8,
    pub any_dora_probability: u8,
    pub expected_concealed_dora: f64,
    pub reasons: Vec<String>,
}

pub(crate) fn strategic_context_snapshot(observation: &Observation) -> StrategicContextSnapshot {
    let mut context = match_context(observation);
    context.raw_score_recovery =
        raw_score_recovery_for_capabilities(CpuCapabilities::resolve(CpuStrengthLevel::Level6));
    let strategy = strategic_policy(&context);
    StrategicContextSnapshot {
        objective: strategy.objective.label(),
        rank: strategy.rank.saturating_add(1).min(4) as u8,
        required_ron_points: strategy.direct_ron_points,
        phase_strength: percent(strategy.phase_strength),
        speed_weight: (strategy.axis_weights.speed * 100.0)
            .round()
            .clamp(0.0, 200.0) as u8,
        value_weight: (strategy.axis_weights.value * 100.0)
            .round()
            .clamp(0.0, 200.0) as u8,
        safety_weight: (strategy.axis_weights.safety * 100.0)
            .round()
            .clamp(0.0, 200.0) as u8,
        reasons: position_reason_strings(observation),
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct RiichiOpponentResponseBreakdown {
    selected: f64,
    product_mean: f64,
    point: f64,
    standard_uncertainty: f64,
    by_target: [f64; 4],
    hazard_weights: [f64; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SujiStatus {
    None,
    Partial,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TacticalMode {
    Balanced,
    Speed,
    Value,
    Safety,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CallOutcomePolicy {
    Off,

    Shadow,

    Veto,

    Add,
    Guard,

    Replace,
}

/// H061's deliberately broad rejection-screen candidate.  Unlike the
/// historical sequence of local bonuses and Pareto gates, v1 gives discard,
/// chi/pon/pass, and riichi/dama/rebuild decisions authority in the same
/// terminal match-utility unit.  Winning, kan, abortive-draw, and defensive
/// legality/safety rails remain staged because they are not interchangeable
/// actions in the current simulator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnifiedReturnPolicy {
    Off,
    DirectV1,
    RiskBoundedV2,
    StableV3,
}

/// Lets the rejection screen separate the three action families that H061
/// changed at once. The default is `All`, so every existing H061 command and
/// policy digest keeps its previous meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnifiedReturnScope {
    All,
    Discard,
    Call,
    Ready,
    DiscardCall,
    DiscardReady,
    CallReady,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnifiedReturnOrder {
    MatchUtility,
    WinProbability,
    ExpectedWinValue,
    PlacementSwing,
    WinMinusDealIn,
}

impl UnifiedReturnScope {
    fn allows_discard(self) -> bool {
        matches!(
            self,
            Self::All | Self::Discard | Self::DiscardCall | Self::DiscardReady
        )
    }

    fn allows_call(self) -> bool {
        matches!(
            self,
            Self::All | Self::Call | Self::DiscardCall | Self::CallReady
        )
    }

    fn allows_ready(self) -> bool {
        matches!(
            self,
            Self::All | Self::Ready | Self::DiscardReady | Self::CallReady
        )
    }

    fn allows_action(self, action_type: ActionType) -> bool {
        match action_type {
            ActionType::Discard => self.allows_discard(),
            ActionType::Chi | ActionType::Pon | ActionType::Daiminkan | ActionType::Pass => {
                self.allows_call()
            }
            ActionType::Riichi => self.allows_ready(),
            _ => matches!(self, Self::All),
        }
    }
}

fn unified_return_scope_from_value(value: Option<&str>) -> UnifiedReturnScope {
    match value {
        Some("discard") => UnifiedReturnScope::Discard,
        Some("call") => UnifiedReturnScope::Call,
        Some("ready" | "riichi-dama") => UnifiedReturnScope::Ready,
        Some("discard-call") => UnifiedReturnScope::DiscardCall,
        Some("discard-ready") => UnifiedReturnScope::DiscardReady,
        Some("call-ready") => UnifiedReturnScope::CallReady,
        _ => UnifiedReturnScope::All,
    }
}

fn unified_return_order() -> UnifiedReturnOrder {
    UnifiedReturnOrder::MatchUtility
}

fn unified_return_policy() -> UnifiedReturnPolicy {
    // The product policy is frozen until a candidate passes Orbit-only
    // rejection screens and a final 160-rollout Mortal generalization test.
    UnifiedReturnPolicy::Off
}

fn unified_return_scope() -> UnifiedReturnScope {
    UnifiedReturnScope::All
}

fn unified_return_policy_enabled() -> bool {
    !matches!(unified_return_policy(), UnifiedReturnPolicy::Off)
}

fn unified_return_discard_enabled() -> bool {
    unified_return_policy_enabled() && unified_return_scope().allows_discard()
}

fn unified_return_call_enabled() -> bool {
    unified_return_policy_enabled() && unified_return_scope().allows_call()
}

fn unified_return_ready_enabled() -> bool {
    unified_return_policy_enabled() && unified_return_scope().allows_ready()
}

fn unified_return_discard_state_scope_allows(
    _observation: &Observation,
    _decision: &CpuDecisionContext,
) -> bool {
    true
}

fn unified_return_future_calls_enabled() -> bool {
    true
}

fn unified_return_min_advantage() -> f64 {
    0.0
}

fn unified_return_risk_tolerances() -> (f64, f64, f64) {
    (0.003, 0.002, 0.002)
}

fn call_outcome_policy(decision: &CpuDecisionContext) -> CallOutcomePolicy {
    if decision.capabilities.call_outcome_distribution {
        CallOutcomePolicy::Guard
    } else {
        CallOutcomePolicy::Off
    }
}

fn call_outcome_margin() -> f64 {
    120.0
}

const PERSONAS: [CpuPersona; 3] = [
    CpuPersona {
        id: "sail",
        name: "セイル",
        style: "鳴きと速度を少し重視",
        speed_weight: 1.08,
        value_weight: 0.96,
        safety_weight: 0.96,
        call_weight: 1.08,
        placement_weight: 0.98,
    },
    CpuPersona {
        id: "nova",
        name: "ノヴァ",
        style: "門前と打点を少し重視",
        speed_weight: 0.96,
        value_weight: 1.08,
        safety_weight: 0.96,
        call_weight: 0.94,
        placement_weight: 1.02,
    },
    CpuPersona {
        id: "shell",
        name: "シェル",
        style: "安全度と着順維持を少し重視",
        speed_weight: 0.96,
        value_weight: 0.96,
        safety_weight: 1.08,
        call_weight: 0.98,
        placement_weight: 1.08,
    },
];

pub(crate) fn cpu_persona_snapshots(profiles: OpponentProfiles) -> Vec<CpuPersonaSnapshot> {
    (1..=3)
        .map(|player| {
            let persona = persona_for_profile(player, profiles.profile(player as usize));
            CpuPersonaSnapshot {
                player,
                id: persona.id,
                name: persona.name,
                style: persona.style,
                speed_weight: (persona.speed_weight * 100.0).round() as u8,
                value_weight: (persona.value_weight * 100.0).round() as u8,
                safety_weight: (persona.safety_weight * 100.0).round() as u8,
                call_weight: (persona.call_weight * 100.0).round() as u8,
                placement_weight: (persona.placement_weight * 100.0).round() as u8,
            }
        })
        .collect()
}

/// Captures the same public-information belief used by the discard policy so
/// coaching can explain its judgment without consulting concealed hands.
/// V10 inherits the Level 5 river read; shape planning and the
/// raw-score objective do not participate in the opponent-read snapshot.
pub(crate) fn coaching_opponent_reads(
    observation: &Observation,
    profiles: OpponentProfiles,
    reference_tile: Option<u8>,
) -> Vec<CoachingOpponentReadSnapshot> {
    let decision = CpuDecisionContext::new_with_capabilities(
        observation,
        profiles,
        CpuCapabilities::resolve(CpuStrengthLevel::Level5),
    );
    let fallback_tile = observation
        .last_discard
        .map(|tile| tile as u8)
        .or_else(|| observation.dora_indicators.first().map(|tile| *tile as u8))
        .unwrap_or(0);
    let winning_tile = reference_tile.unwrap_or(fallback_tile);

    (0..4)
        .filter(|&target| target != observation.player_id as usize)
        .map(|target| {
            let belief = &decision.opponent_beliefs.beliefs[target];
            let tactical = decision.opponent_beliefs.tactical[target];
            let tenpai_probability = decision.public_tenpai_probability(observation, target, 0);
            let use_river_read = decision.capabilities.river_reading
                && crate::river_read::applies(observation, target)
                && !observation.riichi_declared[target];
            let readiness_label = if observation.riichi_declared[target] {
                "テンパイ確定"
            } else if tenpai_probability >= 0.60 {
                "テンパイ濃厚"
            } else if tenpai_probability >= 0.35 {
                "テンパイ警戒"
            } else if tenpai_probability >= 0.15 {
                "進行中"
            } else {
                "まだ遠い可能性"
            }
            .to_string();
            let (scene_reasons, mut scene_evidence) = if observation.riichi_declared[target] {
                (
                    vec!["リーチ宣言によりテンパイは確定しています。".to_string()],
                    vec![],
                )
            } else if use_river_read {
                let read = crate::river_read::read(
                    observation,
                    target,
                    legacy_public_tenpai_probability(observation, target, 0),
                );
                (vec![read.reason.to_string()], read.evidence())
            } else {
                (
                    vec!["巡目と副露数を中心とした基準値を使っています。".to_string()],
                    vec![],
                )
            };
            if observation.riichi_declared.contains(&true)
                && let Some(table)=crate::river_read::timeline(observation)
                && table.iter().enumerate().any(|(seat,r)|seat!=target && seat!=observation.player_id as usize && r.skipped!=0) {
                scene_evidence.push("別の相手が現物を使い切った可能性を考え、残り牌を他家と山へ配分し直しています。".into());
            }
            let value =
                estimate_opponent_value_with_belief(observation, target, winning_tile, belief);
            let profile = profiles.profile(target);
            let river_progress = observation.discards[target].len().min(15) as f64 / 15.0;
            let call_progress = observation.melds[target].len().min(3) as f64 / 3.0;
            let precision =
                (f64::from(profile.strength) + f64::from(profile.tile_efficiency)) / 200.0;
            let deception = f64::from(profile.deception) / 100.0;
            let confidence = ((0.16 + river_progress * 0.42 + call_progress * 0.20)
                * (0.48 + precision * 0.52)
                * (1.0 - deception * 0.30))
                .clamp(0.08, 0.82);

            let likely_holdings = hand_read_evidence(observation, target)
                .map(|evidence| {
                    let neutral = neutral_expected_counts(&evidence);
                    let mut ranked = (0..34)
                        .map(|tile_type| {
                            let lift = belief.expected_counts[tile_type] - neutral[tile_type];
                            (tile_type, lift)
                        })
                        .filter(|(_, lift)| *lift >= 0.10)
                        .collect::<Vec<_>>();
                    ranked.sort_by(|left, right| {
                        right
                            .1
                            .partial_cmp(&left.1)
                            .unwrap_or(Ordering::Equal)
                            .then_with(|| left.0.cmp(&right.0))
                    });
                    ranked
                        .into_iter()
                        .filter_map(|(tile_type, lift)| {
                            likely_tile_reason(&evidence, belief, tile_type, lift).map(|reason| {
                                (tid_to_mjai((tile_type as u8).saturating_mul(4)), reason)
                            })
                        })
                        .take(3)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let (likely_tiles, likely_tile_reasons) = likely_holdings.into_iter().unzip();

            let expected_points = value.expected_points.round() as i32;
            let mangan_probability = percent(value.mangan_or_more_probability);
            let any_dora_probability = percent(tactical.any_concealed_dora_probability);
            let value_label = if expected_points < 3_900 && mangan_probability < 25 {
                "安めの手が中心"
            } else if expected_points >= 7_700 || mangan_probability >= 45 {
                "高打点への警戒が必要"
            } else {
                "中打点までを警戒"
            }
            .to_string();

            let mut reasons = Vec::new();
            if observation.riichi_declared[target] {
                reasons.push("リーチ宣言によりテンパイは確定しています。".to_string());
            }
            if !observation.melds[target].is_empty() {
                reasons.push(format!(
                    "副露が{}組あり、手の進行速度を高めに見ています。",
                    observation.melds[target].len()
                ));
            }
            if let Some(suit) = belief.flush_suit
                && belief.flush_probability >= 0.30
            {
                let suit_name = ["萬子", "筒子", "索子"]
                    .get(suit as usize)
                    .copied()
                    .unwrap_or("数牌");
                reasons.push(format!(
                    "河の切り順と副露から、{}の染め手を約{}%で見ています。",
                    suit_name,
                    percent(belief.flush_probability)
                ));
            }
            if any_dora_probability >= 35 {
                reasons.push(format!(
                    "公開牌と残り枚数から、ドラを1枚以上持つ確率を{}%と見ています。",
                    any_dora_probability
                ));
            }
            let value_honor_pair_probability = percent(tactical.value_honor_pair_probability);
            if value_honor_pair_probability >= 30 {
                reasons.push(format!(
                    "まだ見えていない役牌の分布から、役牌対子を{}%と見ています。",
                    value_honor_pair_probability
                ));
            }
            if expected_points >= 5_200 || mangan_probability >= 35 {
                reasons.push(format!(
                    "放銃した場合の条件付き期待打点は約{}点で、{}と評価しています。",
                    expected_points.max(0),
                    value_label
                ));
            }

            CoachingOpponentReadSnapshot {
                player: target as u8,
                confidence: percent(confidence),
                tenpai_probability: percent(tenpai_probability),
                readiness_label,
                scene_model: if use_river_read {
                    "手出し順・ツモ切りのルール".to_string()
                } else {
                    "巡目・副露基準".to_string()
                },
                scene_reasons,
                scene_evidence,
                likely_tiles,
                likely_tile_reasons,
                value_label,
                expected_points,
                mangan_probability,
                any_dora_probability,
                expected_concealed_dora: tactical.expected_concealed_dora,
                reasons,
            }
        })
        .collect()
}

fn likely_tile_reason(
    evidence: &HandReadEvidence,
    belief: &TileBelief,
    tile_type: usize,
    posterior_lift: f64,
) -> Option<String> {
    let tile_type = u8::try_from(tile_type).ok()?;
    let tile_name = tile_type_name(tile_type);
    let has_discarded = evidence.discards.contains(&tile_type);

    if evidence.dora_types.contains(&tile_type) && !has_discarded {
        return Some(format!(
            "{}はドラで、河へ切られていないため手牌に残っている確率が上がっています。",
            tile_name
        ));
    }
    if evidence.value_honor_types.contains(&tile_type) && !has_discarded {
        return Some(format!(
            "{}は役牌で、河へ切られていないため対子・刻子候補として見ています。",
            tile_name
        ));
    }
    if let Some(suit) = belief.flush_suit
        && belief.flush_probability >= 0.30
        && (tile_type >= 27 || tile_type / 9 == suit)
    {
        let suit_name = ["萬子", "筒子", "索子"]
            .get(suit as usize)
            .copied()
            .unwrap_or("数牌");
        return Some(format!(
            "河と副露に{}の染め手傾向があり、{}を残している確率が上がっています。",
            suit_name, tile_name
        ));
    }

    let recent_tedashi = evidence
        .discards
        .iter()
        .zip(evidence.tsumogiri_flags.iter())
        .enumerate()
        .rev()
        .find_map(|(index, (&discard, &is_tsumogiri))| {
            let recent_enough = index + 6 >= evidence.discards.len();
            let same_suit = discard < 27 && tile_type < 27 && discard / 9 == tile_type / 9;
            let distance = (i16::from(discard % 9) - i16::from(tile_type % 9)).abs();
            (recent_enough && !is_tsumogiri && same_suit && matches!(distance, 1 | 2))
                .then_some(discard)
        });
    if let Some(discard) = recent_tedashi {
        return Some(format!(
            "直近の手出し{}の周辺で、変化したターツの一部として{}が残る確率を高めています。",
            tile_type_name(discard),
            tile_name
        ));
    }

    let rank = tile_type % 9 + 1;
    if belief.all_triplets_probability >= 0.28 && (tile_type >= 27 || matches!(rank, 1 | 9)) {
        return Some(format!(
            "河と副露に対々和の傾向があり、{}を対子・刻子候補として見ています。",
            tile_name
        ));
    }
    if belief.yaku_intent.tanyao >= 0.24 && tile_type < 27 && (2..=8).contains(&rank) {
        return Some(format!(
            "河と副露にタンヤオの傾向があり、中張牌の{}を残している確率が上がっています。",
            tile_name
        ));
    }
    if belief.yaku_intent.outside_hand >= 0.22 && (tile_type >= 27 || matches!(rank, 1 | 9)) {
        return Some(format!(
            "河と副露にチャンタ系の傾向があり、{}を使う確率が上がっています。",
            tile_name
        ));
    }

    if posterior_lift >= 0.10 {
        return Some(format!(
            "河の切り順、手出し・ツモ切り、公開牌の残り枚数を合わせると、{}の所持推定が基準より高くなっています。",
            tile_name
        ));
    }

    None
}

fn tile_type_name(tile_type: u8) -> String {
    match tile_type {
        0..=8 => format!("{}萬", tile_type + 1),
        9..=17 => format!("{}筒", tile_type - 8),
        18..=26 => format!("{}索", tile_type - 17),
        27 => "東".to_string(),
        28 => "南".to_string(),
        29 => "西".to_string(),
        30 => "北".to_string(),
        31 => "白".to_string(),
        32 => "發".to_string(),
        33 => "中".to_string(),
        _ => "その牌".to_string(),
    }
}

fn percent(probability: f64) -> u8 {
    (probability.clamp(0.0, 1.0) * 100.0).round() as u8
}

fn persona_for(player: u8) -> CpuPersona {
    PERSONAS[player.saturating_sub(1) as usize % PERSONAS.len()]
}

fn persona_for_profile(player: u8, profile: crate::opponent_value::OpponentProfile) -> CpuPersona {
    let mut persona = persona_for(player);
    persona.speed_weight =
        (persona.speed_weight * (1.0 + f64::from(profile.speed_bias) / 100.0)).clamp(0.82, 1.18);
    persona.value_weight =
        (persona.value_weight * (1.0 + f64::from(profile.value_bias) / 100.0)).clamp(0.82, 1.18);
    persona.call_weight =
        (persona.call_weight * (1.0 + f64::from(profile.call_bias) / 100.0)).clamp(0.82, 1.18);
    persona.safety_weight =
        (persona.safety_weight * (1.0 + f64::from(profile.safety_bias) / 100.0)).clamp(0.82, 1.18);
    persona.placement_weight = (persona.placement_weight
        * (1.0 + f64::from(profile.placement_bias) / 100.0))
        .clamp(0.82, 1.18);
    persona
}

pub(crate) fn choose_cpu_action_with_profiles_and_strength(
    observation: &Observation,
    profiles: OpponentProfiles,
    strength: CpuStrengthLevel,
) -> Option<Action> {
    choose_cpu_action_with_profiles_strength_and_skills(
        observation,
        profiles,
        strength,
        SkillSignals::neutral(),
    )
}

pub(crate) fn choose_cpu_action_with_profiles_strength_and_skills(
    observation: &Observation,
    profiles: OpponentProfiles,
    strength: CpuStrengthLevel,
    skill_signals: SkillSignals,
) -> Option<Action> {
    if strength == CpuStrengthLevel::Level0 {
        return crate::cadet_ai::choose(observation);
    }
    let persona = persona_for_profile(
        observation.player_id,
        profiles.profile(observation.player_id as usize),
    );
    choose_cpu_action_with_persona_capabilities_and_skills(
        observation,
        persona,
        profiles,
        CpuCapabilities::resolve(strength),
        skill_signals,
    )
}

#[allow(dead_code)]
fn choose_cpu_action_with_persona(
    observation: &Observation,
    persona: CpuPersona,
    profiles: OpponentProfiles,
) -> Option<Action> {
    choose_cpu_action_with_persona_and_capabilities(
        observation,
        persona,
        profiles,
        CpuCapabilities::resolve(CpuStrengthLevel::Level3),
    )
}

fn choose_cpu_action_with_persona_and_capabilities(
    observation: &Observation,
    persona: CpuPersona,
    profiles: OpponentProfiles,
    capabilities: CpuCapabilities,
) -> Option<Action> {
    choose_cpu_action_with_persona_capabilities_and_skills(
        observation,
        persona,
        profiles,
        capabilities,
        SkillSignals::neutral(),
    )
}

fn choose_cpu_action_with_persona_capabilities_and_skills(
    observation: &Observation,
    persona: CpuPersona,
    profiles: OpponentProfiles,
    capabilities: CpuCapabilities,
    skill_signals: SkillSignals,
) -> Option<Action> {
    let actions = observation.legal_actions_method();
    // The answer to a forced pass/discard cannot depend on beliefs or search.
    // Preserve placement-sensitive win acceptance by keeping Ron/Tsumo below.
    if actions.len() == 1 && !matches!(actions[0].action_type, ActionType::Ron | ActionType::Tsumo)
    {
        return actions.first().cloned();
    }
    let decision = CpuDecisionContext::new_with_capabilities_and_skills(
        observation,
        profiles,
        capabilities,
        skill_signals,
    );
    if explainable_unified::enabled(&decision)
        && let Some(action) = explainable_unified::choose_action(observation, &actions, &decision)
    {
        // H095 is the Level 5 product policy. It intentionally returns before
        // the staged chooser and before the rejected H078 distillation hook,
        // so neither policy can act as a hidden anchor.
        return Some(action);
    }
    let baseline = choose_cpu_action_from_actions(observation, &actions, persona, &decision)?;

    Some(baseline)
}

fn choose_cpu_action_from_actions(
    observation: &Observation,
    actions: &[Action],
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Option<Action> {
    if let Some(action) = actions
        .iter()
        .find(|action| action.action_type == ActionType::Tsumo)
        && should_accept_win(observation, action, persona, decision)
    {
        return Some(action.clone());
    }
    if let Some(action) = actions
        .iter()
        .find(|action| action.action_type == ActionType::Ron)
    {
        if should_accept_win(observation, action, persona, decision) {
            return Some(action.clone());
        }
        // Passing a legal ron is an intentional final-hand placement decision.
        // Never turn the same winning tile into a chi or pon instead.
        return actions
            .iter()
            .find(|action| action.action_type == ActionType::Pass)
            .cloned();
    }

    // A draw turn can expose discard, riichi, ankan, kakan, and abortive-draw
    // actions at the same time. Evaluate the best discard once, then compare
    // every non-discard action as an advantage over that common baseline.
    // Previously we returned a discard before reaching the kan/kyushu branch,
    // making those legal actions structurally impossible to choose.
    let riichi_action = actions
        .iter()
        .find(|action| action.action_type == ActionType::Riichi);
    let riichi_decision =
        riichi_action.map(|_| evaluate_riichi_decision(observation, &actions, persona, decision));
    let forced_discard = riichi_decision.and_then(|evaluation| match evaluation.choice {
        RiichiPolicyChoice::Rebuild => evaluation.rebuild_tile.map(|tile| (tile, 1, true)),
        RiichiPolicyChoice::Dama if riichi_dama_commitment_enabled(observation, decision) => {
            evaluation.tenpai_tile.map(|tile| (tile, 0, false))
        }
        RiichiPolicyChoice::Declare | RiichiPolicyChoice::Dama => None,
    });
    let best_discard =
        best_discard_action(observation, &actions, persona, forced_discard, decision);
    if let Some((discard, discard_evaluation)) = best_discard {
        let baseline = discard_evaluation.utility;
        let mut best_action = discard;
        let mut best_advantage = 0.0;

        if let (Some(riichi), Some(evaluation)) = (riichi_action, riichi_decision)
            && evaluation.choice == RiichiPolicyChoice::Declare
        {
            // The declaration and dama branches use common-random-number
            // rollouts of the same wall distribution. Riichi's score includes
            // the 1,000-point deposit, locked tsumogiri continuation, value
            // increase, reduced ron availability, and opponents' best response.
            best_action = riichi;
            best_advantage = evaluation.action_advantage();
        } else if let (Some(riichi), Some(evaluation)) = (riichi_action, riichi_decision)
            && benchmark_transformer_promotes_riichi(
                observation,
                best_action,
                discard_evaluation,
                evaluation,
                decision,
            )
        {
            best_action = riichi;
            // The exact policy remains the arbiter for kan/abortive-draw
            // alternatives. The Transformer may only settle the close
            // riichi-vs-dama/rebuild branch that passed its locked gate.
            best_advantage = 0.01;
        }

        for action in actions {
            let advantage = match action.action_type {
                ActionType::Ankan | ActionType::Kakan => {
                    call_advantage(observation, action, persona, decision)
                }
                ActionType::KyushuKyuhai => Some(kyushu_advantage(
                    observation,
                    persona,
                    discard_evaluation.shanten,
                )),
                ActionType::Kita => Some(1.0),
                _ => None,
            };
            if let Some(advantage) = advantage
                && advantage > best_advantage
                && baseline.is_finite()
            {
                best_action = action;
                best_advantage = advantage;
            }
        }
        return Some(best_action.clone());
    }

    // Response turns contain mutually exclusive calls and pass. Their utility
    // is normalized by the action-specific acceptance floor, putting every
    // legal response on the same zero-is-pass scale.
    let heuristic_call = actions
        .iter()
        .filter(|action| {
            matches!(
                action.action_type,
                ActionType::Daiminkan | ActionType::Pon | ActionType::Chi
            )
        })
        .filter_map(|action| {
            call_advantage(observation, action, persona, decision)
                .map(|advantage| (action, advantage))
        })
        .max_by(|(_, left), (_, right)| left.partial_cmp(right).unwrap_or(Ordering::Equal));

    let pass = actions
        .iter()
        .find(|action| action.action_type == ActionType::Pass)
        .or_else(|| actions.first());

    if unified_return_call_enabled() {
        // Every chi/pon branch and pass is scored by the same complete-hand
        // terminal return. A daiminkan remains on the established heuristic
        // path until the simulator can project post-kan replacement draws and
        // new dora in the same outcome vocabulary.
        let best_terminal_call = actions
            .iter()
            .filter_map(|action| {
                call_outcome_evaluation(observation, action, persona, decision)
                    .map(|evaluation| (action, evaluation))
            })
            .max_by(|(_, left), (_, right)| left.advantage().total_cmp(&right.advantage()));

        if let Some((action, evaluation)) = best_terminal_call {
            let risk_gate_passes = match unified_return_policy() {
                UnifiedReturnPolicy::DirectV1 => true,
                UnifiedReturnPolicy::RiskBoundedV2 | UnifiedReturnPolicy::StableV3 => {
                    evaluation.call_strictly_dominates()
                }
                UnifiedReturnPolicy::Off => false,
            };
            if evaluation.advantage() > 0.0 && risk_gate_passes {
                return Some(action.clone());
            }
        }
        if let Some((action, score)) = heuristic_call
            && action.action_type == ActionType::Daiminkan
            && score > 0.0
        {
            return Some(action.clone());
        }
        return pass.cloned();
    }

    let heuristic_choice = heuristic_call
        .filter(|(_, score)| *score > 0.0)
        .map(|(action, _)| action)
        .or(pass);

    let policy = call_outcome_policy(decision);
    if matches!(policy, CallOutcomePolicy::Off) {
        return heuristic_choice.cloned();
    }

    // Add is deliberately monotonic: it never replaces a call already chosen
    // by the frozen heuristic.  Returning here is behavior-identical and
    // avoids paying for a terminal rollout that cannot affect the decision.
    if matches!(policy, CallOutcomePolicy::Add)
        && heuristic_call.is_some_and(|(_, score)| score > 0.0)
    {
        return heuristic_choice.cloned();
    }

    let outcome_calls = actions
        .iter()
        .filter(|action| {
            !matches!(policy, CallOutcomePolicy::Add)
                || benchmark_call_outcome_addition_scope_allows(observation, action)
        })
        .filter_map(|action| {
            call_outcome_evaluation(observation, action, persona, decision)
                .map(|evaluation| (action, evaluation))
        })
        .collect::<Vec<_>>();

    if matches!(policy, CallOutcomePolicy::Shadow) {
        return heuristic_choice.cloned();
    }
    let best_outcome_call = outcome_calls
        .iter()
        .max_by(|(_, left), (_, right)| left.advantage().total_cmp(&right.advantage()))
        .copied();
    let margin = call_outcome_margin();

    match policy {
        CallOutcomePolicy::Veto => {
            if let Some((heuristic_action, heuristic_score)) = heuristic_call
                && heuristic_score > 0.0
                && let Some((_, evaluation)) = outcome_calls
                    .iter()
                    .find(|(action, _)| *action == heuristic_action)
                && evaluation.advantage() >= -margin
            {
                return Some(heuristic_action.clone());
            }
            pass.cloned()
        }
        CallOutcomePolicy::Guard => {
            if let Some((heuristic_action, heuristic_score)) = heuristic_call
                && heuristic_score > 0.0
                && let Some((_, evaluation)) = outcome_calls
                    .iter()
                    .find(|(action, _)| *action == heuristic_action)
                && !(evaluation.advantage() < -margin && evaluation.pass_strictly_dominates())
            {
                return Some(heuristic_action.clone());
            }
            if heuristic_call.is_none_or(|(_, score)| score <= 0.0)
                && let Some((action, evaluation)) = best_outcome_call
                && evaluation.advantage() > margin
                && evaluation.call_strictly_dominates()
                && benchmark_call_outcome_addition_scope_allows(observation, action)
            {
                return Some(action.clone());
            }
            pass.cloned()
        }
        CallOutcomePolicy::Add => {
            if let Some((heuristic_action, heuristic_score)) = heuristic_call
                && heuristic_score > 0.0
            {
                return Some(heuristic_action.clone());
            }
            if let Some((action, evaluation)) = best_outcome_call
                && evaluation.advantage() > margin
                && evaluation.call_strictly_dominates()
                && benchmark_call_outcome_addition_scope_allows(observation, action)
            {
                return Some(action.clone());
            }
            pass.cloned()
        }
        CallOutcomePolicy::Replace => best_outcome_call
            .filter(|(_, evaluation)| {
                evaluation.advantage() > margin && evaluation.call_strictly_dominates()
            })
            .map(|(action, _)| action.clone())
            .or_else(|| pass.cloned()),
        CallOutcomePolicy::Off | CallOutcomePolicy::Shadow => heuristic_choice.cloned(),
    }
}

fn benchmark_call_outcome_addition_scope_allows(
    _observation: &Observation,
    _action: &Action,
) -> bool {
    true
}

fn best_discard_action<'a>(
    observation: &Observation,
    actions: &'a [Action],
    persona: CpuPersona,
    forced_discard: Option<(u8, i32, bool)>,
    decision: &CpuDecisionContext,
) -> Option<(&'a Action, DiscardEvaluation)> {
    // The match objective is fixed before any tile candidate is evaluated.
    // Candidate hand probabilities can satisfy or fail this objective, but
    // cannot silently redefine it after seeing a favorable local metric.
    let strategy = strategic_policy(&decision.public.match_context);
    let mut evaluated = actions
        .iter()
        .filter(|action| action.action_type == ActionType::Discard)
        .map(|action| {
            (
                action,
                evaluate_discard(observation, action, persona, decision),
            )
        })
        .collect::<Vec<_>>();
    apply_two_step_progress_adjustment(observation, &mut evaluated);
    if let Some((tile, shanten, _)) = forced_discard {
        // A probabilistic riichi branch decision must execute the exact discard
        // whose continuation distribution was compared. Re-selecting here can
        // silently turn `Dama` into a rebuild, or a chosen rebuild into tenpai.
        evaluated.retain(|(action, evaluation)| {
            action
                .tile
                .is_some_and(|candidate| candidate / 4 == tile / 4)
                && evaluation.shanten == shanten
        });
    }
    let allow_bad_wait_rebuild = forced_discard.is_some_and(|(_, _, rebuild)| rebuild);
    let baseline_index = evaluated
        .iter()
        .enumerate()
        .max_by(|(_, (left, left_eval)), (_, (right, right_eval))| {
            compare_discard_evaluations(
                observation,
                left,
                *left_eval,
                right,
                *right_eval,
                allow_bad_wait_rebuild,
            )
        })
        .map(|(index, _)| index)?;
    let agari_ease_index = agari_ease_pareto_replacement_index(
        observation,
        &evaluated,
        baseline_index,
        allow_bad_wait_rebuild,
    );
    let shape_index = shape_transition_replacement_index(
        observation,
        &evaluated,
        agari_ease_index,
        allow_bad_wait_rebuild,
        decision,
    );
    let selected_index = full_completion_replacement_index(
        observation,
        &evaluated,
        shape_index,
        allow_bad_wait_rebuild,
        decision,
        strategy,
    );
    let selected_index = flex_value_replacement_index(
        observation,
        &evaluated,
        selected_index,
        allow_bad_wait_rebuild,
        decision,
        strategy,
    );
    let selected_index = discard_transformer_replacement_index(
        observation,
        &evaluated,
        selected_index,
        allow_bad_wait_rebuild,
        decision,
    );
    let selected_index = return_critic_replacement_index(
        observation,
        &evaluated,
        selected_index,
        allow_bad_wait_rebuild,
        decision,
        strategy,
    );
    let selected_index = pass_ev_replacement_index(
        observation,
        &evaluated,
        selected_index,
        allow_bad_wait_rebuild,
        decision,
        persona,
    );
    evaluated
        .get(selected_index)
        .map(|(action, evaluation)| (*action, *evaluation))
}

fn pass_ev_replacement_index(
    _observation: &Observation,
    _evaluated: &[(&Action, DiscardEvaluation)],
    baseline_index: usize,
    _allow_bad_wait_rebuild: bool,
    _decision: &CpuDecisionContext,
    _persona: CpuPersona,
) -> usize {
    baseline_index
}

fn discard_transformer_replacement_index(
    _observation: &Observation,
    _evaluated: &[(&Action, DiscardEvaluation)],
    baseline_index: usize,
    _allow_bad_wait_rebuild: bool,
    _decision: &CpuDecisionContext,
) -> usize {
    // The H039 candidate did not pass the practical rank guardrail. Keeping
    // the release binary on the validated handcrafted choice also avoids
    // embedding an unpromoted model solely because a capability is reserved.
    baseline_index
}

fn return_critic_replacement_index(
    _observation: &Observation,
    _evaluated: &[(&Action, DiscardEvaluation)],
    baseline_index: usize,
    _allow_bad_wait_rebuild: bool,
    _decision: &CpuDecisionContext,
    _strategy: StrategicPolicy,
) -> usize {
    baseline_index
}

/// H016f keeps the established policy as the baseline and changes the discard
/// only when another candidate is Pareto-safe on early completion, eventual
/// winability, expected points, conditional points, and discard danger.
fn agari_ease_pareto_replacement_index(
    observation: &Observation,
    evaluated: &[(&Action, DiscardEvaluation)],
    baseline_index: usize,
    allow_bad_wait_rebuild: bool,
) -> usize {
    if !placement_aware_agari_ease_selection_enabled()
        || requires_defensive_comparison(observation)
        || allow_bad_wait_rebuild
    {
        return baseline_index;
    }
    let Some((_, baseline)) = evaluated.get(baseline_index) else {
        return baseline_index;
    };
    let Some(baseline_ease) = baseline.agari_ease else {
        return baseline_index;
    };
    if !(0..=1).contains(&baseline.shanten) {
        return baseline_index;
    }

    let value_retention = agari_ease_value_retention(observation);
    evaluated
        .iter()
        .enumerate()
        .filter(|(index, (_, candidate))| {
            *index != baseline_index
                && (0..=1).contains(&candidate.shanten)
                && candidate.agari_ease.is_some_and(|candidate_ease| {
                    agari_ease_pareto_dominates(
                        *candidate,
                        candidate_ease,
                        *baseline,
                        baseline_ease,
                        value_retention,
                    )
                })
        })
        .max_by(|(_, (_, left)), (_, (_, right))| {
            agari_ease_strategy_value(*left)
                .unwrap_or(f64::NEG_INFINITY)
                .total_cmp(&agari_ease_strategy_value(*right).unwrap_or(f64::NEG_INFINITY))
                .then_with(|| left.utility.total_cmp(&right.utility))
        })
        .map_or(baseline_index, |(index, _)| index)
}

fn agari_ease_pareto_dominates(
    candidate: DiscardEvaluation,
    candidate_ease: AgariEaseProjection,
    baseline: DiscardEvaluation,
    baseline_ease: AgariEaseProjection,
    value_retention: f64,
) -> bool {
    let utility_tolerance = if candidate.shanten == baseline.shanten {
        8.0
    } else {
        18.0
    };
    if candidate.utility + utility_tolerance < baseline.utility
        || candidate.danger > baseline.danger + 1.0
        || candidate_ease.win_within_three_cycles + 0.005 < baseline_ease.win_within_three_cycles
        || candidate_ease.win_by_wall + 0.010 < baseline_ease.win_by_wall
        || candidate_ease.expected_value + 0.75 < baseline_ease.expected_value
        || candidate_ease.conditional_value
            < baseline_ease.conditional_value * value_retention.clamp(0.80, 1.0)
    {
        return false;
    }
    let early_gain = candidate_ease.win_within_three_cycles - baseline_ease.win_within_three_cycles;
    let eventual_gain = candidate_ease.win_by_wall - baseline_ease.win_by_wall;
    let expected_value_gain = candidate_ease.expected_value - baseline_ease.expected_value;
    early_gain >= 0.015 || eventual_gain >= 0.025 || expected_value_gain >= 2.0
}

fn agari_ease_strategy_value(evaluation: DiscardEvaluation) -> Option<f64> {
    let ease = evaluation.agari_ease?;
    Some(
        ease.win_within_three_cycles * 35.0 + ease.win_by_wall * 55.0 + ease.expected_value * 0.50
            - evaluation.danger * 0.04,
    )
}

/// Reconsiders only an otherwise near-equivalent discard.  The candidate must
/// preserve current shanten, hand value, and danger, then dominate the baseline
/// on a probability derived from remaining tiles.  There is no tile-rank bonus:
/// a middle tile is retained only when its enumerated continuations produce the
/// stronger path.
fn shape_transition_replacement_index(
    observation: &Observation,
    evaluated: &[(&Action, DiscardEvaluation)],
    baseline_index: usize,
    allow_bad_wait_rebuild: bool,
    decision: &CpuDecisionContext,
) -> usize {
    if !shape_transition_selection_enabled()
        || !shape_transition_scope_allows(observation)
        || requires_defensive_comparison(observation)
        || allow_bad_wait_rebuild
    {
        return baseline_index;
    }
    let Some((baseline_action, baseline)) = evaluated.get(baseline_index) else {
        return baseline_index;
    };
    if !(1..=3).contains(&baseline.shanten) {
        return baseline_index;
    }
    let baseline_projection =
        shape_transition_after_discard(observation, baseline_action, baseline.shanten, decision);
    let include_call = shape_transition_call_selection_enabled();
    let selection_progress = |projection: ShapeTransitionProjection| {
        if include_call {
            projection.combined_progress()
        } else {
            projection.progress_within_two_draws
        }
    };

    evaluated
        .iter()
        .enumerate()
        .filter(|(index, (_, candidate))| {
            *index != baseline_index
                && candidate.shanten == baseline.shanten
                && candidate.utility + 0.50 >= baseline.utility
                && candidate.value + 1.0 >= baseline.value
                && candidate.danger <= baseline.danger + 0.50
        })
        .filter_map(|(index, (action, candidate))| {
            let projection =
                shape_transition_after_discard(observation, action, candidate.shanten, decision);
            let progress_gain =
                selection_progress(projection) - selection_progress(baseline_projection);
            let same_shape_gain = projection.same_shanten_upgrade_probability
                - baseline_projection.same_shanten_upgrade_probability;
            let future_win_safe =
                projection.future_win_by_wall + 0.002 >= baseline_projection.future_win_by_wall;
            let expected_ukeire_safe =
                projection.expected_next_ukeire + 0.25 >= baseline_projection.expected_next_ukeire;
            (future_win_safe
                && expected_ukeire_safe
                && (progress_gain >= 0.010 || same_shape_gain >= 0.025))
                .then_some((index, projection, *candidate))
        })
        .max_by(|(_, left_projection, left), (_, right_projection, right)| {
            selection_progress(*left_projection)
                .total_cmp(&selection_progress(*right_projection))
                .then_with(|| {
                    left_projection
                        .future_win_by_wall
                        .total_cmp(&right_projection.future_win_by_wall)
                })
                .then_with(|| left.utility.total_cmp(&right.utility))
        })
        .map_or(baseline_index, |(index, _, _)| index)
}

/// H028 compares complete hand-end distributions only among candidates that
/// the established policy already considers close.  The rollout result does
/// not replace defense or hand value with a single win-rate scalar: a candidate
/// must preserve tenpai reachability, conditional win value, and deal-in risk.
fn full_completion_replacement_index(
    observation: &Observation,
    evaluated: &[(&Action, DiscardEvaluation)],
    baseline_index: usize,
    allow_bad_wait_rebuild: bool,
    decision: &CpuDecisionContext,
    strategy: StrategicPolicy,
) -> usize {
    if !decision.capabilities.full_completion_selection
        || !full_completion_selection_enabled()
        || !full_completion_scope_allows(observation)
        || requires_defensive_comparison(observation)
        || allow_bad_wait_rebuild
    {
        return baseline_index;
    }
    let Some((baseline_action, baseline)) = evaluated.get(baseline_index) else {
        return baseline_index;
    };
    if !(1..=3).contains(&baseline.shanten)
        || !full_completion_shanten_scope_allows(observation, baseline.shanten)
    {
        return baseline_index;
    }
    if unified_return_discard_enabled()
        && unified_return_discard_state_scope_allows(observation, decision)
    {
        return unified_return_discard_replacement_index(
            observation,
            evaluated,
            baseline_index,
            decision,
        );
    }
    let strict_confirmation = full_completion_requires_strict_confirmation();
    let mut thresholds = full_completion_thresholds(observation, strict_confirmation);
    benchmark_expand_full_completion_candidate_gate(observation, baseline.shanten, &mut thresholds);
    if strategy_objective_selection_enabled_for(decision) {
        match strategy.objective {
            StrategicObjective::ProtectPlacement => {
                thresholds.utility_tolerance = thresholds.utility_tolerance.max(0.60);
            }
            StrategicObjective::FastRankUp | StrategicObjective::BuildRequiredValue => {
                thresholds.utility_tolerance = thresholds.utility_tolerance.max(0.75);
                thresholds.value_tolerance = thresholds.value_tolerance.max(1.50);
            }
            StrategicObjective::Balanced | StrategicObjective::RecoverRawScore => {}
        }
    }
    let eligible = evaluated
        .iter()
        .enumerate()
        .filter(|(index, (_, candidate))| {
            *index != baseline_index
                && candidate.shanten == baseline.shanten
                && candidate.utility + thresholds.utility_tolerance >= baseline.utility
                && candidate.value + thresholds.value_tolerance >= baseline.value
                && candidate.danger
                    <= baseline.danger
                        + if strategy_objective_selection_enabled_for(decision)
                            && matches!(
                                strategy.objective,
                                StrategicObjective::FastRankUp
                                    | StrategicObjective::BuildRequiredValue
                            )
                        {
                            0.50
                        } else if strict_confirmation {
                            0.0
                        } else {
                            0.50
                        }
        })
        .collect::<Vec<_>>();
    if eligible.is_empty() {
        return baseline_index;
    }
    let include_calls = full_completion_calls_enabled();
    let value_honor_calls_only = full_completion_value_honor_calls_only();
    let preserve_value_honor_call_route =
        full_completion_requires_value_honor_call_route_preservation();
    let shape_selection_progress = |projection: ShapeTransitionProjection| {
        if include_calls && !value_honor_calls_only {
            projection.combined_progress()
        } else {
            projection.progress_within_two_draws
        }
    };
    let baseline_projection =
        full_completion_after_discard(observation, baseline_action, decision, include_calls);
    let match_utility_guard = full_completion_match_utility_guard_enabled();
    let baseline_match_utility = match_utility_guard.then(|| {
        full_completion_match_utility(observation, baseline_action, decision, baseline_projection)
    });
    let baseline_shape = full_completion_requires_shape_confirmation().then(|| {
        shape_transition_after_discard(observation, baseline_action, baseline.shanten, decision)
    });
    // This is a policy-confidence gate, not a metric scope. Every otherwise
    // eligible candidate below still receives the complete hand-end and shape
    // projections; only the final authority to replace the established policy
    // is bounded by held-out calibration.
    let replacement_reliable =
        full_completion_replacement_reliability_allows(observation, baseline.shanten);

    eligible
        .into_iter()
        .filter_map(|(index, (action, candidate))| {
            let projection =
                full_completion_after_discard(observation, action, decision, include_calls);
            let win_gain = projection.win() - baseline_projection.win();
            let tenpai_gain = projection.tenpai_by_wall - baseline_projection.tenpai_by_wall;
            let deal_in_safe = projection.deal_in <= baseline_projection.deal_in + 0.002;
            let value_honor_call_route_safe = !preserve_value_honor_call_route
                || projection.value_honor_call_by_wall + 1.0e-9
                    >= baseline_projection.value_honor_call_by_wall;
            let value_safe =
                projection.conditional_win_value + 1.5 >= baseline_projection.conditional_win_value;
            let expected_value_gain =
                projection.expected_win_value - baseline_projection.expected_win_value;
            let objective_confirmed = strategy_objective_selection_enabled_for(decision)
                && strategy_objective_confirmation(strategy, baseline_projection, projection);
            let match_utility = match_utility_guard
                .then(|| full_completion_match_utility(observation, action, decision, projection));
            let match_utility_safe =
                baseline_match_utility
                    .zip(match_utility)
                    .is_none_or(|(baseline, candidate)| {
                        candidate >= baseline + thresholds.match_utility_margin
                    });
            let shape_confirmed = baseline_shape.is_none_or(|baseline_shape| {
                let candidate_shape = shape_transition_after_discard(
                    observation,
                    action,
                    candidate.shanten,
                    decision,
                );
                let progress_gain = shape_selection_progress(candidate_shape)
                    - shape_selection_progress(baseline_shape);
                let upgrade_gain = candidate_shape.same_shanten_upgrade_probability
                    - baseline_shape.same_shanten_upgrade_probability;
                let future_win_safe =
                    candidate_shape.future_win_by_wall + 0.002 >= baseline_shape.future_win_by_wall;
                let next_ukeire_safe = candidate_shape.expected_next_ukeire + 0.25
                    >= baseline_shape.expected_next_ukeire;
                future_win_safe
                    && next_ukeire_safe
                    && if strict_confirmation {
                        progress_gain >= thresholds.shape_progress_gain
                            || upgrade_gain >= thresholds.shape_upgrade_gain
                    } else {
                        progress_gain >= 0.005 || upgrade_gain >= 0.015
                    }
            });
            let tenpai_safe = if baseline_shape.is_some() {
                tenpai_gain >= thresholds.tenpai_gain
            } else {
                tenpai_gain >= -0.005
            };
            (replacement_reliable
                && tenpai_safe
                && deal_in_safe
                && value_honor_call_route_safe
                && value_safe
                && match_utility_safe
                && shape_confirmed
                && (win_gain >= thresholds.win_gain || objective_confirmed)
                && (!full_completion_requires_shape_confirmation()
                    || expected_value_gain >= thresholds.expected_value_gain
                    || objective_confirmed))
                .then_some((
                    index,
                    projection,
                    match_utility.unwrap_or(0.0),
                    strategy_objective_score(strategy, projection, decision),
                    *candidate,
                ))
        })
        .max_by(
            |(_, left_projection, left_match_utility, left_objective, left),
             (_, right_projection, right_match_utility, right_objective, right)| {
                left_objective
                    .total_cmp(right_objective)
                    .then_with(|| left_match_utility.total_cmp(right_match_utility))
                    .then_with(|| left_projection.win().total_cmp(&right_projection.win()))
                    .then_with(|| {
                        left_projection
                            .tenpai_by_wall
                            .total_cmp(&right_projection.tenpai_by_wall)
                    })
                    .then_with(|| right_projection.deal_in.total_cmp(&left_projection.deal_in))
                    .then_with(|| left.utility.total_cmp(&right.utility))
            },
        )
        .map_or(baseline_index, |(index, _, _, _, _)| index)
}

/// Direct terminal-return selector used only by the H061 rejection-screen
/// candidate. It explores every same-shanten discard instead of considering
/// only candidates already approved by local utility/value/danger thresholds.
/// Common-random-number rollouts keep the comparison paired, while the
/// complete outcome utility accounts for wins, deal-ins, draws, raw points,
/// and placement consequences in one unit.
fn unified_return_discard_replacement_index(
    observation: &Observation,
    evaluated: &[(&Action, DiscardEvaluation)],
    baseline_index: usize,
    decision: &CpuDecisionContext,
) -> usize {
    let Some((baseline_action, baseline)) = evaluated.get(baseline_index) else {
        return baseline_index;
    };
    if !(1..=3).contains(&baseline.shanten) {
        return baseline_index;
    }

    let include_calls = unified_return_future_calls_enabled();
    let baseline_projection =
        full_completion_after_discard(observation, baseline_action, decision, include_calls);
    let baseline_return =
        full_completion_match_utility(observation, baseline_action, decision, baseline_projection);
    let return_policy = unified_return_policy();
    let return_order = unified_return_order();
    let (win_tolerance, deal_in_tolerance, rank_loss_tolerance) = unified_return_risk_tolerances();
    let selected = evaluated
        .iter()
        .enumerate()
        .filter(|(_, (_, candidate))| candidate.shanten == baseline.shanten)
        .filter_map(|(index, (action, candidate))| {
            let projection =
                full_completion_after_discard(observation, action, decision, include_calls);
            match return_policy {
                UnifiedReturnPolicy::RiskBoundedV2 | UnifiedReturnPolicy::StableV3
                    if projection.win() + win_tolerance < baseline_projection.win()
                        || projection.deal_in > baseline_projection.deal_in + deal_in_tolerance
                        || projection.deal_in_rank_loss
                            > baseline_projection.deal_in_rank_loss + rank_loss_tolerance =>
                {
                    return None;
                }
                _ => {}
            }
            let terminal_return =
                full_completion_match_utility(observation, action, decision, projection);
            Some((index, terminal_return, projection, *candidate))
        })
        .max_by(
            |(_, left_return, left_projection, left),
             (_, right_return, right_projection, right)| {
                let primary = match return_order {
                    UnifiedReturnOrder::MatchUtility => left_return.total_cmp(right_return),
                    UnifiedReturnOrder::WinProbability => {
                        left_projection.win().total_cmp(&right_projection.win())
                    }
                    UnifiedReturnOrder::ExpectedWinValue => left_projection
                        .expected_win_value
                        .total_cmp(&right_projection.expected_win_value),
                    UnifiedReturnOrder::PlacementSwing => (left_projection.placement_gain_by_win
                        - left_projection.deal_in_rank_loss)
                        .total_cmp(
                            &(right_projection.placement_gain_by_win
                                - right_projection.deal_in_rank_loss),
                        ),
                    UnifiedReturnOrder::WinMinusDealIn => (left_projection.win()
                        - left_projection.deal_in)
                        .total_cmp(&(right_projection.win() - right_projection.deal_in)),
                };
                primary
                    .then_with(|| left_return.total_cmp(right_return))
                    .then_with(|| left_projection.win().total_cmp(&right_projection.win()))
                    .then_with(|| right_projection.deal_in.total_cmp(&left_projection.deal_in))
                    .then_with(|| left.utility.total_cmp(&right.utility))
            },
        );
    let Some((selected_index, selected_return, _, _)) = selected else {
        return baseline_index;
    };
    if selected_index != baseline_index
        && selected_return < baseline_return + unified_return_min_advantage()
    {
        return baseline_index;
    }
    if matches!(return_policy, UnifiedReturnPolicy::StableV3) && selected_index != baseline_index {
        let rollouts = full_completion_rollout_count(decision);
        let stable_baseline = full_completion_after_discard_with_commitment_and_sample_offset(
            observation,
            baseline_action,
            decision,
            include_calls,
            rollouts,
            InitialTenpaiCommitment::Automatic,
            rollouts,
        );
        let stable_selected = full_completion_after_discard_with_commitment_and_sample_offset(
            observation,
            evaluated[selected_index].0,
            decision,
            include_calls,
            rollouts,
            InitialTenpaiCommitment::Automatic,
            rollouts,
        );
        let stable_baseline_return =
            full_completion_match_utility(observation, baseline_action, decision, stable_baseline);
        let stable_selected_return = full_completion_match_utility(
            observation,
            evaluated[selected_index].0,
            decision,
            stable_selected,
        );
        if stable_selected.win() + win_tolerance < stable_baseline.win()
            || stable_selected.deal_in > stable_baseline.deal_in + deal_in_tolerance
            || stable_selected.deal_in_rank_loss
                > stable_baseline.deal_in_rank_loss + rank_loss_tolerance
            || stable_selected_return < stable_baseline_return + unified_return_min_advantage()
        {
            return baseline_index;
        }
    }

    selected_index
}

fn flex_value_replacement_index(
    _observation: &Observation,
    _evaluated: &[(&Action, DiscardEvaluation)],
    baseline_index: usize,
    _allow_bad_wait_rebuild: bool,
    _decision: &CpuDecisionContext,
    _strategy: StrategicPolicy,
) -> usize {
    // H043 remains measurement-only in product builds until paired holdout and
    // an independent replication satisfy every practical-play guardrail.
    baseline_index
}

fn benchmark_expand_full_completion_candidate_gate(
    _observation: &Observation,
    _baseline_shanten: i32,
    _thresholds: &mut FullCompletionThresholds,
) {
}

fn strategy_objective_confirmation(
    strategy: StrategicPolicy,
    baseline: FullCompletionProjection,
    candidate: FullCompletionProjection,
) -> bool {
    if strategy.phase_strength < 0.30 {
        return false;
    }
    match strategy.objective {
        StrategicObjective::Balanced | StrategicObjective::RecoverRawScore => false,
        StrategicObjective::ProtectPlacement => {
            baseline.deal_in_rank_loss - candidate.deal_in_rank_loss >= 0.004
                && candidate.win() + 0.005 >= baseline.win()
                && candidate.expected_win_value + 0.35 >= baseline.expected_win_value
        }
        StrategicObjective::FastRankUp => {
            candidate.placement_gain_by_win > baseline.placement_gain_by_win + 0.004
                && candidate.win() + 0.004 >= baseline.win()
                && candidate.deal_in_rank_loss <= baseline.deal_in_rank_loss + 0.002
        }
        StrategicObjective::BuildRequiredValue => {
            let required_value_gain = match strategy.direct_ron_points.unwrap_or(8_000) {
                points if points <= 3_900 => candidate.win_3900_or_more - baseline.win_3900_or_more,
                points if points <= 8_000 => {
                    candidate.win_mangan_or_more - baseline.win_mangan_or_more
                }
                _ => candidate.win_haneman_or_more - baseline.win_haneman_or_more,
            };
            (candidate.placement_gain_by_win > baseline.placement_gain_by_win + 0.004
                || required_value_gain >= 0.006)
                && candidate.win() + 0.012 >= baseline.win()
                && candidate.deal_in_rank_loss <= baseline.deal_in_rank_loss + 0.002
        }
    }
}

fn strategy_objective_score(
    strategy: StrategicPolicy,
    projection: FullCompletionProjection,
    decision: &CpuDecisionContext,
) -> f64 {
    if !strategy_objective_selection_enabled_for(decision) {
        return 0.0;
    }
    match strategy.objective {
        StrategicObjective::Balanced | StrategicObjective::RecoverRawScore => 0.0,
        StrategicObjective::ProtectPlacement => {
            -projection.deal_in_rank_loss * 100.0 + projection.win() * 8.0
        }
        StrategicObjective::FastRankUp => {
            projection.placement_gain_by_win * 100.0 + projection.win() * 12.0
        }
        StrategicObjective::BuildRequiredValue => {
            let value_probability = match strategy.direct_ron_points.unwrap_or(8_000) {
                points if points <= 3_900 => projection.win_3900_or_more,
                points if points <= 8_000 => projection.win_mangan_or_more,
                _ => projection.win_haneman_or_more,
            };
            projection.placement_gain_by_win * 80.0 + value_probability * 30.0
        }
    }
}

fn strategic_required_point_threshold(strategy: StrategicPolicy) -> Option<u32> {
    matches!(
        strategy.objective,
        StrategicObjective::FastRankUp | StrategicObjective::BuildRequiredValue
    )
    .then(|| strategy.direct_ron_points)
    .flatten()
    .and_then(|points| u32::try_from(points.max(0)).ok())
    .filter(|points| *points > 0)
}

/// Caps only the marginal value comparison; the full score distribution and
/// match utility stay intact. This avoids rewarding a 12,000-point branch over
/// a more robust 2,000-point branch when a cheap win already serves the fixed
/// placement objective, without pretending the larger hand has no value.

fn strategic_point_value_cap(strategy: StrategicPolicy) -> u32 {
    match strategy.objective {
        StrategicObjective::ProtectPlacement => 2_000,
        StrategicObjective::FastRankUp | StrategicObjective::BuildRequiredValue => strategy
            .direct_ron_points
            .and_then(|points| u32::try_from(points.max(0)).ok())
            .unwrap_or(8_000)
            .clamp(1_000, 32_000),
        StrategicObjective::Balanced => 8_000,
        StrategicObjective::RecoverRawScore => 32_000,
    }
}

fn agari_ease_value_retention(observation: &Observation) -> f64 {
    let context = match_context(observation);
    let goal = placement_goal(&context);
    if goal.is_final_regular_hand {
        if goal.rank == 0 {
            return 0.82;
        }
        if goal.dealer_win_keeps_condition_alive {
            return 0.86;
        }
        return match goal.direct_ron_points {
            Some(points) if points <= 2_000 => 0.82,
            Some(points) if points <= 3_900 => 0.94,
            _ => 1.0,
        };
    }
    match goal.rank {
        0 => 0.82,
        1 => 0.92,
        2 => 0.94,
        _ => 1.0,
    }
}

fn agari_ease_metrics_enabled() -> bool {
    true
}

fn placement_aware_agari_ease_selection_enabled() -> bool {
    false
}

fn shape_transition_selection_enabled() -> bool {
    false
}

fn shape_transition_scope_allows(_observation: &Observation) -> bool {
    false
}

fn shape_transition_call_selection_enabled() -> bool {
    false
}

fn full_completion_selection_enabled() -> bool {
    true
}

fn full_completion_calls_enabled() -> bool {
    false
}

fn full_completion_value_honor_calls_only() -> bool {
    false
}

fn full_completion_requires_value_honor_call_route_preservation() -> bool {
    false
}

fn full_completion_requires_shape_confirmation() -> bool {
    true
}

fn full_completion_requires_strict_confirmation() -> bool {
    true
}

fn full_completion_opponent_continuation_enabled() -> bool {
    true
}

fn full_completion_match_utility_guard_enabled() -> bool {
    true
}

fn full_completion_match_utility_margin() -> f64 {
    100.0
}

fn full_completion_thresholds(
    observation: &Observation,
    strict_confirmation: bool,
) -> FullCompletionThresholds {
    let _ = observation;

    let confident_later_turn = false;

    if confident_later_turn {
        let moderate = false;
        return FullCompletionThresholds {
            utility_tolerance: if moderate { 0.30 } else { 0.20 },
            value_tolerance: if moderate { 0.65 } else { 0.50 },
            win_gain: if moderate { 0.020 } else { 0.025 },
            tenpai_gain: if moderate { 0.020 } else { 0.025 },
            expected_value_gain: if moderate { 1.00 } else { 1.25 },
            shape_progress_gain: if moderate { 0.020 } else { 0.025 },
            shape_upgrade_gain: if moderate { 0.040 } else { 0.050 },
            match_utility_margin: if moderate { 150.0 } else { 250.0 },
        };
    }
    if strict_confirmation {
        FullCompletionThresholds {
            utility_tolerance: 0.35,
            value_tolerance: 0.75,
            win_gain: 0.015,
            tenpai_gain: 0.015,
            expected_value_gain: 0.75,
            shape_progress_gain: 0.015,
            shape_upgrade_gain: 0.030,
            match_utility_margin: full_completion_match_utility_margin(),
        }
    } else {
        FullCompletionThresholds {
            utility_tolerance: 0.75,
            value_tolerance: 1.50,
            win_gain: 0.008,
            tenpai_gain: 0.005,
            expected_value_gain: 0.25,
            shape_progress_gain: 0.005,
            shape_upgrade_gain: 0.015,
            match_utility_margin: full_completion_match_utility_margin(),
        }
    }
}

fn full_completion_post_discard_state_enabled() -> bool {
    false
}

fn full_completion_policy_consistent_continuation_enabled() -> bool {
    false
}

/// Every attack-state discard is evaluated. H030 removed the first-discard
/// proxy after two untouched 16-seed blocks favored the all-turn policy by
/// 0.0286 rank and 322 points per Orbit seat-game in aggregate. Replacement
/// still requires the established shape, value, danger, opponent-continuation,
/// and match-utility guardrails; threats remain with the defensive comparator.

fn full_completion_scope_allows(_observation: &Observation) -> bool {
    true
}

fn full_completion_replacement_reliability_allows(
    _observation: &Observation,
    _baseline_shanten: i32,
) -> bool {
    true
}

fn full_completion_shanten_scope_allows(_observation: &Observation, _shanten: i32) -> bool {
    true
}

fn kyushu_advantage(
    observation: &Observation,
    persona: CpuPersona,
    best_discard_shanten: i32,
) -> f64 {
    let player = observation.player_id as usize;

    let shanten = best_discard_shanten;
    if shanten <= 3 {
        return -24.0;
    }

    let context = match_context(observation);
    let goal = placement_goal(&context);
    let weights = decision_axis_weights(observation, persona);
    let distinct_terminals_and_honors = observation.hands[player]
        .iter()
        .map(|tile| (tile / 4) as u8)
        .filter(|tile| *tile >= 27 || matches!(tile % 9, 0 | 8))
        .collect::<std::collections::HashSet<_>>()
        .len();

    // Four-shanten hands are normally worth redrawing. A last-place player
    // with an unusually rich terminal/honor shape may retain the kokushi route,
    // while a leader values removing a highly volatile bad start.
    let rank_pressure = match goal.rank {
        0 => 2.5 * weights.safety,
        3 if distinct_terminals_and_honors >= 11 => -8.0 * weights.value,
        3 => -2.0 * weights.value,
        _ => 0.0,
    };
    f64::from(shanten - 2) * 7.0
        + (9usize.saturating_sub(distinct_terminals_and_honors) as f64) * 0.75
        + rank_pressure
        + benchmark_kyushu_advantage_bonus()
}

fn benchmark_kyushu_advantage_bonus() -> f64 {
    0.0
}

fn call_min_utility(observation: &Observation, action: &Action) -> f64 {
    let player = observation.player_id as usize;
    if matches!(action.action_type, ActionType::Ankan | ActionType::Kakan)
        || (action.action_type == ActionType::Daiminkan && !benchmark_legacy_kan_policy())
    {
        // Every kan evaluator is already expressed as an advantage over the
        // relevant alternative (best discard for ankan/kakan, pass for daiminkan).
        0.0
    } else if action.action_type == ActionType::Pon
        && action
            .tile
            .is_some_and(|tile| is_value_honor_for(observation, player, tile / 4))
        && !has_immediate_threat(observation)
    {
        // A value-honor pon locks in a legal yaku and removes a pair at once.
        // Keep the broader call threshold strict; only this concrete route gets
        // a small allowance so early three-shanten yakuhai hands are not missed.
        value_honor_call_min_utility(observation)
    } else {
        generic_call_min_utility(observation)
    }
}

fn call_advantage(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Option<f64> {
    let utility = call_utility(observation, action, persona, decision)?;
    let style_adjustment = if matches!(
        action.action_type,
        ActionType::Chi | ActionType::Pon | ActionType::Daiminkan
    ) {
        // A bounded two-point swing is enough to create visible style at the
        // genuinely close call/menzen boundary without making a bad call look
        // good.  Speed/value/safety and yaku legality remain in `call_utility`.
        (persona.call_weight - 1.0) * 20.0
    } else {
        0.0
    };
    Some(utility - call_min_utility(observation, action) + style_adjustment)
}

fn generic_call_min_utility(_observation: &Observation) -> f64 {
    20.0
}

fn value_honor_call_min_utility(_observation: &Observation) -> f64 {
    10.0
}

/// Grades every legal action from the same real-game observation used by the
/// opponents. The score is comparative within this position and is intended
/// for training feedback, not as a claim of a mathematically unique answer.
pub(crate) fn training_action_snapshots(
    observation: &Observation,
    actions: &[Action],
) -> Vec<TrainingActionSnapshot> {
    training_action_snapshots_with_profiles_and_capabilities(
        observation,
        actions,
        OpponentProfiles::product_defaults(),
        CpuCapabilities::resolve(CpuStrengthLevel::Level6),
    )
}

pub(crate) fn training_action_snapshots_with_profiles_and_capabilities(
    observation: &Observation,
    actions: &[Action],
    profiles: OpponentProfiles,
    capabilities: CpuCapabilities,
) -> Vec<TrainingActionSnapshot> {
    training_action_snapshots_with_profiles_capabilities_and_skills(
        observation,
        actions,
        profiles,
        capabilities,
        SkillSignals::neutral(),
    )
}

pub(crate) fn training_action_snapshots_with_profiles_capabilities_and_skills(
    observation: &Observation,
    actions: &[Action],
    profiles: OpponentProfiles,
    capabilities: CpuCapabilities,
    skill_signals: SkillSignals,
) -> Vec<TrainingActionSnapshot> {
    let decision = CpuDecisionContext::new_with_capabilities_and_skills(
        observation,
        profiles,
        capabilities,
        skill_signals,
    );
    training_action_snapshots_with_context(observation, actions, &decision)
}

/// One public decision, shared by advice and post-discard review. Replaced
/// whenever the engine prepares a new sequence; never shared between engines.
#[derive(Clone)]
pub(crate) struct PreparedHumanDecision {
    observation: Observation,
    decision: CpuDecisionContext,
    explanations: RefCell<Vec<(Action, DecisionExplanationSnapshot)>>,
}

impl PreparedHumanDecision {
    pub(crate) fn explain(&self, action: &Action) -> DecisionExplanationSnapshot {
        if let Some((_, explanation)) = self
            .explanations
            .borrow()
            .iter()
            .find(|(cached, _)| cached == action)
        {
            return explanation.clone();
        }
        let explanation = explain_action_with_context(&self.observation, action, &self.decision);
        self.explanations
            .borrow_mut()
            .push((action.clone(), explanation.clone()));
        explanation
    }
}

pub(crate) fn prepare_human_training(
    observation: &Observation,
    actions: &[Action],
    profiles: OpponentProfiles,
    skill_signals: SkillSignals,
) -> (Vec<TrainingActionSnapshot>, PreparedHumanDecision) {
    let decision = CpuDecisionContext::new_with_capabilities_and_skills(
        observation,
        profiles,
        CpuCapabilities::resolve(CpuStrengthLevel::Level6),
        skill_signals,
    );
    let training = training_action_snapshots_with_context(observation, actions, &decision);
    (
        training,
        PreparedHumanDecision {
            observation: observation.clone(),
            decision,
            explanations: RefCell::new(Vec::new()),
        },
    )
}

fn training_action_snapshots_with_context(
    observation: &Observation,
    actions: &[Action],
    decision: &CpuDecisionContext,
) -> Vec<TrainingActionSnapshot> {
    let persona = CpuPersona {
        id: "orbit-balanced",
        name: "オービット",
        style: "速度・打点・安全度を均等評価",
        speed_weight: 1.0,
        value_weight: 1.0,
        safety_weight: 1.0,
        call_weight: 1.0,
        placement_weight: 1.0,
    };
    let kan_evaluations = actions
        .iter()
        .map(|action| kan_evaluation(observation, action, persona, decision))
        .collect::<Vec<_>>();
    let mut evaluations = actions
        .iter()
        .zip(&kan_evaluations)
        .map(|(action, kan)| {
            if action.action_type == ActionType::Riichi {
                // The shared riichi projection below is intentionally the
                // only rollout here. Reusing it for scoring and explanation
                // keeps the training UI inexpensive on device.
                return (0.0, None);
            }
            kan.map_or_else(
                || training_utility(observation, action, persona, decision),
                |evaluation| (evaluation.utility, None),
            )
        })
        .collect::<Vec<_>>();
    let discard_indices = actions
        .iter()
        .enumerate()
        .filter_map(|(index, action)| (action.action_type == ActionType::Discard).then_some(index))
        .collect::<Vec<_>>();
    let mut adjusted_discards = discard_indices
        .iter()
        .filter_map(|&index| evaluations[index].1.map(|value| (&actions[index], value)))
        .collect::<Vec<_>>();
    apply_two_step_progress_adjustment(observation, &mut adjusted_discards);
    for (&index, (_, adjusted)) in discard_indices.iter().zip(adjusted_discards) {
        evaluations[index] = (adjusted.utility, Some(adjusted));
    }
    if agari_ease_metrics_enabled() {
        for &index in &discard_indices {
            if let Some(mut evaluation) = evaluations[index].1 {
                evaluation.agari_ease = evaluation.agari_ease.or_else(|| {
                    agari_ease_after_discard(
                        observation,
                        &actions[index],
                        evaluation.shanten,
                        decision,
                    )
                });
                evaluations[index].1 = Some(evaluation);
            }
        }
    }
    let riichi_action = actions
        .iter()
        .find(|action| action.action_type == ActionType::Riichi);
    let riichi_decision =
        riichi_action.map(|_| evaluate_riichi_decision(observation, actions, persona, decision));
    let forced_discard = riichi_decision.and_then(|evaluation| match evaluation.choice {
        RiichiPolicyChoice::Rebuild => evaluation.rebuild_tile.map(|tile| (tile, 1, true)),
        RiichiPolicyChoice::Dama if riichi_dama_commitment_enabled(observation, decision) => {
            evaluation.tenpai_tile.map(|tile| (tile, 0, false))
        }
        RiichiPolicyChoice::Declare | RiichiPolicyChoice::Dama => None,
    });
    let discard_baseline =
        best_discard_action(observation, actions, persona, forced_discard, decision)
            .map(|(_, evaluation)| evaluation);

    // Put every action on the same zero-is-pass / best-discard baseline used
    // by the actual chooser.  Previously calls were scored by raw utility even
    // though policy acceptance subtracts a call floor, and riichi used an
    // unrelated constant.  That could label a rejected call as 100 points or
    // exaggerate a one-point riichi preference into a major error.
    for (index, action) in actions.iter().enumerate() {
        let aligned = if let Some(baseline) = discard_baseline {
            match action.action_type {
                ActionType::Discard => None,
                ActionType::Riichi => Some(
                    baseline.utility
                        + riichi_decision.map_or(-12.0, |evaluation| {
                            if evaluation.choice == RiichiPolicyChoice::Declare {
                                evaluation.action_advantage()
                            } else {
                                (evaluation.riichi_over_dama / 100.0).clamp(-24.0, -0.01)
                            }
                        }),
                ),
                ActionType::Ankan | ActionType::Kakan => Some(
                    baseline.utility
                        + kan_evaluations[index].map_or(-24.0, |evaluation| evaluation.utility),
                ),
                ActionType::KyushuKyuhai => Some(
                    baseline.utility + kyushu_advantage(observation, persona, baseline.shanten),
                ),
                ActionType::Kita => Some(baseline.utility + 1.0),
                ActionType::Tsumo | ActionType::Ron => Some(
                    baseline.utility
                        + if should_accept_win(observation, action, persona, decision) {
                            100.0
                        } else {
                            -1.0
                        },
                ),
                ActionType::Chi | ActionType::Pon | ActionType::Daiminkan | ActionType::Pass => {
                    None
                }
            }
        } else {
            match action.action_type {
                ActionType::Chi | ActionType::Pon | ActionType::Daiminkan => {
                    Some(kan_evaluations[index].map_or_else(
                        || call_advantage(observation, action, persona, decision).unwrap_or(-24.0),
                        |evaluation| {
                            evaluation.utility
                                + if action.action_type == ActionType::Daiminkan {
                                    (persona.call_weight - 1.0) * 20.0
                                } else {
                                    0.0
                                }
                        },
                    ))
                }
                ActionType::Pass => Some(0.0),
                ActionType::Ron => Some(
                    if should_accept_win(observation, action, persona, decision) {
                        100.0
                    } else {
                        -1.0
                    },
                ),
                _ => None,
            }
        };
        if let Some(utility) = aligned {
            evaluations[index].0 = utility;
        }
    }
    // The navigator must recommend the same adopted Level 6 action that an
    // Orbit seat would actually play. Before H095 product integration this
    // path still called the old staged chooser, so the displayed explanation
    // could describe a different AI from the opponent policy.
    let recommended_action = if explainable_unified::enabled(decision) {
        explainable_unified::choose_action(observation, actions, decision)
            .or_else(|| choose_cpu_action_from_actions(observation, actions, persona, decision))
    } else {
        choose_cpu_action_from_actions(observation, actions, persona, decision)
    };
    let best_index = recommended_action
        .as_ref()
        .and_then(|recommended| actions.iter().position(|action| action == recommended))
        .or_else(|| {
            evaluations
                .iter()
                .enumerate()
                .max_by(|(_, left), (_, right)| {
                    left.0.partial_cmp(&right.0).unwrap_or(Ordering::Equal)
                })
                .map(|(index, _)| index)
        });
    let best_utility = best_index
        .and_then(|index| evaluations.get(index))
        .map(|evaluation| evaluation.0)
        .unwrap_or(0.0);

    actions
        .iter()
        .zip(evaluations)
        .enumerate()
        .map(|(index, (action, (utility, discard)))| {
            let response_outcome =
                response_call_outcome_evaluation(observation, action, persona, decision);
            let response_projection = response_outcome.map(|evaluation| {
                if action.action_type == ActionType::Pass {
                    evaluation.pass
                } else {
                    evaluation.call
                }
            });
            let score = if index == best_index.unwrap_or(usize::MAX) {
                100
            } else {
                (100.0 - (best_utility - utility).max(0.0) * 1.65)
                    .round()
                    .clamp(8.0, 96.0) as u8
            };
            TrainingActionSnapshot {
                score,
                recommended: Some(index) == best_index,
                summary: if action.action_type == ActionType::Riichi {
                    riichi_decision
                        .map(riichi_training_summary)
                        .unwrap_or_else(|| {
                            training_summary(
                                observation,
                                action,
                                discard,
                                kan_evaluations[index],
                                persona,
                                decision,
                            )
                        })
                } else {
                    training_summary(
                        observation,
                        action,
                        discard,
                        kan_evaluations[index],
                        persona,
                        decision,
                    )
                },
                shanten_after: discard.map(|value| value.shanten),
                effective_tiles: discard.map(|value| value.ukeire),
                inferred_effective_tiles: discard.map(|value| value.inferred_ukeire),
                future_shape_explored: (action.action_type == ActionType::Discard).then(|| {
                    action.tile.is_some_and(|tile| {
                        decision.shape_graph.get().is_some_and(|graph| {
                            graph.roots.iter().any(|root| {
                                root.discard_variant
                                    == tile / 4 * 2 + u8::from(is_red_five(u32::from(tile)))
                            })
                        })
                    })
                }),
                speed_score: discard.map(|value| value.speed.round().clamp(0.0, 100.0) as u8),
                value_score: discard.map(|value| value.value.round().clamp(0.0, 100.0) as u8),
                danger_score: discard.and_then(|value| {
                    has_public_discard_threat(observation)
                        .then_some(value.danger.round().clamp(0.0, 100.0) as u8)
                }),
                // Outside a concrete threat this axis is not zero; it is not
                // applicable.  Keeping it absent prevents the client from
                // drawing a misleading "poor defense" spoke during ordinary
                // hand building.
                safety_reserve_score: discard.and_then(|value| {
                    has_immediate_threat(observation)
                        .then_some(value.safety_reserve.round().clamp(0.0, 100.0) as u8)
                }),
                projected_win_within_three_cycles: discard
                    .and_then(|value| value.agari_ease)
                    .map(|projection| percent(projection.win_within_three_cycles)),
                projected_win_by_wall: discard
                    .and_then(|value| value.agari_ease)
                    .map(|projection| percent(projection.win_by_wall))
                    .or_else(|| response_projection.map(|projection| percent(projection.win()))),
                projected_conditional_points: discard
                    .and_then(|value| value.agari_ease)
                    .map(|projection| (projection.conditional_value * 100.0).round() as i32)
                    .or_else(|| {
                        response_projection.map(|projection| {
                            (projection.conditional_win_value * 100.0).round() as i32
                        })
                    }),
                projected_expected_points: discard
                    .and_then(|value| value.agari_ease)
                    .map(|projection| (projection.expected_value * 100.0).round() as i32)
                    .or_else(|| {
                        response_projection.map(|projection| {
                            (projection.expected_win_value * 100.0).round() as i32
                        })
                    }),
                projected_expected_ura_han: (action.action_type == ActionType::Riichi)
                    .then(|| {
                        riichi_decision
                            .map(|evaluation| evaluation.riichi.conditional_expected_ura_han as f32)
                    })
                    .flatten(),
                projected_any_ura_probability: (action.action_type == ActionType::Riichi)
                    .then(|| {
                        riichi_decision.map(|evaluation| {
                            percent(evaluation.riichi.conditional_any_ura_probability)
                        })
                    })
                    .flatten(),
                projected_ura_score_increase_probability: (action.action_type
                    == ActionType::Riichi)
                    .then(|| {
                        riichi_decision.map(|evaluation| {
                            percent(evaluation.riichi.conditional_ura_score_increase_probability)
                        })
                    })
                    .flatten(),
                projected_placement_gain_probability: (action.action_type == ActionType::Riichi)
                    .then(|| {
                        riichi_decision
                            .map(|evaluation| percent(evaluation.riichi.placement_gain_by_win))
                    })
                    .flatten()
                    .or_else(|| {
                        response_projection
                            .map(|projection| percent(projection.placement_gain_by_win))
                    }),
                yaku_plans: yaku_plan_snapshots(
                    observation,
                    action,
                    discard.map(|value| value.shanten),
                    discard.and_then(|value| value.agari_ease),
                    decision,
                ),
            }
        })
        .collect()
}

pub(crate) fn explain_action(
    observation: &Observation,
    action: &Action,
) -> DecisionExplanationSnapshot {
    explain_action_with_profiles_and_skills(
        observation,
        action,
        OpponentProfiles::product_defaults(),
        SkillSignals::neutral(),
    )
}

pub(crate) fn explain_action_with_profiles_and_skills(
    observation: &Observation,
    action: &Action,
    profiles: OpponentProfiles,
    skill_signals: SkillSignals,
) -> DecisionExplanationSnapshot {
    let decision = CpuDecisionContext::new_with_capabilities_and_skills(
        observation,
        profiles,
        CpuCapabilities::resolve(CpuStrengthLevel::Level6),
        skill_signals,
    );
    explain_action_with_context(observation, action, &decision)
}

fn explain_action_with_context(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
) -> DecisionExplanationSnapshot {
    let persona = CpuPersona {
        id: "orbit-balanced",
        name: "オービット",
        style: "速度・打点・安全度を均等評価",
        speed_weight: 1.0,
        value_weight: 1.0,
        safety_weight: 1.0,
        call_weight: 1.0,
        placement_weight: 1.0,
    };
    let (_, mut discard) = training_utility(observation, action, persona, decision);
    if let Some(mut evaluation) = discard
        && evaluation.agari_ease.is_none()
        && agari_ease_metrics_enabled()
    {
        evaluation.agari_ease =
            agari_ease_after_discard(observation, action, evaluation.shanten, decision);
        discard = Some(evaluation);
    }
    let kan = kan_evaluation(observation, action, persona, decision);
    decision_explanation(observation, action, discard, kan, persona, decision)
}

fn decision_explanation(
    observation: &Observation,
    action: &Action,
    discard: Option<DiscardEvaluation>,
    kan: Option<KanEvaluation>,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> DecisionExplanationSnapshot {
    let Some(evaluation) = discard else {
        return DecisionExplanationSnapshot {
            policy_id: if decision.capabilities.v10_planning {
                "orbit-level6-v10"
            } else {
                "orbit-level5-h095-river"
            },
            evaluation_scope: "打牌・鳴き・リーチ・見送りを同じ半荘returnで比較",
            policy_reasons: unified_policy_reason_strings(observation, action, decision),
            hand_reasons: vec![training_summary(
                observation,
                action,
                None,
                kan,
                persona,
                decision,
            )],
            position_reasons: position_reason_strings(observation),
            danger_details: Vec::new(),
            opponent_reads: Vec::new(),
            projected_points: None,
            shape_projection: None,
        };
    };
    let Some(tile) = action.tile else {
        return DecisionExplanationSnapshot {
            policy_id: if decision.capabilities.v10_planning {
                "orbit-level6-v10"
            } else {
                "orbit-level5-h095-river"
            },
            evaluation_scope: "打牌・鳴き・リーチ・見送りを同じ半荘returnで比較",
            policy_reasons: unified_policy_reason_strings(observation, action, decision),
            hand_reasons: vec![training_summary(
                observation,
                action,
                discard,
                kan,
                persona,
                decision,
            )],
            position_reasons: position_reason_strings(observation),
            danger_details: Vec::new(),
            opponent_reads: Vec::new(),
            projected_points: None,
            shape_projection: None,
        };
    };

    let mut hand = observation.hands[observation.player_id as usize].clone();
    remove_tile(&mut hand, tile);
    let projected_points = (evaluation.shanten == 0)
        .then(|| projected_tenpai_value(observation, &hand, None, decision))
        .flatten()
        .map(|value| (value * 100.0).round() as i32);
    let mut hand_reasons = vec![format!(
        "{}、速度{}・打点価値{}です。",
        semantic_ukeire_summary(observation, action, evaluation, decision),
        evaluation.speed.round() as i32,
        evaluation.value.round() as i32
    )];
    hand_reasons.extend(hand_value_reason_strings(observation, &hand));
    if let Some(ease) = evaluation.agari_ease {
        hand_reasons.push(format!(
            "上がりやすさは3巡以内{}%・局終了まで{}%（ロン{}%／ツモ{}%）、和了時の期待打点は約{}点です。",
            percent(ease.win_within_three_cycles),
            percent(ease.win_by_wall),
            percent(ease.ron_by_wall),
            percent(ease.tsumo_by_wall),
            (ease.conditional_value * 100.0).round().max(0.0) as i32
        ));
    }
    if let Some(points) = projected_points {
        hand_reasons.push(format!(
            "現在の待ちを残した場合のロン・ツモ混合期待打点は約{}点です。",
            points.max(0)
        ));
    }

    DecisionExplanationSnapshot {
        policy_id: if decision.capabilities.v10_planning {
            "orbit-level6-v10"
        } else {
            "orbit-level5-h095-river"
        },
        evaluation_scope: "打牌・鳴き・リーチ・見送りを同じ半荘returnで比較",
        policy_reasons: unified_policy_reason_strings(observation, action, decision),
        hand_reasons,
        position_reasons: position_reason_strings(observation),
        danger_details: danger_explanation_snapshots(observation, tile, decision),
        opponent_reads: Vec::new(),
        projected_points,
        shape_projection: crate::coaching_shape::project(
            observation,
            &hand,
            u32::from(tile),
            |future, concealed, wait| {
                let player = usize::from(future.player_id);
                let melds = future.melds[player].clone();
                let closed = melds.iter().all(|m| !m.opened);
                projected_win_result_for_hand(
                    future,
                    concealed.iter().map(|&t| t as u8).collect(),
                    melds,
                    wait * 4 + 1,
                    ActionType::Ron,
                    closed,
                )
                .is_some()
            },
        ),
    }
}

fn unified_policy_reason_strings(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
) -> Vec<String> {
    let mut reasons = vec![
        "速度・打点・放銃・横移動・流局を別々の足し算で決めず、半荘終了時の着順価値へそろえて比較しています。"
            .to_string(),
        if decision.capabilities.v10_planning {
            "今の受け入れに加え、残りツモまでの形変化と推定残り牌を比べます。受け入れの大きい候補も詳しい比較へ残し、未計算の結果を有利な点数として扱いません。".to_string()
        } else {
            "まず全候補を比較し、有力な候補をさらに詳しく確認します。".to_string()
        },
    ];
    if decision.capabilities.v10_planning {
        reasons.push("残り牌は自分の手牌・河・副露からの推定です。相手の非公開手牌や実際の山は見ていません。".to_string());
        if placement_goal(&decision.public.match_context).is_final_regular_hand {
            reasons.push(
                "最終局では、点数を戻すだけの価値を加えず、着順が変わる可能性と連荘を評価します。"
                    .to_string(),
            );
        }
    }
    if decision.capabilities.river_reading {
        reasons.push(
            "相手のテンパイ可能性は、公開された河・手出し/ツモ切り・副露・対リーチ反応から一度だけ推定し、攻守で二重加算しません。"
                .to_string(),
        );
    }
    if matches!(
        action.action_type,
        ActionType::Chi | ActionType::Pon | ActionType::Daiminkan
    ) {
        reasons.push(
            "鳴きは成立直後の打牌と、その後に残る和了率・打点・安全牌まで含めて見送りと比較します。"
                .to_string(),
        );
    } else if action.action_type == ActionType::Pass {
        reasons.push(
            "見送りは門前維持だけでなく、次巡以降の和了率・打点・守備余力を含む継続として評価します。"
                .to_string(),
        );
    } else if action.action_type == ActionType::Riichi {
        reasons.push(
            "リーチは供託・打点上昇・和了率・着順変化を、ダマ継続と同じ結果分布で比べます。"
                .to_string(),
        );
    }
    if has_immediate_threat(observation) {
        reasons.push(
            "現在の危険牌だけでなく、切った後に残る安全牌も次巡以降の退路として評価しています。"
                .to_string(),
        );
    }
    reasons
}

fn training_utility(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> (f64, Option<DiscardEvaluation>) {
    match action.action_type {
        ActionType::Tsumo | ActionType::Ron => (
            if should_accept_win(observation, action, persona, decision) {
                1_000.0
            } else {
                24.0
            },
            None,
        ),
        ActionType::Riichi => (
            if should_riichi(observation, persona, decision) {
                260.0
            } else {
                72.0
            },
            None,
        ),
        ActionType::Discard => {
            let evaluation = evaluate_discard(observation, action, persona, decision);
            (evaluation.utility, Some(evaluation))
        }
        ActionType::Chi
        | ActionType::Pon
        | ActionType::Daiminkan
        | ActionType::Ankan
        | ActionType::Kakan => (
            call_advantage(observation, action, persona, decision).unwrap_or(-24.0),
            None,
        ),
        ActionType::Pass => (0.0, None),
        ActionType::KyushuKyuhai => (36.0, None),
        ActionType::Kita => (8.0, None),
    }
}

fn training_summary(
    observation: &Observation,
    action: &Action,
    discard: Option<DiscardEvaluation>,
    kan: Option<KanEvaluation>,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> String {
    if let Some(value) = discard {
        let ukeire = semantic_ukeire_summary(observation, action, value, decision);
        if let Some(ease) = value.agari_ease {
            return format!(
                "{}・3巡内和了{}%・局内和了{}%・和了時約{}点・危険度{}",
                ukeire,
                percent(ease.win_within_three_cycles),
                percent(ease.win_by_wall),
                (ease.conditional_value * 100.0).round().max(0.0) as i32,
                value.danger.round() as i32
            );
        }
        return format!(
            "{}・速度{}・打点{}・危険度{}",
            ukeire,
            value.speed.round() as i32,
            value.value.round() as i32,
            value.danger.round() as i32
        );
    }
    match action.action_type {
        ActionType::Tsumo => "合法なツモ和了です".to_string(),
        ActionType::Ron => "合法なロン和了です".to_string(),
        ActionType::Riichi => {
            let evaluation = evaluate_riichi_decision(
                observation,
                &observation.legal_actions_method(),
                persona,
                decision,
            );
            riichi_training_summary(evaluation)
        }
        ActionType::Chi | ActionType::Pon | ActionType::Pass => {
            response_call_training_summary(observation, action, persona, decision)
        }
        ActionType::Daiminkan | ActionType::Ankan | ActionType::Kakan => {
            kan_training_summary(observation, action, kan, persona, decision)
        }
        ActionType::KyushuKyuhai => "九種九牌で局を終了します".to_string(),
        ActionType::Kita => "北を抜いてドラとして扱います".to_string(),
        ActionType::Discard => String::new(),
    }
}

/// Keeps the navigator's public copy count honest about what it means. A raw
/// shanten transition is not automatically a legal ron route: a discarded
/// tile type can still be drawn again, while a ready hand containing any own-
/// river wait is permanently furiten for ron. The exact win projection below
/// remains responsible for yaku, tsumo/ron legality, points, and wall timing.
fn semantic_ukeire_summary(
    observation: &Observation,
    action: &Action,
    evaluation: DiscardEvaluation,
    decision: &CpuDecisionContext,
) -> String {
    let Some(discard) = action.tile else {
        return format!(
            "{}向聴・構造上の1段階改善{}枚",
            evaluation.shanten, evaluation.ukeire
        );
    };
    let player = usize::from(observation.player_id);
    let mut hand = observation.hands[player].clone();
    remove_tile(&mut hand, discard);
    let profile = effective_tile_profile_with_visible_and_own_discards(
        &hand,
        evaluation.shanten,
        &decision.public.visible_counts,
        &observation
            .furiten_discards(player)
            .copied()
            .collect::<Vec<_>>(),
        (!observation.barrier_armed_players[player]).then_some(discard),
    );

    if evaluation.shanten == 0 {
        let mut future = observation.clone();
        remove_tile(&mut future.hands[player], discard);
        future.record_simulated_discard(player, u32::from(discard));
        return match tenpai_wait_profile(&future, &hand, decision, None) {
            Some(wait) if wait.permanent_furiten => format!(
                "0向聴・形の待ち{}枚（自河待ちを含む永久フリテンのためロン不可、合法ツモ待ち推定{:.1}枚）",
                profile.structural_copies, wait.tsumo_live_copies
            ),
            Some(wait) => format!(
                "0向聴・形の待ち{}枚（合法ロン待ち推定{:.1}枚／合法ツモ待ち推定{:.1}枚）",
                profile.structural_copies, wait.ron_public_copies, wait.tsumo_live_copies
            ),
            None => format!(
                "0向聴・形の待ち{}枚（純カラ・役なし等により、現状の合法なロン・ツモ経路は未確認）",
                profile.structural_copies
            ),
        };
    }

    if profile.reacquisition_copies > 0 {
        format!(
            "{}向聴・構造上の1段階改善{}枚（通常{}枚／捨て済み牌種の引き直し{}枚）",
            evaluation.shanten,
            profile.structural_copies,
            profile.clean_copies,
            profile.reacquisition_copies
        )
    } else {
        format!(
            "{}向聴・構造上の1段階改善{}枚",
            evaluation.shanten, profile.structural_copies
        )
    }
}

fn response_call_training_summary(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> String {
    let Some(evaluation) = response_call_outcome_evaluation(observation, action, persona, decision)
    else {
        return if action.action_type == ActionType::Pass {
            "見送り、今の手の形を残します".to_string()
        } else {
            "鳴いた後の速度・役・守備力を比較します".to_string()
        };
    };
    // These are local outcome estimates, not the promoted H095 action ranking.
    // Never announce the old staged chooser's preference as Level5's reason.
    let selected = if action.action_type == ActionType::Pass {
        "見送り"
    } else {
        "鳴き"
    };
    format!(
        "{selected}した場合の比較試算。和了率は鳴き{}%／見送り{}%、和了時約{}点／約{}点、放銃率{}%／{}%、着順上昇{}%／{}%。おすすめは、これらも含む半荘終了時の着順見込みで選びます",
        percent(evaluation.call.win()),
        percent(evaluation.pass.win()),
        (evaluation.call.conditional_win_value * 100.0).round() as i32,
        (evaluation.pass.conditional_win_value * 100.0).round() as i32,
        percent(evaluation.call.deal_in),
        percent(evaluation.pass.deal_in),
        percent(evaluation.call.placement_gain_by_win),
        percent(evaluation.pass.placement_gain_by_win),
    )
}

fn riichi_training_summary(evaluation: RiichiDecisionEvaluation) -> String {
    let deterrence = (evaluation.dama.deal_in + evaluation.dama.other_win
        - evaluation.riichi.deal_in
        - evaluation.riichi.other_win)
        .clamp(-1.0, 1.0);
    let ura_detail = if evaluation.riichi.conditional_any_ura_probability > 0.0 {
        format!(
            "、裏ドラあり{}%（点数上昇{}%、乗っても点数不変{}%）",
            percent(evaluation.riichi.conditional_any_ura_probability),
            percent(evaluation.riichi.conditional_ura_score_increase_probability),
            percent(
                evaluation
                    .riichi
                    .conditional_ura_no_point_change_probability
            )
        )
    } else {
        String::new()
    };
    format!(
        "リーチとダマの比較試算：和了率 リーチ{}%／ダマ{}%{}、和了による着順上昇{}%、相手和了抑制{:+.1}%、1000点供託・宣言後の打牌制限を含みます",
        percent(evaluation.riichi.win()),
        percent(evaluation.dama.win()),
        ura_detail,
        percent(evaluation.riichi.placement_gain_by_win),
        deterrence * 100.0
    )
}

fn compare_discard_evaluations(
    observation: &Observation,
    left: &Action,
    left_eval: DiscardEvaluation,
    right: &Action,
    right_eval: DiscardEvaluation,
    allow_bad_wait_rebuild: bool,
) -> Ordering {
    compare_discard_evaluations_with_dead_wait_policy(
        observation,
        left,
        left_eval,
        right,
        right_eval,
        allow_bad_wait_rebuild,
        dead_wait_progress_policy_enabled(),
    )
}

fn compare_discard_evaluations_with_dead_wait_policy(
    observation: &Observation,
    left: &Action,
    left_eval: DiscardEvaluation,
    right: &Action,
    right_eval: DiscardEvaluation,
    allow_bad_wait_rebuild: bool,
    dead_wait_progress_enabled: bool,
) -> Ordering {
    let requires_defense = requires_defensive_comparison(observation);
    let left_progress_shanten = public_progress_shanten_for_phase(
        left_eval.shanten,
        left_eval.ukeire,
        observation.tiles_remaining,
        dead_wait_progress_enabled,
    );
    let right_progress_shanten = public_progress_shanten_for_phase(
        right_eval.shanten,
        right_eval.ukeire,
        observation.tiles_remaining,
        dead_wait_progress_enabled,
    );
    if !requires_defense
        && !allow_bad_wait_rebuild
        && left_progress_shanten != right_progress_shanten
    {
        // Without a declared/open threat, do not trade away an entire step of
        // *live* hand progress for a small dora or shape preference. A
        // publicly exhausted route is one effective step farther away and
        // must not win this ordinal gate merely because raw shanten is lower.
        return right_progress_shanten.cmp(&left_progress_shanten);
    }
    if !requires_defense && left_progress_shanten == right_progress_shanten {
        let ukeire_gap = (left_eval.ukeire - right_eval.ukeire).abs();
        let threshold = if left_progress_shanten >= 2 { 6 } else { 8 };
        let value_gap = (left_eval.value - right_eval.value).abs();
        if left_progress_shanten >= 1 && ukeire_gap >= threshold && value_gap <= 22.0 {
            return left_eval.ukeire.cmp(&right_eval.ukeire);
        }
        let utility_gap = (left_eval.utility - right_eval.utility).abs();
        let inferred_gap = (left_eval.inferred_ukeire - right_eval.inferred_ukeire).abs();
        if left_eval.ukeire == right_eval.ukeire
            && utility_gap <= inferred_ukeire_utility_tolerance()
            && inferred_gap >= inferred_ukeire_minimum_gap()
        {
            return left_eval
                .inferred_ukeire
                .total_cmp(&right_eval.inferred_ukeire);
        }
    }
    left_eval
        .utility
        .partial_cmp(&right_eval.utility)
        .unwrap_or(Ordering::Equal)
        .then_with(|| {
            discard_tie_priority(observation, left).cmp(&discard_tie_priority(observation, right))
        })
        .then_with(|| {
            right
                .tile
                .unwrap_or(u8::MAX)
                .cmp(&left.tile.unwrap_or(u8::MAX))
        })
}

fn inferred_ukeire_utility_tolerance() -> f64 {
    0.05
}

fn inferred_ukeire_minimum_gap() -> f64 {
    0.25
}

fn apply_two_step_progress_adjustment(
    observation: &Observation,
    evaluated: &mut [(&Action, DiscardEvaluation)],
) {
    let weight = two_step_progress_weight();
    if weight <= 0.0 || requires_defensive_comparison(observation) || evaluated.is_empty() {
        return;
    }
    let best_shanten = evaluated
        .iter()
        .map(|(_, evaluation)| evaluation.shanten)
        .min()
        .unwrap_or(99);
    if !(1..=3).contains(&best_shanten) {
        return;
    }
    let best_utility = evaluated
        .iter()
        .filter(|(_, evaluation)| evaluation.shanten == best_shanten)
        .map(|(_, evaluation)| evaluation.utility)
        .fold(f64::NEG_INFINITY, f64::max);

    for (action, evaluation) in evaluated {
        if evaluation.shanten == best_shanten && evaluation.utility >= best_utility - 4.0 {
            evaluation.utility += two_step_progress_probability(
                observation,
                action,
                evaluation.shanten,
                evaluation.ukeire,
            ) * weight;
        }
    }
}

fn two_step_progress_weight() -> f64 {
    20.0
}

fn two_step_progress_probability(
    observation: &Observation,
    action: &Action,
    shanten: i32,
    current_ukeire: i32,
) -> f64 {
    let Some(discard) = action.tile else {
        return 0.0;
    };
    let player = observation.player_id as usize;
    let mut hand = observation.hands[player].clone();
    remove_tile(&mut hand, discard);
    let visible = visible_counts(observation);
    let unseen = visible
        .iter()
        .map(|&count| 4usize.saturating_sub(usize::from(count)))
        .sum::<usize>();
    if unseen < 2 || current_ukeire <= 0 {
        return 0.0;
    }
    let average_next = average_next_ukeire(&hand, shanten, &visible);
    if average_next <= 0.0 {
        return 0.0;
    }
    let first_rate = (f64::from(current_ukeire) / unseen as f64).clamp(0.0, 1.0);
    let second_rate = (average_next / (unseen - 1) as f64).clamp(0.0, 1.0);
    let own_draws = usize::from(observation.tiles_remaining.div_ceil(4)).clamp(2, 18);

    // Probability of completing two ordered progress events within the remaining
    // own draws. The small state transition avoids a search tree and naturally
    // makes speed less valuable as the wall gets short.
    let mut before_first = 1.0;
    let mut before_second = 0.0;
    let mut completed = 0.0;
    for _ in 0..own_draws {
        completed += before_second * second_rate;
        before_second = before_second * (1.0 - second_rate) + before_first * first_rate;
        before_first *= 1.0 - first_rate;
    }
    completed.clamp(0.0, 1.0)
}

fn average_next_ukeire(hand: &[u32], shanten: i32, visible: &[u8; 34]) -> f64 {
    let mut weighted = 0i32;
    let mut improving_tiles = 0i32;
    for draw_type in 0..34u8 {
        let remaining = 4 - i32::from(visible[draw_type as usize]);
        if remaining <= 0 {
            continue;
        }
        let mut after_draw = hand.to_vec();
        after_draw.push(u32::from(draw_type) * 4);
        let improved_shanten = calculate_shanten(&after_draw);
        if improved_shanten >= shanten {
            continue;
        }
        let mut visible_after_draw = *visible;
        visible_after_draw[draw_type as usize] += 1;
        let mut discarded_types = [false; 34];
        let mut best_next = 0;
        for index in 0..after_draw.len() {
            let discard_type = (after_draw[index] / 4) as usize;
            if discarded_types[discard_type] {
                continue;
            }
            discarded_types[discard_type] = true;
            let mut next_hand = after_draw.clone();
            next_hand.remove(index);
            let next_shanten = calculate_shanten(&next_hand);
            if next_shanten != improved_shanten {
                continue;
            }
            best_next = best_next.max(
                effective_tile_metrics_with_visible(&next_hand, next_shanten, &visible_after_draw)
                    .0,
            );
        }
        weighted += remaining * best_next;
        improving_tiles += remaining;
    }
    if improving_tiles == 0 {
        0.0
    } else {
        f64::from(weighted) / f64::from(improving_tiles)
    }
}

/// Removes the tile-ID bias from otherwise identical early-hand evaluations.
/// A lone non-value honor has less future connectivity than a suited tile, while
/// a value honor still deserves to be held for a possible yaku. This is only a
/// final tie-break: shanten, ukeire, value, and defensive utility remain primary.
fn discard_tie_priority(observation: &Observation, action: &Action) -> u8 {
    let Some(tile_type) = action.tile.map(|tile| tile / 4) else {
        return 0;
    };
    let player = usize::from(observation.player_id);
    let copies = observation.hands[player]
        .iter()
        .filter(|&&tile| tile / 4 == u32::from(tile_type))
        .count();
    let shape_priority = if tile_type < 27 {
        1
    } else if copies == 1 && !is_value_honor_for(observation, player, tile_type) {
        2
    } else {
        0
    };
    shape_priority * 2 + benchmark_discard_signal_tie_priority(observation, action, copies)
}

fn benchmark_discard_signal_tie_priority(
    _observation: &Observation,
    _action: &Action,
    _copies: usize,
) -> u8 {
    0
}

fn requires_defensive_comparison(observation: &Observation) -> bool {
    has_immediate_threat(observation)
        || observation
            .discards
            .iter()
            .enumerate()
            .any(|(player, river)| player != observation.player_id as usize && river.len() >= 12)
}

fn evaluate_discard(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> DiscardEvaluation {
    let Some(tile) = action.tile else {
        return DiscardEvaluation {
            utility: f64::NEG_INFINITY,
            shanten: 99,
            ukeire: 0,
            effective_types: 0,
            inferred_ukeire: 0.0,
            value_access: 0.0,
            dora_access: 0.0,
            speed: 0.0,
            value: 0.0,
            danger: 100.0,
            safety_reserve: 0.0,
            agari_ease: None,
        };
    };
    let mut hand = observation.hands[observation.player_id as usize].clone();
    remove_tile(&mut hand, tile);
    let shanten = calculate_shanten(&hand);
    let (ukeire, effective_types) =
        effective_tile_metrics_with_visible(&hand, shanten, &decision.public.visible_counts);
    // Structural shanten alone cannot distinguish a live route from an
    // impossible one. In the H123 candidate, a publicly dead ready shape is
    // compared as one effective step farther away; raw shanten remains in the
    // snapshot so the navigator can still say "0向聴・純カラ" exactly.
    let progress_shanten = public_progress_shanten(shanten, ukeire, observation.tiles_remaining);
    let speed = speed_score(&hand, progress_shanten, ukeire);
    let value = decision_value_score(observation, &hand, progress_shanten, decision);
    let danger = discard_danger(observation, tile / 4, decision);
    let safety_reserve = safety_reserve_score(observation, &hand, &decision.public.visible_counts);
    let risk_cost = discard_risk_cost(observation, tile, decision);
    let risk_scale = push_fold_risk_scale(observation, progress_shanten, value);
    let weights = discard_axis_weights(observation, persona, progress_shanten, value, decision);
    let offensive = offensive_projection(observation, &hand, shanten, decision);
    let agari_ease = placement_aware_agari_ease_selection_enabled()
        .then(|| agari_ease_after_discard(observation, action, shanten, decision))
        .flatten();
    let shanten_discipline = -f64::from(progress_shanten.max(0)) * 14.0;
    let value_coefficient = match progress_shanten {
        value if value <= 1 => 0.62,
        2 => 0.52,
        _ => 0.42,
    };
    let utility = (speed + shanten_discipline) * weights.speed
        + value * value_coefficient * weights.value
        - risk_cost * risk_scale * weights.safety
        + safety_reserve * 0.08 * weights.safety
        + lone_non_value_honor_discard_bonus(observation, tile / 4)
        + isolated_terminal_discard_bonus(observation, tile / 4);

    DiscardEvaluation {
        utility,
        shanten,
        ukeire,
        effective_types,
        inferred_ukeire: offensive.decision_ukeire(),
        value_access: offensive.value_access,
        dora_access: offensive.dora_access,
        speed,
        value,
        danger,
        safety_reserve,
        agari_ease,
    }
}

fn agari_ease_after_discard(
    observation: &Observation,
    action: &Action,
    shanten: i32,
    decision: &CpuDecisionContext,
) -> Option<AgariEaseProjection> {
    let tile = action.tile?;
    let player = observation.player_id as usize;
    let mut projected = observation.clone();
    remove_tile(&mut projected.hands[player], tile);
    projected.record_simulated_discard(player, u32::from(tile));
    let hand = projected.hands[player].clone();
    agari_ease_projection(&projected, &hand, shanten, decision)
}

/// Enumerates the next physical draw and the discard that follows it.  The
/// resulting two-draw probability counts both direct shanten progress and a
/// same-shanten reshaping draw whose new live ukeire succeeds on the following
/// draw.  Thus retaining an isolated middle tile is valuable only when its
/// actual remaining neighbours create more reachable continuations.
fn shape_transition_after_discard(
    observation: &Observation,
    action: &Action,
    shanten: i32,
    decision: &CpuDecisionContext,
) -> ShapeTransitionProjection {
    let Some(discard) = action.tile else {
        return ShapeTransitionProjection::default();
    };
    if !(1..=3).contains(&shanten) || observation.tiles_remaining < 2 {
        return ShapeTransitionProjection::default();
    }

    // Distinguish a retained red five from a normal five, but collapse the
    // four interchangeable physical copies of every other tile type.
    let variant = (discard / 4) * 2 + u8::from(is_red_five(u32::from(discard)));
    let cache_key = (variant, shanten);
    if let Some(cached) = decision
        .shape_transition_cache
        .borrow()
        .get(&cache_key)
        .copied()
    {
        return cached;
    }

    let player = observation.player_id as usize;
    let mut hand = observation.hands[player].clone();
    remove_tile(&mut hand, discard);
    let current_live_ukeire = inferred_effective_live_copies(&hand, shanten, decision, None);
    let live_by_type = std::array::from_fn::<_, 34, _>(|tile_type| {
        decision.attack_live_copies(tile_type).max(0.0)
    });
    let live_total = live_by_type.iter().sum::<f64>();
    let value_honor_material = value_honor_material_projection(observation, &hand, decision);
    let mut projection = ShapeTransitionProjection {
        value_honor_material_probability: value_honor_material.any_probability,
        expected_value_honor_material_types: value_honor_material.expected_types,
        ..ShapeTransitionProjection::default()
    };
    if live_total <= 1.0e-9 {
        return projection;
    }

    let mut future_ease_mass = 0.0;
    let mut productive_draw_probabilities = Vec::with_capacity(34);
    let mut next_ukeire_distribution = Vec::with_capacity(34);
    let mut following_progress_distribution = Vec::with_capacity(34);
    for (draw_type, &live) in live_by_type.iter().enumerate() {
        if live <= 0.01 {
            continue;
        }
        let draw_probability = live / live_total;
        let mut after_draw = hand.clone();
        after_draw.push(u32::from(representative_non_red_tile(draw_type as u8)));
        let mut seen_discard_variants = [false; 68];
        let mut best: Option<ShapeDrawContinuation> = None;
        for index in 0..after_draw.len() {
            let discard_type = (after_draw[index] / 4) as usize;
            let variant = discard_type * 2 + usize::from(is_red_five(after_draw[index]));
            if seen_discard_variants[variant] {
                continue;
            }
            seen_discard_variants[variant] = true;
            let mut next_hand = after_draw.clone();
            let discarded = next_hand.remove(index) as u8;
            let next_shanten = calculate_shanten(&next_hand);
            if next_shanten > shanten {
                continue;
            }
            let next_ukeire =
                inferred_effective_live_copies(&next_hand, next_shanten, decision, Some(draw_type));
            let next_wall = (live_total - 1.0).max(1.0);
            let progress_by_following_draw = if next_shanten < shanten {
                1.0
            } else {
                (next_ukeire / next_wall).clamp(0.0, 1.0)
            };
            let agari_ease = if next_shanten <= 1 {
                let mut future = observation.clone();
                future.hands[player] = next_hand.clone();
                future.record_simulated_discard(player, u32::from(discarded));
                future.tiles_remaining = future.tiles_remaining.saturating_sub(4);
                let future_decision =
                    CpuDecisionContext::new(&future, OpponentProfiles::product_defaults());
                agari_ease_projection(&future, &next_hand, next_shanten, &future_decision)
            } else {
                None
            };
            let candidate = ShapeDrawContinuation {
                hand: next_hand,
                discarded,
                shanten: next_shanten,
                inferred_ukeire: next_ukeire,
                progress_by_following_draw,
                agari_ease,
            };
            let replace = best.as_ref().is_none_or(|current| {
                shape_continuation_order(&candidate, current) == Ordering::Greater
            });
            if replace {
                best = Some(candidate);
            }
        }
        let Some(best) = best else {
            continue;
        };
        next_ukeire_distribution.push((best.inferred_ukeire, draw_probability));
        following_progress_distribution.push((best.progress_by_following_draw, draw_probability));
        projection.progress_within_two_draws += draw_probability * best.progress_by_following_draw;
        projection.expected_next_ukeire += draw_probability * best.inferred_ukeire;
        if best.shanten < shanten {
            projection.progress_within_one_draw += draw_probability;
            projection.productive_draw_probability += draw_probability;
            productive_draw_probabilities.push(draw_probability);
        } else if best.inferred_ukeire > current_live_ukeire + 0.25 {
            projection.same_shanten_upgrade_probability += draw_probability;
            projection.productive_draw_probability += draw_probability;
            productive_draw_probabilities.push(draw_probability);
        }
        if let Some(ease) = best.agari_ease {
            future_ease_mass += draw_probability;
            projection.future_win_by_wall += draw_probability * ease.win_by_wall;
            projection.future_conditional_value += draw_probability * ease.conditional_value;
        }
    }
    if future_ease_mass > 1.0e-9 {
        projection.future_conditional_value /= future_ease_mass;
    }
    if projection.productive_draw_probability > 1.0e-12 {
        let entropy = productive_draw_probabilities
            .iter()
            .map(|probability| probability / projection.productive_draw_probability)
            .filter(|probability| *probability > 1.0e-15)
            .map(|probability| -probability * probability.ln())
            .sum::<f64>();
        projection.productive_draw_effective_types = entropy.exp();
    }
    projection.lower_quartile_next_ukeire = weighted_quantile(&mut next_ukeire_distribution, 0.25);
    projection.lower_quartile_following_progress =
        weighted_quantile(&mut following_progress_distribution, 0.25);
    projection.call_progress_before_next_draw =
        calibrated_call_progress_probability(observation, &hand, shanten, decision);
    decision
        .shape_transition_cache
        .borrow_mut()
        .insert(cache_key, projection);
    projection
}

/// Deterministic weighted quantile for the at-most-34 physical next-draw
/// branches. Values are sorted, while the live-copy probabilities remain the
/// empirical weights; interpolation would invent a branch that cannot occur.
fn weighted_quantile(distribution: &mut [(f64, f64)], quantile: f64) -> f64 {
    distribution.sort_by(|left, right| left.0.total_cmp(&right.0));
    let total = distribution.iter().map(|(_, weight)| *weight).sum::<f64>();
    if total <= 1.0e-15 {
        return 0.0;
    }
    let target = quantile.clamp(0.0, 1.0) * total;
    let mut cumulative = 0.0;
    for &(value, weight) in distribution.iter() {
        cumulative += weight.max(0.0);
        if cumulative + 1.0e-15 >= target {
            return value;
        }
    }
    distribution.last().map_or(0.0, |(value, _)| *value)
}

/// Public/inferred probability of retaining enough value-honor material to
/// form a pair.  This intentionally stops before modelling a pon, yaku, or
/// agari: those outcomes belong to the call-aware completion projection.  Its
/// purpose is to keep a no-call rollout from treating a discarded singleton
/// yakuhai as a free shape upgrade.
fn value_honor_material_projection(
    observation: &Observation,
    hand: &[u32],
    decision: &CpuDecisionContext,
) -> ValueHonorMaterialProjection {
    let player = usize::from(observation.player_id);
    let mut counts = [0u8; 34];
    for &tile in hand {
        let tile_type = usize::try_from(tile / 4).unwrap_or(34);
        if tile_type < 34 {
            counts[tile_type] = counts[tile_type].saturating_add(1);
        }
    }

    let mut completed_types = [false; 34];
    for meld in &observation.melds[player] {
        let Some(first) = meld.tiles.first() else {
            continue;
        };
        let tile_type = first / 4;
        if is_value_honor_for(observation, player, tile_type)
            && meld
                .tiles
                .iter()
                .filter(|tile| *tile / 4 == tile_type)
                .count()
                >= 3
        {
            completed_types[usize::from(tile_type)] = true;
        }
    }
    for tile_type in 27..34u8 {
        if is_value_honor_for(observation, player, tile_type) && counts[usize::from(tile_type)] >= 2
        {
            completed_types[usize::from(tile_type)] = true;
        }
    }
    let completed_count = completed_types.iter().filter(|&&complete| complete).count() as f64;

    let singleton_live_copies = (27..34u8)
        .filter(|&tile_type| {
            is_value_honor_for(observation, player, tile_type)
                && !completed_types[usize::from(tile_type)]
                && counts[usize::from(tile_type)] == 1
        })
        .map(|tile_type| decision.attack_live_copies(usize::from(tile_type)).max(0.0))
        .filter(|live| *live > 1.0e-12)
        .collect::<Vec<_>>();

    let draws = usize::from(observation.tiles_remaining.div_ceil(4).min(4));
    let live_total = (0..34)
        .map(|tile_type| decision.attack_live_copies(tile_type))
        .sum::<f64>();
    if draws == 0 || live_total <= 1.0e-12 {
        return ValueHonorMaterialProjection {
            any_probability: f64::from(completed_count > 0.0),
            expected_types: completed_count,
        };
    }

    let target_live_copies = singleton_live_copies.iter().sum::<f64>();
    let any_probability = if completed_count > 0.0 {
        1.0
    } else {
        draw_hit_probability(target_live_copies, live_total, draws)
    };
    let expected_types = completed_count
        + singleton_live_copies
            .iter()
            .map(|&live| draw_hit_probability(live, live_total, draws))
            .sum::<f64>();
    ValueHonorMaterialProjection {
        any_probability,
        expected_types,
    }
}

fn draw_hit_probability(target_live_copies: f64, live_total: f64, draws: usize) -> f64 {
    if target_live_copies <= 1.0e-12 || live_total <= 1.0e-12 || draws == 0 {
        return 0.0;
    }
    let mut no_target = 1.0;
    for draw_index in 0..draws {
        let remaining_total = (live_total - draw_index as f64).max(target_live_copies);
        no_target *= ((remaining_total - target_live_copies) / remaining_total).clamp(0.0, 1.0);
    }
    (1.0 - no_target).clamp(0.0, 1.0)
}

fn shape_continuation_order(
    left: &ShapeDrawContinuation,
    right: &ShapeDrawContinuation,
) -> Ordering {
    left.progress_by_following_draw
        .total_cmp(&right.progress_by_following_draw)
        .then_with(|| {
            left.agari_ease
                .map(|ease| ease.win_by_wall)
                .unwrap_or(0.0)
                .total_cmp(&right.agari_ease.map(|ease| ease.win_by_wall).unwrap_or(0.0))
        })
        .then_with(|| {
            left.agari_ease
                .map(|ease| ease.expected_value)
                .unwrap_or(0.0)
                .total_cmp(
                    &right
                        .agari_ease
                        .map(|ease| ease.expected_value)
                        .unwrap_or(0.0),
                )
        })
        .then_with(|| left.inferred_ukeire.total_cmp(&right.inferred_ukeire))
        .then_with(|| right.shanten.cmp(&left.shanten))
        .then_with(|| right.discarded.cmp(&left.discarded))
        .then_with(|| right.hand.len().cmp(&left.hand.len()))
}

fn inferred_effective_live_copies(
    hand: &[u32],
    current_shanten: i32,
    decision: &CpuDecisionContext,
    hypothetical_draw_type: Option<usize>,
) -> f64 {
    if current_shanten < 0 {
        return 0.0;
    }
    (0..34usize)
        .filter_map(|tile_type| {
            let consumed = if hypothetical_draw_type == Some(tile_type) {
                1.0
            } else {
                0.0
            };
            let live = (decision.attack_live_copies(tile_type) - consumed).max(0.0);
            if live <= 0.01 {
                return None;
            }
            let mut candidate = hand.to_vec();
            candidate.push(u32::from(representative_non_red_tile(tile_type as u8)));
            (calculate_shanten(&candidate) < current_shanten).then_some(live)
        })
        .sum()
}

/// Per-hidden-copy probability that a tile type appears in the relevant
/// opponent discard window.  These maximum-likelihood rates were frozen from
/// 44 wall seeds / 264 hanchan / 151,649 actor cycles of the corrected D020
/// baseline.  Rows are own discard 1-4, 5-8, 9-12, and 13+; columns are ranks
/// 1-9 plus honors.  `any` is used for pon, `upstream` for chi.
const CALL_ANY_OPPONENT_PER_COPY: [[f64; 10]; 4] = [
    [
        0.040389, 0.019759, 0.010254, 0.010134, 0.007932, 0.008619, 0.010242, 0.018167, 0.038157,
        0.066362,
    ],
    [
        0.044896, 0.033415, 0.022335, 0.019144, 0.016119, 0.018961, 0.022395, 0.031575, 0.042302,
        0.049381,
    ],
    [
        0.053689, 0.036425, 0.025173, 0.021642, 0.018132, 0.020774, 0.024848, 0.033740, 0.051043,
        0.058008,
    ],
    [
        0.065582, 0.042684, 0.030054, 0.024856, 0.018610, 0.024468, 0.029880, 0.042350, 0.062736,
        0.079475,
    ],
];

const CALL_UPSTREAM_PER_COPY: [[f64; 10]; 4] = [
    [
        0.013596, 0.007055, 0.003726, 0.003725, 0.002850, 0.003084, 0.003802, 0.006644, 0.013079,
        0.022424,
    ],
    [
        0.015193, 0.011412, 0.007698, 0.006497, 0.005574, 0.006440, 0.007701, 0.010725, 0.014319,
        0.016225,
    ],
    [
        0.017940, 0.011929, 0.008427, 0.007230, 0.006266, 0.007042, 0.008326, 0.011351, 0.016608,
        0.019037,
    ],
    [
        0.020474, 0.013803, 0.009646, 0.008182, 0.006032, 0.007946, 0.009647, 0.013686, 0.019601,
        0.024931,
    ],
];

fn calibrated_call_progress_probability(
    observation: &Observation,
    hand: &[u32],
    current_shanten: i32,
    decision: &CpuDecisionContext,
) -> f64 {
    let player = observation.player_id as usize;
    let phase = match observation.discards[player].len() {
        0..=3 => 0,
        4..=7 => 1,
        8..=11 => 2,
        _ => 3,
    };
    let mut no_progress = 1.0;
    for tile_type in 0..34u8 {
        let remaining = decision.public.public_remaining(usize::from(tile_type));
        if remaining <= 0.01 {
            continue;
        }
        let pon = beneficial_pon_transition(observation, hand, tile_type, current_shanten);
        let chi = beneficial_chi_transition(observation, hand, tile_type, current_shanten);
        if !pon && !chi {
            continue;
        }
        let category = if tile_type < 27 {
            usize::from(tile_type % 9)
        } else {
            9
        };
        let per_copy = if pon {
            CALL_ANY_OPPONENT_PER_COPY[phase][category]
        } else {
            CALL_UPSTREAM_PER_COPY[phase][category]
        };
        let opportunity = 1.0 - (1.0 - per_copy).powf(remaining);
        no_progress *= 1.0 - opportunity.clamp(0.0, 1.0);
    }
    (1.0 - no_progress).clamp(0.0, 1.0)
}

fn beneficial_pon_transition(
    observation: &Observation,
    hand: &[u32],
    tile_type: u8,
    current_shanten: i32,
) -> bool {
    let consumed = hand
        .iter()
        .filter(|&&tile| tile / 4 == u32::from(tile_type))
        .take(2)
        .map(|&tile| tile as u8)
        .collect::<Vec<_>>();
    if consumed.len() != 2 {
        return false;
    }
    let action = Action::new(
        ActionType::Pon,
        Some(representative_non_red_tile(tile_type)),
        consumed,
        Some((observation.player_id + 3) % 4),
    );
    beneficial_call_transition(observation, hand, &action, current_shanten)
}

fn beneficial_chi_transition(
    observation: &Observation,
    hand: &[u32],
    tile_type: u8,
    current_shanten: i32,
) -> bool {
    if tile_type >= 27 {
        return false;
    }
    let suit_start = tile_type / 9 * 9;
    let rank = tile_type % 9;
    let first_start = rank.saturating_sub(2);
    let last_start = rank.min(6);
    for start_rank in first_start..=last_start {
        let sequence = [
            suit_start + start_rank,
            suit_start + start_rank + 1,
            suit_start + start_rank + 2,
        ];
        if !sequence.contains(&tile_type) {
            continue;
        }
        let mut consumed = Vec::new();
        for needed in sequence.into_iter().filter(|&kind| kind != tile_type) {
            let Some(&tile) = hand.iter().find(|&&tile| tile / 4 == u32::from(needed)) else {
                consumed.clear();
                break;
            };
            consumed.push(tile as u8);
        }
        if consumed.len() != 2 {
            continue;
        }
        let action = Action::new(
            ActionType::Chi,
            Some(representative_non_red_tile(tile_type)),
            consumed,
            Some((observation.player_id + 3) % 4),
        );
        if beneficial_call_transition(observation, hand, &action, current_shanten) {
            return true;
        }
    }
    false
}

fn beneficial_call_transition(
    observation: &Observation,
    hand: &[u32],
    action: &Action,
    current_shanten: i32,
) -> bool {
    if call_yaku_path_penalty(observation, action) >= 1_000.0 {
        return false;
    }
    let mut after_call = hand.to_vec();
    for &consumed in &action.consume_tiles {
        remove_tile(&mut after_call, consumed);
    }
    let forbidden = forbidden_discard_types_after_call(action);
    let mut seen = [false; 68];
    after_call.iter().enumerate().any(|(index, &discarded)| {
        let tile_type = (discarded / 4) as usize;
        if forbidden.contains(&(tile_type as u8)) {
            return false;
        }
        let variant = tile_type * 2 + usize::from(is_red_five(discarded));
        if seen[variant] {
            return false;
        }
        seen[variant] = true;
        let mut next = after_call.clone();
        next.remove(index);
        calculate_shanten(&next) < current_shanten
    })
}

/// Deterministic low-discrepancy rollout of the entire remaining hand.  Hidden
/// walls are sampled from the public-state belief, while ron/other-win/draw
/// hazards are integrated as probability mass instead of sampled.  This gives
/// every candidate common random numbers and keeps the six terminal outcomes
/// normalized even with a modest rollout count.
fn full_completion_after_discard(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    include_calls: bool,
) -> FullCompletionProjection {
    let Some(discard) = action.tile else {
        return FullCompletionProjection::default();
    };
    let rollouts = full_completion_rollout_count(decision);
    let variant = (discard / 4) * 2 + u8::from(is_red_five(u32::from(discard)));
    let cache_key = (variant, include_calls, rollouts);
    if let Some(cached) = decision
        .full_completion_discard_cache
        .borrow()
        .get(&cache_key)
        .copied()
    {
        return cached;
    }
    let projection = full_completion_after_discard_with_commitment(
        observation,
        action,
        decision,
        include_calls,
        rollouts,
        InitialTenpaiCommitment::Automatic,
    );
    decision
        .full_completion_discard_cache
        .borrow_mut()
        .insert(cache_key, projection);
    projection
}

fn full_completion_rollout_count(decision: &CpuDecisionContext) -> usize {
    decision.capabilities.full_completion_rollouts
}

fn full_completion_max_initial_shanten() -> i32 {
    4
}

fn full_completion_after_discard_with_commitment(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    include_calls: bool,
    rollouts: usize,
    initial_commitment: InitialTenpaiCommitment,
) -> FullCompletionProjection {
    full_completion_after_discard_with_commitment_and_sample_offset(
        observation,
        action,
        decision,
        include_calls,
        rollouts,
        initial_commitment,
        0,
    )
}

#[allow(clippy::too_many_arguments)]
fn full_completion_after_discard_with_commitment_and_sample_offset(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    include_calls: bool,
    rollouts: usize,
    initial_commitment: InitialTenpaiCommitment,
    sample_offset: usize,
) -> FullCompletionProjection {
    full_completion_after_discard_with_commitment_and_sample_offset_and_risk(
        observation,
        action,
        decision,
        include_calls,
        rollouts,
        initial_commitment,
        sample_offset,
        TerminalRiskAllocation::Current,
    )
}

#[allow(clippy::too_many_arguments)]
fn full_completion_after_discard_with_commitment_and_sample_offset_and_risk(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    include_calls: bool,
    rollouts: usize,
    initial_commitment: InitialTenpaiCommitment,
    sample_offset: usize,
    risk_allocation: TerminalRiskAllocation,
) -> FullCompletionProjection {
    full_completion_after_discard_with_commitment_and_sample_offset_and_risk_and_max_initial_shanten(
        observation,
        action,
        decision,
        include_calls,
        rollouts,
        initial_commitment,
        sample_offset,
        risk_allocation,
        full_completion_max_initial_shanten(),
    )
}

/// Evaluates one explicitly selected far-hand afterstate without broadening
/// the product rollout domain for every legal discard. The ordinary Level 5
/// evaluator stops at four shanten for latency; a root resolver may use this
/// entry point to compare an otherwise out-of-domain five-shanten action with
/// a normalized alternative on the same terminal outcomes and random samples.
#[allow(clippy::too_many_arguments)]
fn full_completion_after_discard_with_commitment_and_sample_offset_and_max_initial_shanten(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    include_calls: bool,
    rollouts: usize,
    initial_commitment: InitialTenpaiCommitment,
    sample_offset: usize,
    maximum_initial_shanten: i32,
) -> FullCompletionProjection {
    full_completion_after_discard_with_commitment_and_sample_offset_and_risk_and_max_initial_shanten(
        observation,
        action,
        decision,
        include_calls,
        rollouts,
        initial_commitment,
        sample_offset,
        TerminalRiskAllocation::Current,
        maximum_initial_shanten,
    )
}

#[allow(clippy::too_many_arguments)]
fn full_completion_after_discard_with_commitment_and_sample_offset_and_risk_and_max_initial_shanten(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    include_calls: bool,
    rollouts: usize,
    initial_commitment: InitialTenpaiCommitment,
    sample_offset: usize,
    risk_allocation: TerminalRiskAllocation,
    maximum_initial_shanten: i32,
) -> FullCompletionProjection {
    let Some(discard) = action.tile else {
        return FullCompletionProjection::default();
    };
    let player = observation.player_id as usize;
    let mut initial_hand = observation.hands[player].clone();
    remove_tile(&mut initial_hand, discard);
    // The rollout starts after the candidate discard, not at the pre-action
    // observation. Keeping the old observation here made turn calibration one
    // discard late at every 4/8/12-discard boundary and omitted the candidate
    // from future public-state checks. The private hand and public river are
    // updated together so visible tile counts remain physically unchanged.
    let mut post_discard_observation = observation.clone();
    if full_completion_post_discard_state_enabled() {
        post_discard_observation.hands[player] = initial_hand.clone();
        post_discard_observation.record_simulated_discard(player, u32::from(discard));
    }
    let rollout_observation = if full_completion_post_discard_state_enabled() {
        &post_discard_observation
    } else {
        observation
    };
    full_completion_from_initial_state(
        rollout_observation,
        decision,
        initial_hand,
        rollout_observation.melds[player].clone(),
        discard / 4,
        (!observation.barrier_armed_players[player]).then_some(discard / 4),
        include_calls,
        rollouts,
        initial_commitment,
        !observation.barrier_armed_players[player],
        1.0,
        sample_offset,
        risk_allocation,
        maximum_initial_shanten,
    )
}

/// Runs the terminal distribution from an already-resolved public action.
/// This common entry point is also used by the pass branch: a pass keeps the
/// closed hand and public river unchanged, and unlike a fresh discard cannot
/// deal in before the player's next draw/discard decision.
#[allow(clippy::too_many_arguments)]
fn full_completion_from_initial_state(
    rollout_observation: &Observation,
    decision: &CpuDecisionContext,
    initial_hand: Vec<u32>,
    initial_melds: Vec<Meld>,
    initial_discard_type: u8,
    initial_furiten_type: Option<u8>,
    include_calls: bool,
    rollouts: usize,
    initial_commitment: InitialTenpaiCommitment,
    first_cycle_can_deal_in: bool,
    first_cycle_opponent_fraction: f64,
    sample_offset: usize,
    risk_allocation: TerminalRiskAllocation,
    maximum_initial_shanten: i32,
) -> FullCompletionProjection {
    let observation = rollout_observation;
    let player = observation.player_id as usize;
    let initial_shanten = calculate_shanten(&initial_hand);
    if !(-1..=maximum_initial_shanten).contains(&initial_shanten) || rollouts == 0 {
        return FullCompletionProjection::default();
    }
    let coherent_forecast = shape_graph::coherent_forecast(decision);
    let cycles = if coherent_forecast {
        usize::from(observation.tiles_remaining / 4).max(1)
    } else {
        usize::from(observation.tiles_remaining.div_ceil(4)).clamp(1, 18)
    };
    let sample_mass = 1.0 / rollouts as f64;
    let mut result = FullCompletionProjection::default();
    let mut win_value_mass = 0.0;
    let mut ron_value_mass = 0.0;
    let mut tsumo_value_mass = 0.0;
    let mut tenpai_cycle_mass = 0.0;
    let counters_before = *decision.abstract_counters.borrow();
    for sample in 0..rollouts {
        let normal_draws =
            shape_graph::forecast_draws(decision, sample.saturating_add(sample_offset));
        let mut future_riichi_paid = false;
        let mut folding = false;
        let closed = rollout_observation.melds[player]
            .iter()
            .all(|meld| !meld.opened);
        let mut state = FullCompletionRolloutState {
            hand: initial_hand.clone(),
            melds: initial_melds.clone(),
            shanten: initial_shanten,
            future_seen: [0; 34],
            future_furiten: [false; 34],
            barrier_pending: observation.barrier_armed_players[player],
            current_discard_type: initial_discard_type,
            reached_tenpai: initial_shanten == 0,
            assumed_riichi: observation.riichi_declared[player]
                || match initial_commitment {
                    InitialTenpaiCommitment::Automatic => {
                        closed && initial_shanten == 0 && !decision.abstract_mode.commitment
                    }
                    InitialTenpaiCommitment::Dama => false,
                    InitialTenpaiCommitment::Riichi | InitialTenpaiCommitment::RiichiEvidence => {
                        closed && initial_shanten == 0
                    }
                },
            riichi_response_evidence: matches!(
                initial_commitment,
                InitialTenpaiCommitment::RiichiEvidence
            ),
            value_honor_called: false,
            active: sample_mass,
        };
        if let Some(tile_type) = initial_furiten_type {
            state.future_furiten[usize::from(tile_type)] = true;
        }
        if state.reached_tenpai {
            result.tenpai_by_wall += state.active;
            result.tenpai_within_three_cycles += state.active;
        }

        for cycle in 0..cycles {
            if state.active <= 1.0e-12 {
                break;
            }

            // A legal ron and a useful chi/pon compete in the opponent window.
            // Tenpai states take the former; non-tenpai states may follow the
            // empirically calibrated call opportunity into a new open state.
            if state.shanten == 0 {
                if let Some(profile) = rollout_wait_profile(rollout_observation, &state, decision) {
                    let route = rollout_completion_route(&state);
                    let calibration = completion_cycle_calibration(
                        rollout_observation,
                        route,
                        cycle,
                        Some(decision),
                    );
                    let mut ron_rate = candidate_ron_hazard(
                        calibration,
                        profile.ron_public_copies,
                        f64::from(profile.ron_wait_types),
                        f64::from(profile.permanent_furiten as u8),
                    );
                    if cycle == 0 {
                        ron_rate *= first_cycle_opponent_fraction;
                    }
                    let ron = state.active * ron_rate;
                    if ron > 0.0 {
                        let values = rollout_tenpai_values(rollout_observation, &state, decision);
                        let value = rollout_ron_terminal_points(
                            values,
                            support_aware_rollout_legality_enabled(),
                        ) / 100.0;
                        result.ron += ron;
                        win_value_mass += ron * value;
                        ron_value_mass += ron * values.ron.expected_points();
                        result
                            .ron_score_mass
                            .add_scaled(&values.ron.score_mass, ron);
                        accumulate_win_objective_outcomes(
                            rollout_observation,
                            &mut result,
                            ron,
                            &values.ron,
                            false,
                        );
                        result.conditional_expected_ura_han += ron * values.ron.expected_ura_han;
                        result.conditional_any_ura_probability +=
                            ron * values.ron.any_ura_probability;
                        result.conditional_ura_score_increase_probability +=
                            ron * values.ron.ura_score_increase_probability;
                        result.conditional_ura_no_point_change_probability +=
                            ron * values.ron.ura_no_point_change_probability;
                        state.active -= ron;
                    }
                }
            } else if include_calls && !folding {
                let call_quantile = low_discrepancy(sample.saturating_add(sample_offset), cycle, 1);
                let call_quantile = if cycle == 0 {
                    (call_quantile < first_cycle_opponent_fraction)
                        .then(|| call_quantile / first_cycle_opponent_fraction.max(f64::EPSILON))
                } else {
                    Some(call_quantile)
                };
                if let Some(option) = call_quantile.and_then(|quantile| {
                    sampled_rollout_call(rollout_observation, &state, decision, cycle, quantile)
                }) {
                    if !state.value_honor_called
                        && is_value_honor_for(observation, player, option.called_type)
                    {
                        result.value_honor_call_by_wall += state.active;
                        state.value_honor_called = true;
                    }
                    state.hand = option.hand;
                    state.melds = option.melds;
                    state.shanten = option.shanten;
                    state.current_discard_type = option.discard_type;
                    state.future_seen[usize::from(option.called_type)] =
                        state.future_seen[usize::from(option.called_type)].saturating_add(1);
                    state.record_furiten_discard(usize::from(option.discard_type));
                    state.assumed_riichi = false;
                    state.riichi_response_evidence = false;
                    if !state.reached_tenpai && state.shanten == 0 {
                        state.reached_tenpai = true;
                        result.tenpai_by_wall += state.active;
                        if cycle < 3 {
                            result.tenpai_within_three_cycles += state.active;
                        }
                        tenpai_cycle_mass += state.active * (cycle as f64 + 0.5);
                    }
                }
            }

            let route = rollout_completion_route(&state);
            let calibration =
                completion_cycle_calibration(rollout_observation, route, cycle, Some(decision));
            let first_cycle_fraction = if cycle == 0 {
                first_cycle_opponent_fraction
            } else {
                1.0
            };

            // H125 separates "this discard is ron" from the later generic
            // opponent-action window. Its validated 50% blend inserts the
            // public-state probability before the generic allocation. The
            // experimental mass-v5 branch below instead holds the calibrated
            // opponent-win total fixed and changes only its deal-in/other-win
            // split, which tests whether H125's small win-rate loss came from
            // increasing terminal hazard rather than better tile ordering.
            let competing_risk = risk_allocation == TerminalRiskAllocation::DiscardCompetingRiskV1
                && mass_preserving_direct_ron_context_allows(rollout_observation, true);
            let direct_ron_scale = if competing_risk {
                0.5
            } else {
                explainable_unified_direct_ron_scale()
            } * direct_ron_confidence_multiplier(
                decision.attack_inference_confidence,
                !competing_risk && explainable_unified_direct_ron_confidence_weighted(),
            );
            let explicit_direct_ron = direct_ron_scale > 0.0
                && (cycle > 0 || first_cycle_can_deal_in)
                && (if competing_risk {
                    cycle == 0
                } else {
                    !explainable_unified_direct_ron_immediate_only() || cycle == 0
                })
                && (!explainable_unified_direct_ron_threat_gated()
                    || has_public_discard_threat(rollout_observation));
            let direct_distribution = explicit_direct_ron.then(|| {
                rollout_direct_ron_distribution(
                    rollout_observation,
                    state.current_discard_type,
                    cycle,
                    decision,
                )
            });
            // H134 keeps the clean H129 probability-mass reallocation only
            // while no opponent has declared riichi.  Once riichi is public,
            // this branch must become byte-for-byte equivalent to H125's
            // immediate 50% blend rather than disabling direct-ron modeling
            // altogether.  Therefore the context gate selects the mass split,
            // not `explicit_direct_ron` itself.
            let mass_preserving_direct_ron = explicit_direct_ron
                && (competing_risk
                    || (explainable_unified_direct_ron_mass_preserving()
                        && mass_preserving_direct_ron_context_allows(
                            rollout_observation,
                            explainable_unified_direct_ron_mass_no_riichi_only(),
                        )));
            if let Some((direct_probability, target_shares)) = direct_distribution
                && !mass_preserving_direct_ron
            {
                let direct =
                    state.active * direct_probability * direct_ron_scale * first_cycle_fraction;
                if direct > 0.0 {
                    result.deal_in += direct;
                    for target in 0..4 {
                        let target_mass = direct * target_shares[target];
                        result.deal_in_by_target[target] += target_mass;
                        if future_riichi_paid {
                            result.future_riichi_cost.deal_in[target] += target_mass;
                        }
                        if target != player && target_mass > 0.0 {
                            result.deal_in_rank_loss += target_mass
                                * decision.rollout_rank_loss_probability(
                                    rollout_observation,
                                    target,
                                    state.current_discard_type,
                                );
                        }
                    }
                    state.active -= direct;
                }
            }
            let opponent_end =
                state.active * calibration.opponent_win_before_next_draw * first_cycle_fraction;
            if opponent_end > 0.0 {
                let (deal_in_share, target_shares) = if cycle == 0 && !first_cycle_can_deal_in {
                    (0.0, [0.0; 4])
                } else {
                    rollout_deal_in_distribution(
                        rollout_observation,
                        state.current_discard_type,
                        cycle,
                        decision,
                    )
                };
                if mass_preserving_direct_ron {
                    let (direct_probability, direct_targets) =
                        direct_distribution.unwrap_or((0.0, [0.0; 4]));
                    let explicit_mass = state.active * direct_probability * first_cycle_fraction;
                    let generic_mass = opponent_end * deal_in_share;
                    let (target_masses, direct) = mass_preserving_direct_distribution(
                        explicit_mass,
                        direct_targets,
                        generic_mass,
                        target_shares,
                        direct_ron_scale,
                        opponent_end,
                    );
                    result.deal_in += direct;
                    for target in 0..4 {
                        let target_mass = target_masses[target];
                        result.deal_in_by_target[target] += target_mass;
                        if future_riichi_paid {
                            result.future_riichi_cost.deal_in[target] += target_mass;
                        }
                        if target != player && target_mass > 0.0 {
                            result.deal_in_rank_loss += target_mass
                                * decision.rollout_rank_loss_probability(
                                    rollout_observation,
                                    target,
                                    state.current_discard_type,
                                );
                        }
                    }
                    result.other_win += opponent_end - direct;
                    if future_riichi_paid {
                        result.future_riichi_cost.other_win += opponent_end - direct;
                    }
                } else {
                    let blended_share = deal_in_share
                        * if explicit_direct_ron {
                            1.0 - direct_ron_scale
                        } else {
                            1.0
                        };
                    result.deal_in += opponent_end * blended_share;
                    for target in 0..4 {
                        let target_mass = opponent_end * blended_share * target_shares[target];
                        result.deal_in_by_target[target] += target_mass;
                        if future_riichi_paid {
                            result.future_riichi_cost.deal_in[target] += target_mass;
                        }
                        if target != player && target_mass > 0.0 {
                            result.deal_in_rank_loss += target_mass
                                * decision.rollout_rank_loss_probability(
                                    rollout_observation,
                                    target,
                                    state.current_discard_type,
                                );
                        }
                    }
                    result.other_win += opponent_end * (1.0 - blended_share);
                    if future_riichi_paid {
                        result.future_riichi_cost.other_win += opponent_end * (1.0 - blended_share);
                    }
                }
                state.active -= opponent_end;
            }
            let exhaustive =
                state.active * calibration.exhaustive_before_next_draw * first_cycle_fraction;
            if exhaustive > 0.0 {
                // Publicly exhausted waits still count as formal tenpai at an
                // exhaustive draw under the product rules. H123 removes their
                // winning probability and early progress bonus, not the
                // legitimate noten-payment/renchan value.
                if state.shanten == 0 {
                    result.exhaustive_tenpai += exhaustive;
                    if future_riichi_paid {
                        result.future_riichi_cost.exhaustive_tenpai += exhaustive;
                    }
                } else {
                    result.exhaustive_noten += exhaustive;
                    if future_riichi_paid {
                        result.future_riichi_cost.exhaustive_noten += exhaustive;
                    }
                }
                state.active -= exhaustive;
            }
            if state.active <= 1.0e-12 {
                break;
            }

            let draw_quantile = low_discrepancy(sample.saturating_add(sample_offset), cycle, 0);
            // V9 shares a conserved normal wall with the structural model.
            // After a future call, turn order and opponent-origin calls remain
            // marginal hypotheses; use an explicitly audited fallback there.
            let draw = if let Some(stream) = &normal_draws {
                if state.melds.is_empty() {
                    let draw = stream.get(cycle).copied();
                    if draw.is_some() {
                        decision
                            .abstract_counters
                            .borrow_mut()
                            .shape_forecast_conserved_draws += 1;
                    } else {
                        decision
                            .abstract_counters
                            .borrow_mut()
                            .shape_forecast_no_extra_draw += 1;
                    }
                    draw
                } else {
                    decision
                        .abstract_counters
                        .borrow_mut()
                        .shape_forecast_call_fallback_draws += 1;
                    sampled_rollout_draw(&state, decision, draw_quantile)
                }
            } else {
                sampled_rollout_draw(&state, decision, draw_quantile)
            };
            let Some(draw_type) = draw else {
                if state.shanten == 0 {
                    result.exhaustive_tenpai += state.active;
                    if future_riichi_paid {
                        result.future_riichi_cost.exhaustive_tenpai += state.active;
                    }
                } else {
                    result.exhaustive_noten += state.active;
                    if future_riichi_paid {
                        result.future_riichi_cost.exhaustive_noten += state.active;
                    }
                }
                state.active = 0.0;
                break;
            };
            let draw_tile = representative_non_red_tile(draw_type);
            if let Some(value) =
                rollout_tsumo_value(rollout_observation, &state, decision, draw_tile)
            {
                result.tsumo += state.active;
                win_value_mass += state.active * value.expected_points() / 100.0;
                tsumo_value_mass += state.active * value.expected_points();
                result
                    .tsumo_score_mass
                    .add_scaled(&value.score_mass, state.active);
                accumulate_win_objective_outcomes(
                    rollout_observation,
                    &mut result,
                    state.active,
                    &value,
                    true,
                );
                result.conditional_expected_ura_han += state.active * value.expected_ura_han;
                result.conditional_any_ura_probability += state.active * value.any_ura_probability;
                result.conditional_ura_score_increase_probability +=
                    state.active * value.ura_score_increase_probability;
                result.conditional_ura_no_point_change_probability +=
                    state.active * value.ura_no_point_change_probability;
                state.active = 0.0;
                break;
            }
            state.future_seen[usize::from(draw_type)] =
                state.future_seen[usize::from(draw_type)].saturating_add(1);

            if state.assumed_riichi {
                // A declared hand is a public commitment: after a non-winning
                // draw it must discard that draw and cannot choose another tile
                // or change waits. Letting the rollout rebuild here overstated
                // both riichi win rate and its defensive flexibility.
                state.current_discard_type = draw_type;
                state.record_furiten_discard(usize::from(draw_type));
                continue;
            }

            let mut after_draw = state.hand.clone();
            after_draw.push(u32::from(draw_tile));
            let Some((next_hand, discarded, next_shanten, _)) = rollout_best_discard(
                rollout_observation,
                &state,
                after_draw,
                decision,
                cycle + 1,
                folding,
            ) else {
                result.exhaustive_noten += state.active;
                if future_riichi_paid {
                    result.future_riichi_cost.exhaustive_noten += state.active;
                }
                state.active = 0.0;
                break;
            };
            state.hand = next_hand;
            state.shanten = next_shanten;
            state.current_discard_type = discarded / 4;
            state.record_furiten_discard(usize::from(discarded / 4));
            if !state.reached_tenpai && state.shanten == 0 {
                state.reached_tenpai = true;
                if !decision.abstract_mode.commitment {
                    state.assumed_riichi = state.melds.iter().all(|meld| !meld.opened)
                        && (!coherent_forecast
                            || coherent_future_riichi_allowed(observation, cycle + 1));
                    if coherent_forecast && state.assumed_riichi {
                        future_riichi_paid = true;
                        decision
                            .abstract_counters
                            .borrow_mut()
                            .shape_future_riichi_paid_paths += 1;
                    }
                }
                result.tenpai_by_wall += state.active;
                if cycle < 3 {
                    result.tenpai_within_three_cycles += state.active;
                }
                tenpai_cycle_mass += state.active * (cycle as f64 + 1.0);
            }
            if decision.abstract_mode.commitment && state.shanten == 0 && !state.assumed_riichi {
                let choice = abstract_planning::choose_future_commitment(
                    rollout_observation,
                    decision,
                    &state,
                    cycle + 1,
                );
                state.assumed_riichi = choice == abstract_planning::Commitment::Riichi;
                folding = choice == abstract_planning::Commitment::Fold;
                future_riichi_paid = state.assumed_riichi;
            }
        }

        if state.active > 0.0 {
            if state.shanten == 0 {
                result.exhaustive_tenpai += state.active;
                if future_riichi_paid {
                    result.future_riichi_cost.exhaustive_tenpai += state.active;
                }
            } else {
                result.exhaustive_noten += state.active;
                if future_riichi_paid {
                    result.future_riichi_cost.exhaustive_noten += state.active;
                }
            }
        }
    }

    let win = result.win();
    if win > 1.0e-12 {
        result.conditional_win_value = win_value_mass / win;
        result.expected_win_value = win_value_mass;
        result.conditional_expected_ura_han /= win;
        result.conditional_any_ura_probability /= win;
        result.conditional_ura_score_increase_probability /= win;
        result.conditional_ura_no_point_change_probability /= win;
    }
    if result.ron > 1.0e-12 {
        result.conditional_ron_points = ron_value_mass / result.ron;
    }
    if result.tsumo > 1.0e-12 {
        result.conditional_tsumo_points = tsumo_value_mass / result.tsumo;
    }
    if result.tenpai_by_wall > 1.0e-12 {
        result.expected_cycles_to_tenpai = tenpai_cycle_mass / result.tenpai_by_wall;
    } else {
        result.expected_cycles_to_tenpai = cycles as f64;
    }
    result.abstract_diagnostics.counters =
        decision.abstract_counters.borrow().since(counters_before);
    normalize_full_completion_projection(result)
}

fn coherent_future_riichi_allowed(observation: &Observation, own_draws_elapsed: usize) -> bool {
    observation.scores[usize::from(observation.player_id)] >= 1_000
        && usize::from(observation.tiles_remaining).saturating_sub(4 * own_draws_elapsed) >= 4
}

fn explainable_unified_direct_ron_enabled() -> bool {
    true
}

fn explainable_unified_direct_ron_scale() -> f64 {
    0.5
}

fn explainable_unified_direct_ron_immediate_only() -> bool {
    true
}

fn explainable_unified_direct_ron_threat_gated() -> bool {
    false
}

fn explainable_unified_direct_ron_confidence_weighted() -> bool {
    false
}

fn explainable_unified_direct_ron_mass_preserving() -> bool {
    false
}

fn explainable_unified_direct_ron_mass_no_riichi_only() -> bool {
    false
}

fn explainable_unified_direct_ron_non_riichi_confidence_weighted() -> bool {
    false
}

fn mass_preserving_direct_ron_context_allows(
    observation: &Observation,
    no_riichi_only: bool,
) -> bool {
    if !no_riichi_only {
        return true;
    }
    let player = usize::from(observation.player_id);
    !observation
        .riichi_declared
        .iter()
        .enumerate()
        .any(|(seat, declared)| seat != player && *declared)
}

fn direct_ron_confidence_multiplier(confidence: f64, enabled: bool) -> f64 {
    if enabled {
        // The explicit tile-wait posterior should influence the shared return
        // only as strongly as the public river and profile evidence justify.
        // Reuse the one immutable belief confidence already built for the
        // decision; do not add a second scene estimate.
        (confidence / 0.68).clamp(0.12, 1.0)
    } else {
        1.0
    }
}

fn direct_ron_target_confidence_multiplier(
    declared_riichi: bool,
    confidence: f64,
    inferred_hand_only: bool,
) -> f64 {
    if declared_riichi {
        // Riichi makes tenpai a public fact. Confidence shrinkage applies only
        // to the inferred non-riichi branch, never to this exact state label.
        1.0
    } else {
        direct_ron_confidence_multiplier(confidence, inferred_hand_only)
    }
}

fn mass_preserving_direct_distribution(
    explicit_mass: f64,
    explicit_targets: [f64; 4],
    generic_mass: f64,
    generic_targets: [f64; 4],
    explicit_weight: f64,
    opponent_end_cap: f64,
) -> ([f64; 4], f64) {
    let weight = explicit_weight.clamp(0.0, 1.0);
    let mut target_masses = std::array::from_fn(|target| {
        weight * explicit_mass * explicit_targets[target]
            + (1.0 - weight) * generic_mass * generic_targets[target]
    });
    let proposed = target_masses.iter().sum::<f64>();
    let direct = proposed.min(opponent_end_cap.max(0.0));
    if proposed > direct && proposed > 1.0e-12 {
        let normalization = direct / proposed;
        target_masses
            .iter_mut()
            .for_each(|mass| *mass *= normalization);
    }
    (target_masses, direct)
}

fn full_completion_after_pass(
    observation: &Observation,
    decision: &CpuDecisionContext,
) -> FullCompletionProjection {
    *decision.pass_completion_projection.get_or_init(|| {
        full_completion_after_pass_with_sample_offset(
            observation,
            decision,
            full_completion_rollout_count(decision),
            0,
        )
    })
}

fn full_completion_after_pass_with_sample_offset(
    observation: &Observation,
    decision: &CpuDecisionContext,
    rollouts: usize,
    sample_offset: usize,
) -> FullCompletionProjection {
    full_completion_after_pass_with_commitment_and_sample_offset(
        observation,
        decision,
        rollouts,
        sample_offset,
        InitialTenpaiCommitment::Dama,
    )
}

fn full_completion_after_pass_with_commitment_and_sample_offset(
    observation: &Observation,
    decision: &CpuDecisionContext,
    rollouts: usize,
    sample_offset: usize,
    initial_commitment: InitialTenpaiCommitment,
) -> FullCompletionProjection {
    let player = observation.player_id as usize;
    let previous_discard_type = observation.discards[player]
        .last()
        .or(observation.last_discard.as_ref())
        .map(|tile| (*tile / 4) as u8)
        .unwrap_or(0);
    let remaining_opponents = observation.last_discard_player.map_or(0, |discarder| {
        let relative = (usize::from(discarder) + 4 - player) % 4;
        3usize.saturating_sub(relative)
    });
    full_completion_from_initial_state(
        observation,
        decision,
        observation.hands[player].clone(),
        observation.melds[player].clone(),
        previous_discard_type,
        None,
        true,
        rollouts,
        initial_commitment,
        false,
        remaining_opponents as f64 / 3.0,
        sample_offset,
        TerminalRiskAllocation::Current,
        full_completion_max_initial_shanten(),
    )
}

fn observation_after_open_call(observation: &Observation, action: &Action) -> Option<Observation> {
    let meld_type = match action.action_type {
        ActionType::Chi => MeldType::Chi,
        ActionType::Pon => MeldType::Pon,
        _ => return None,
    };
    let called_tile = action.tile.or_else(|| {
        observation
            .last_discard
            .and_then(|tile| u8::try_from(tile).ok())
    })?;
    let player = observation.player_id as usize;
    let mut projected = observation.clone();
    let before = projected.hands[player].len();
    for &consumed in &action.consume_tiles {
        remove_tile(&mut projected.hands[player], consumed);
    }
    if projected.hands[player].len() + action.consume_tiles.len() != before {
        return None;
    }
    let mut tiles = action.consume_tiles.clone();
    tiles.push(called_tile);
    tiles.sort();
    projected.melds[player].push(Meld::new(
        meld_type,
        tiles,
        true,
        observation
            .last_discard_player
            .or(action.actor)
            .map_or(-1, |value| value as i8),
        Some(called_tile),
    ));
    // Every open call interrupts all live ippatsu windows. Keeping these flags
    // in the projected branch made the follow-up state internally inconsistent:
    // the real engine had already cancelled ippatsu, while the call evaluator
    // still described the pre-call table. The explicit tactical value of that
    // interruption is scored separately by the explainable unified policy.
    projected.ippatsu_available = [false; 4];
    projected.drawn_tile = None;
    Some(projected)
}

fn forbidden_discard_types_after_call(action: &Action) -> Vec<u8> {
    let Some(called) = action.tile.map(|tile| tile / 4) else {
        return Vec::new();
    };
    let mut forbidden = vec![called];
    if action.action_type != ActionType::Chi || action.consume_tiles.len() != 2 {
        return forbidden;
    }
    let mut consumed = [action.consume_tiles[0] / 4, action.consume_tiles[1] / 4];
    consumed.sort();
    if consumed[0] == called + 1 && consumed[1] == called + 2 && called % 9 <= 5 {
        forbidden.push(called + 3);
    } else if called >= 3
        && consumed[0] == called - 2
        && consumed[1] == called - 1
        && called % 9 >= 3
    {
        forbidden.push(called - 3);
    }
    forbidden
}

fn best_discard_after_open_call(
    observation: &Observation,
    call: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Option<(Action, DiscardEvaluation)> {
    discard_candidates_after_open_call(observation, call, persona, decision)
        .into_iter()
        .max_by(|(left, left_evaluation), (right, right_evaluation)| {
            compare_discard_evaluations(
                observation,
                left,
                *left_evaluation,
                right,
                *right_evaluation,
                false,
            )
        })
}

/// Enumerates every legal kuikae-safe discard after an open call. Returning
/// the complete evaluated set lets H106 compare a small, diverse shortlist by
/// the same terminal return used by the next real decision, instead of assuming
/// that the old local best discard will still be best after the call.
fn discard_candidates_after_open_call(
    observation: &Observation,
    call: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Vec<(Action, DiscardEvaluation)> {
    let player = observation.player_id as usize;
    let forbidden = forbidden_discard_types_after_call(call);
    let mut seen = [false; 68];
    let actions = observation.hands[player]
        .iter()
        .copied()
        .filter_map(|tile| {
            let tile = u8::try_from(tile).ok()?;
            if forbidden.contains(&(tile / 4)) {
                return None;
            }
            let variant = usize::from(tile / 4) * 2 + usize::from(is_red_five(u32::from(tile)));
            if seen[variant] {
                return None;
            }
            seen[variant] = true;
            Some(Action::new(
                ActionType::Discard,
                Some(tile),
                Vec::new(),
                Some(observation.player_id),
            ))
        })
        .collect::<Vec<_>>();
    let mut evaluated = actions
        .iter()
        .map(|action| {
            (
                action,
                evaluate_discard(observation, action, persona, decision),
            )
        })
        .collect::<Vec<_>>();
    apply_two_step_progress_adjustment(observation, &mut evaluated);
    evaluated
        .into_iter()
        .map(|(action, evaluation)| (action.clone(), evaluation))
        .collect()
}

fn call_outcome_evaluation(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Option<CallOutcomeEvaluation> {
    if !matches!(action.action_type, ActionType::Chi | ActionType::Pon) {
        return None;
    }
    let key = CallOutcomeCacheKey::from(action);
    if let Some(cached) = decision.call_outcome_cache.borrow().get(&key).copied() {
        return cached;
    }

    let evaluation = (|| {
        let projected = observation_after_open_call(observation, action)?;
        let (discard, discard_evaluation) =
            best_discard_after_open_call(&projected, action, persona, decision)?;
        let selected_discard = discard.tile?;
        // A response can expose multiple legal chi/pon shapes that happen to
        // choose the same discard. The ordinary discard cache is keyed by the
        // discarded tile because its source observation is invariant within a
        // draw decision. Here each call has a different concealed hand/meld,
        // so sharing that cache aliases distinct terminal distributions.
        let call = full_completion_after_discard_with_commitment(
            &projected,
            &discard,
            decision,
            true,
            full_completion_rollout_count(decision),
            InitialTenpaiCommitment::Automatic,
        );
        let pass = full_completion_after_pass(observation, decision);
        // Use the same tile-value proxy for the rare future deal-in branch on
        // both sides. The rollout itself still chooses action-specific future
        // discards, while this prevents a different proxy tile from deciding
        // call versus pass by itself.
        let call_match_utility =
            full_completion_match_utility(&projected, &discard, decision, call);
        let pass_match_utility =
            full_completion_match_utility(observation, &discard, decision, pass);
        Some(CallOutcomeEvaluation {
            call,
            pass,
            call_match_utility,
            pass_match_utility,
            selected_discard,
            selected_shanten: discard_evaluation.shanten,
        })
    })();
    decision
        .call_outcome_cache
        .borrow_mut()
        .insert(key, evaluation);
    evaluation
}

fn best_call_outcome_evaluation(
    observation: &Observation,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Option<CallOutcomeEvaluation> {
    observation
        .legal_actions_method()
        .iter()
        .filter_map(|action| call_outcome_evaluation(observation, action, persona, decision))
        .max_by(|left, right| left.advantage().total_cmp(&right.advantage()))
}

fn response_call_outcome_evaluation(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Option<CallOutcomeEvaluation> {
    match action.action_type {
        ActionType::Chi | ActionType::Pon => {
            call_outcome_evaluation(observation, action, persona, decision)
        }
        ActionType::Pass => best_call_outcome_evaluation(observation, persona, decision),
        _ => None,
    }
}

fn accumulate_win_objective_outcomes(
    observation: &Observation,
    projection: &mut FullCompletionProjection,
    probability: f64,
    distribution: &ProjectedWinScoreDistribution,
    tsumo: bool,
) {
    if probability <= 0.0 {
        return;
    }
    let context = match_context(observation);
    let player = context.player;
    let rank_before = rank_of(&context.scores, player);
    let pot = i32::try_from(context.riichi_sticks.saturating_mul(1_000)).unwrap_or(i32::MAX);
    let mangan_points = if player == observation.oya as usize {
        12_000
    } else {
        8_000
    };
    let haneman_points = if player == observation.oya as usize {
        18_000
    } else {
        12_000
    };

    for outcome in &distribution.score_mass.outcomes[..usize::from(distribution.score_mass.len)] {
        let outcome_probability = probability * outcome.probability;
        if outcome_probability <= 0.0 || outcome.total_points == 0 {
            continue;
        }
        let points = outcome.total_points as i32;
        if points >= 3_900 {
            projection.win_3900_or_more += outcome_probability;
        }
        if points >= mangan_points {
            projection.win_mangan_or_more += outcome_probability;
        }
        if points >= haneman_points {
            projection.win_haneman_or_more += outcome_probability;
        }

        if tsumo {
            let mut scores = context.scores;
            scores[player] = scores[player].saturating_add(points).saturating_add(pot);
            for target in 0..4 {
                if target == player {
                    continue;
                }
                let payment = if player == context.dealer {
                    outcome.tsumo_ko_payment
                } else if target == context.dealer {
                    outcome.tsumo_oya_payment
                } else {
                    outcome.tsumo_ko_payment
                } as i32;
                scores[target] = scores[target].saturating_sub(payment);
            }
            if rank_of(&scores, player) < rank_before {
                projection.placement_gain_by_win += outcome_probability;
            }
        } else {
            let mut rank_up_targets = 0.0;
            for target in 0..4 {
                if target == player {
                    continue;
                }
                let mut scores = context.scores;
                scores[player] = scores[player].saturating_add(points).saturating_add(pot);
                scores[target] = scores[target]
                    .saturating_sub(i32::try_from(outcome.ron_payment).unwrap_or(i32::MAX));
                rank_up_targets += f64::from(rank_of(&scores, player) < rank_before);
            }
            projection.placement_gain_by_win += outcome_probability * rank_up_targets / 3.0;
        }
    }
}

fn normalize_full_completion_projection(
    mut projection: FullCompletionProjection,
) -> FullCompletionProjection {
    let total = projection.terminal_total();
    if total > 1.0e-12 && (total - 1.0).abs() > 1.0e-9 {
        projection.future_riichi_cost.scale(1.0 / total);
        projection.ron /= total;
        projection.tsumo /= total;
        projection.deal_in /= total;
        projection.other_win /= total;
        projection.exhaustive_tenpai /= total;
        projection.exhaustive_noten /= total;
        projection.expected_win_value /= total;
        projection.win_3900_or_more /= total;
        projection.win_mangan_or_more /= total;
        projection.win_haneman_or_more /= total;
        projection.placement_gain_by_win /= total;
        projection.deal_in_rank_loss /= total;
        projection.ron_score_mass.scale(1.0 / total);
        projection.tsumo_score_mass.scale(1.0 / total);
        for probability in &mut projection.deal_in_by_target {
            *probability /= total;
        }
    }
    projection.tenpai_by_wall = projection.tenpai_by_wall.clamp(0.0, 1.0);
    projection.tenpai_within_three_cycles = projection
        .tenpai_within_three_cycles
        .clamp(0.0, projection.tenpai_by_wall);
    projection.value_honor_call_by_wall = projection.value_honor_call_by_wall.clamp(0.0, 1.0);
    projection
}

fn opponent_other_win_target_shares(
    observation: &Observation,
    _action: &Action,
    _decision: &CpuDecisionContext,
) -> [f64; 4] {
    let player = usize::from(observation.player_id);
    std::array::from_fn(|target| if target == player { 0.0 } else { 1.0 / 3.0 })
}

/// Converts H029's mutually exclusive hand-end distribution into the same
/// raw-score-plus-placement unit used by visible win and deal-in decisions.
/// This is intentionally a guard, not the primary selector: opponent wins and
/// future hands still carry model uncertainty, so a candidate must first pass
/// H028's shape, value, and safety confirmations.
fn full_completion_match_utility(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    projection: FullCompletionProjection,
) -> f64 {
    let phase_weight_mode = if unified_return_policy_enabled()
        && unified_return_scope().allows_action(action.action_type)
    {
        FullCompletionPhaseWeightMode::Symmetric
    } else {
        full_completion_phase_weight_mode()
    };
    let (placement_weight, preserve_downside, preserve_downside_by_outcome) =
        match phase_weight_mode {
            FullCompletionPhaseWeightMode::Off => (1.0, false, false),
            FullCompletionPhaseWeightMode::Symmetric => (
                strategic_policy(&decision.public.match_context).phase_strength,
                false,
                false,
            ),
            FullCompletionPhaseWeightMode::GainOnly => (
                strategic_policy(&decision.public.match_context).phase_strength,
                true,
                false,
            ),
            FullCompletionPhaseWeightMode::GainOnlyLateWall => {
                if full_completion_phase_weight_is_late_wall(observation) {
                    (
                        strategic_policy(&decision.public.match_context).phase_strength,
                        true,
                        false,
                    )
                } else {
                    (1.0, false, false)
                }
            }
            FullCompletionPhaseWeightMode::GainOnlyByOutcome => (
                strategic_policy(&decision.public.match_context).phase_strength,
                false,
                true,
            ),
        };
    // Raw points are always worth their full amount. A temporary rank in East
    // 1 is not yet worth the same +50/+10/-10/-30 placement award as South 4;
    // using the full award here made cheap early calls appear to gain more than
    // ten thousand points of match utility. GainOnly additionally keeps the
    // full penalty for downside, so early deal-in/last-place routes are never
    // made cheaper by this correction.
    full_completion_match_utility_internal(
        observation,
        action,
        decision,
        projection,
        false,
        placement_weight,
        preserve_downside,
        preserve_downside_by_outcome,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FullCompletionPhaseWeightMode {
    Off,
    Symmetric,
    GainOnly,
    GainOnlyLateWall,
    GainOnlyByOutcome,
}

fn full_completion_phase_weight_is_late_wall(observation: &Observation) -> bool {
    observation.discards.iter().map(Vec::len).max().unwrap_or(0) >= 9
}

fn full_completion_phase_weight_mode() -> FullCompletionPhaseWeightMode {
    // Keep the shipping policy frozen until the paired holdout gate passes.
    FullCompletionPhaseWeightMode::Off
}

fn full_completion_match_utility_with_declaration(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    projection: FullCompletionProjection,
    declares_riichi: bool,
) -> f64 {
    // A current East-round rank is not yet worth the full final M.LEAGUE
    // placement award. Raw points always retain full value; only the placement
    // component grows toward South 4. Without this phase weight, keeping a
    // 1,000-point stick could be valued as a 40,000-point temporary rank jump.
    let placement_weight = strategic_policy(&decision.public.match_context).phase_strength;
    let preserve_downside_by_outcome = matches!(
        full_completion_phase_weight_mode(),
        FullCompletionPhaseWeightMode::GainOnlyByOutcome
    );
    full_completion_match_utility_internal(
        observation,
        action,
        decision,
        projection,
        declares_riichi,
        placement_weight,
        false,
        preserve_downside_by_outcome,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RiichiRebuildUtilityMode {
    Current,
    Unified,
}

fn riichi_rebuild_utility_mode() -> RiichiRebuildUtilityMode {
    // The product remains frozen until complete branches, powered holdout, and
    // independent replication all pass.
    RiichiRebuildUtilityMode::Current
}

fn riichi_rebuild_match_utility(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    projection: FullCompletionProjection,
) -> f64 {
    riichi_rebuild_match_utility_for_mode(
        observation,
        action,
        decision,
        projection,
        riichi_rebuild_utility_mode(),
    )
}

fn riichi_rebuild_match_utility_for_mode(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    projection: FullCompletionProjection,
    mode: RiichiRebuildUtilityMode,
) -> f64 {
    match mode {
        RiichiRebuildUtilityMode::Current => {
            full_completion_match_utility(observation, action, decision, projection)
        }
        RiichiRebuildUtilityMode::Unified => full_completion_match_utility_internal(
            observation,
            action,
            decision,
            projection,
            false,
            strategic_policy(&decision.public.match_context).phase_strength,
            false,
            false,
        ),
    }
}

fn full_completion_match_utility_internal(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    projection: FullCompletionProjection,
    declares_riichi: bool,
    placement_weight: f64,
    preserve_placement_downside: bool,
    preserve_placement_downside_by_outcome: bool,
) -> f64 {
    full_completion_match_utility_internal_mode(
        observation,
        action,
        decision,
        projection,
        declares_riichi,
        placement_weight,
        preserve_placement_downside,
        preserve_placement_downside_by_outcome,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
fn full_completion_match_utility_internal_mode(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    projection: FullCompletionProjection,
    declares_riichi: bool,
    placement_weight: f64,
    preserve_placement_downside: bool,
    preserve_placement_downside_by_outcome: bool,
    _force_public_leaf: bool,
) -> f64 {
    let original_context = decision.public.match_context;
    let player = original_context.player;
    let mut outcome_context = original_context;
    if declares_riichi {
        outcome_context.scores[player] = outcome_context.scores[player].saturating_sub(1_000);
    }
    let pot =
        i32::try_from(original_context.riichi_sticks.saturating_mul(1_000)).unwrap_or(i32::MAX);
    let declaration_return = if declares_riichi { 1_000 } else { 0 };
    let mut outcomes = Vec::with_capacity(128);

    if projection.ron_score_mass.probability() > 1.0e-12 {
        for score in
            &projection.ron_score_mass.outcomes[..usize::from(projection.ron_score_mass.len)]
        {
            let awarded = i32::try_from(score.total_points)
                .unwrap_or(i32::MAX)
                .saturating_add(pot)
                .saturating_add(declaration_return);
            let payment = i32::try_from(score.ron_payment).unwrap_or(i32::MAX);
            for target in 0..4 {
                if target == player {
                    continue;
                }
                let mut scores = outcome_context.scores;
                scores[player] = scores[player].saturating_add(awarded);
                scores[target] = scores[target].saturating_sub(payment);
                outcomes.push(ScoreOutcome {
                    probability: score.probability / 3.0,
                    scores_after: scores,
                });
            }
        }
    } else {
        // Unit tests and older persisted projections may only carry the mean.
        let hand_points = projection.conditional_ron_points.round() as i32;
        if projection.ron > 0.0 && hand_points > 0 {
            for target in 0..4 {
                if target == player {
                    continue;
                }
                let mut scores = outcome_context.scores;
                scores[player] = scores[player]
                    .saturating_add(hand_points)
                    .saturating_add(pot)
                    .saturating_add(declaration_return);
                scores[target] = scores[target].saturating_sub(hand_points);
                outcomes.push(ScoreOutcome {
                    probability: projection.ron / 3.0,
                    scores_after: scores,
                });
            }
        }
    }

    if projection.tsumo_score_mass.probability() > 1.0e-12 {
        for score in
            &projection.tsumo_score_mass.outcomes[..usize::from(projection.tsumo_score_mass.len)]
        {
            let mut scores = outcome_context.scores;
            scores[player] = scores[player]
                .saturating_add(i32::try_from(score.total_points).unwrap_or(i32::MAX))
                .saturating_add(pot)
                .saturating_add(declaration_return);
            for target in 0..4 {
                if target == player {
                    continue;
                }
                let payment = if player == outcome_context.dealer {
                    score.tsumo_ko_payment
                } else if target == outcome_context.dealer {
                    score.tsumo_oya_payment
                } else {
                    score.tsumo_ko_payment
                };
                scores[target] =
                    scores[target].saturating_sub(i32::try_from(payment).unwrap_or(i32::MAX));
            }
            outcomes.push(ScoreOutcome {
                probability: score.probability,
                scores_after: scores,
            });
        }
    } else {
        let hand_points = projection.conditional_tsumo_points.round() as i32;
        if projection.tsumo > 0.0 && hand_points > 0 {
            let mut scores = outcome_context.scores;
            scores[player] = scores[player]
                .saturating_add(hand_points)
                .saturating_add(pot)
                .saturating_add(declaration_return);
            let payment_total = hand_points;
            for target in 0..4 {
                if target == player {
                    continue;
                }
                let payment = if player == outcome_context.dealer {
                    payment_total / 3
                } else if target == outcome_context.dealer {
                    payment_total / 2
                } else {
                    payment_total / 4
                };
                scores[target] = scores[target].saturating_sub(payment);
            }
            outcomes.push(ScoreOutcome {
                probability: projection.tsumo,
                scores_after: scores,
            });
        }
    }

    if projection.deal_in > 0.0 {
        let winning_tile = action.tile.unwrap_or(0);
        for target in 0..4 {
            let probability = projection.deal_in_by_target[target];
            if target == player || probability <= 0.0 {
                continue;
            }
            let estimate = estimate_opponent_value_with_belief(
                observation,
                target,
                winning_tile,
                &decision.opponent_beliefs.beliefs[target],
            );
            let points = ((estimate.expected_points / 100.0).round() * 100.0)
                .clamp(1_000.0, 48_000.0) as i32;
            let mut scores = outcome_context.scores;
            scores[player] = scores[player].saturating_sub(points);
            scores[target] = scores[target].saturating_add(points);
            abstract_planning::append_deposit_outcome(
                &mut outcomes,
                probability,
                projection.future_riichi_cost.deal_in[target],
                scores,
                player,
                Some(target),
            );
        }
    }

    // H028's 96-hanchan control logs provide this public-state prior: when a
    // different player wins, the uninvolved player loses 1,209 points on
    // average (zero on ron, larger on tsumo), while the winner gains 7,261.
    // Rounded values keep the branch zero-sum and avoid pretending the exact
    // ron/tsumo mix is known for every future cycle.
    if projection.other_win > 0.0 {
        let winner_shares = opponent_other_win_target_shares(observation, action, decision);
        for winner in 0..4 {
            if winner == player {
                continue;
            }
            let mut scores = outcome_context.scores;
            scores[player] = scores[player].saturating_sub(1_200);
            scores[winner] = scores[winner].saturating_add(7_200);
            for target in 0..4 {
                if target != player && target != winner {
                    scores[target] = scores[target].saturating_sub(3_000);
                }
            }
            abstract_planning::append_deposit_outcome(
                &mut outcomes,
                projection.other_win * winner_shares[winner],
                projection.future_riichi_cost.other_win * winner_shares[winner],
                scores,
                player,
                Some(winner),
            );
        }
    }

    append_exhaustive_outcomes(
        observation,
        &outcome_context,
        decision,
        true,
        (projection.exhaustive_tenpai - projection.future_riichi_cost.exhaustive_tenpai).max(0.0),
        &mut outcomes,
    );
    append_exhaustive_outcomes(
        observation,
        &outcome_context,
        decision,
        false,
        (projection.exhaustive_noten - projection.future_riichi_cost.exhaustive_noten).max(0.0),
        &mut outcomes,
    );
    if projection.future_riichi_cost.exhaustive_tenpai
        + projection.future_riichi_cost.exhaustive_noten
        > 0.0
    {
        let mut paid_context = outcome_context;
        paid_context.scores[player] = paid_context.scores[player].saturating_sub(1_000);
        paid_context.riichi_sticks = paid_context.riichi_sticks.saturating_add(1);
        append_exhaustive_outcomes(
            observation,
            &paid_context,
            decision,
            true,
            projection.future_riichi_cost.exhaustive_tenpai,
            &mut outcomes,
        );
        append_exhaustive_outcomes(
            observation,
            &paid_context,
            decision,
            false,
            projection.future_riichi_cost.exhaustive_noten,
            &mut outcomes,
        );
    }
    // Compare every terminal score with the real pre-declaration scores. This
    // makes a lost/carry-over stick cost 1,000 while returning it exactly once
    // on our ron or tsumo branch.
    let full_match_utility = expected_match_utility_delta(&original_context, &outcomes);
    let raw_score_utility = outcomes
        .iter()
        .filter(|outcome| outcome.probability.is_finite() && outcome.probability > 0.0)
        .map(|outcome| {
            outcome.probability.clamp(0.0, 1.0)
                * f64::from(
                    outcome.scores_after[player].saturating_sub(original_context.scores[player]),
                )
        })
        .sum::<f64>();
    if preserve_placement_downside_by_outcome {
        let phase = placement_weight.clamp(0.0, 1.0);
        return outcomes
            .iter()
            .filter(|outcome| outcome.probability.is_finite() && outcome.probability > 0.0)
            .map(|outcome| {
                let raw = outcome.probability.clamp(0.0, 1.0)
                    * f64::from(
                        outcome.scores_after[player]
                            .saturating_sub(original_context.scores[player]),
                    );
                let full =
                    expected_match_utility_delta(&original_context, std::slice::from_ref(outcome));
                let placement = full - raw;
                raw + placement * if placement < 0.0 { 1.0 } else { phase }
            })
            .sum();
    }
    let placement_delta = full_match_utility - raw_score_utility;

    let effective_weight = if preserve_placement_downside && placement_delta < 0.0 {
        1.0
    } else {
        placement_weight.clamp(0.0, 1.0)
    };
    raw_score_utility + placement_delta * effective_weight
}

fn full_completion_public_leaf_utility(
    _observation: &Observation,
    _action: &Action,
    _decision: &CpuDecisionContext,
    _projection: FullCompletionProjection,
    _declares_riichi: bool,
) -> Option<f64> {
    None
}

fn append_exhaustive_outcomes(
    observation: &Observation,
    context: &MatchContext,
    decision: &CpuDecisionContext,
    player_tenpai: bool,
    terminal_probability: f64,
    outcomes: &mut Vec<ScoreOutcome>,
) {
    if terminal_probability <= 0.0 {
        return;
    }
    let player = context.player;
    let final_cycle = usize::from(observation.tiles_remaining.div_ceil(4));
    let opponents = (0..4)
        .filter(|&target| target != player)
        .collect::<Vec<_>>();
    for mask in 0usize..8 {
        let mut branch_probability = terminal_probability;
        let mut tenpai = [false; 4];
        tenpai[player] = player_tenpai;
        for (bit, &target) in opponents.iter().enumerate() {
            let probability = decision.public_tenpai_probability(observation, target, final_cycle);
            let target_tenpai = mask & (1 << bit) != 0;
            tenpai[target] = target_tenpai;
            branch_probability *= if target_tenpai {
                probability
            } else {
                1.0 - probability
            };
        }
        if branch_probability <= 1.0e-12 {
            continue;
        }
        let tenpai_count = tenpai.iter().filter(|&&value| value).count();
        let mut scores = context.scores;
        if (1..4).contains(&tenpai_count) {
            let tenpai_gain = 3_000 / tenpai_count as i32;
            let noten_loss = 3_000 / (4 - tenpai_count) as i32;
            for target in 0..4 {
                scores[target] = if tenpai[target] {
                    scores[target].saturating_add(tenpai_gain)
                } else {
                    scores[target].saturating_sub(noten_loss)
                };
            }
        }
        outcomes.push(ScoreOutcome {
            probability: branch_probability,
            scores_after: scores,
        });
    }
}

fn low_discrepancy(sample: usize, cycle: usize, lane: usize) -> f64 {
    const BASES: [usize; 3] = [2, 3, 5];
    let index = 1 + sample + cycle * 53 + lane * 997;
    let base = BASES[lane.min(BASES.len() - 1)];
    let mut value = index;
    let mut denominator = 1.0;
    let mut result = 0.0;
    while value > 0 {
        denominator *= base as f64;
        result += (value % base) as f64 / denominator;
        value /= base;
    }
    result.clamp(0.0, 1.0 - f64::EPSILON)
}

fn coherent_rollout_live(
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
) -> Option<[f64; 34]> {
    if state.melds.is_empty() {
        shape_graph::forecast_live(decision, &state.future_seen)
    } else {
        None
    }
}

fn sampled_rollout_draw(
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
    quantile: f64,
) -> Option<u8> {
    let coherent_live = coherent_rollout_live(state, decision);
    let weights = std::array::from_fn::<_, 34, _>(|tile_type| {
        // `future_seen` should already account for every synthetic draw, but
        // keep the physical four-copy limit as an invariant at the sampling
        // boundary too.  Otherwise a stale/corrupt synthetic state could
        // sample a fifth copy before the downstream shanten guards run.
        if state
            .hand
            .iter()
            .filter(|&&tile| (tile / 4) as usize == tile_type)
            .count()
            >= 4
        {
            return 0.0;
        }
        coherent_live.as_ref().map_or_else(
            || {
                (decision.attack_live_copies(tile_type) - f64::from(state.future_seen[tile_type]))
                    .max(0.0)
            },
            |live| live[tile_type],
        )
    });
    sample_weighted_index(&weights, quantile).map(|index| index as u8)
}

fn sample_weighted_index<const N: usize>(weights: &[f64; N], quantile: f64) -> Option<usize> {
    let total = weights.iter().sum::<f64>();
    if total <= 1.0e-12 {
        return None;
    }
    let target = quantile.clamp(0.0, 1.0 - f64::EPSILON) * total;
    let mut cumulative = 0.0;
    for (index, weight) in weights.iter().enumerate() {
        cumulative += weight.max(0.0);
        if target < cumulative {
            return Some(index);
        }
    }
    weights.iter().rposition(|weight| *weight > 0.0)
}

fn rollout_completion_route(state: &FullCompletionRolloutState) -> CompletionRoute {
    if state.assumed_riichi && state.riichi_response_evidence {
        CompletionRoute::RiichiEvidence
    } else if state.assumed_riichi {
        CompletionRoute::Riichi
    } else if state.melds.iter().any(|meld| meld.opened) {
        CompletionRoute::Open
    } else {
        CompletionRoute::Closed
    }
}

fn rollout_wait_profile(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
) -> Option<TenpaiWaitProfile> {
    let concealed = state
        .hand
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect::<Vec<_>>();
    let evaluator = HandEvaluator::new(concealed.clone(), state.melds.clone());
    let waits = evaluator.get_waits_u8();
    if waits.is_empty() {
        return None;
    }
    let player = observation.player_id as usize;
    let permanent_furiten = waits.iter().any(|wait| {
        state.future_furiten[usize::from(*wait)]
            || observation
                .furiten_discards(player)
                .any(|discard| (*discard / 4) as u8 == *wait)
    });
    let mut profile = TenpaiWaitProfile {
        permanent_furiten,
        ..Default::default()
    };
    let coherent_live = coherent_rollout_live(state, decision);
    for wait in waits {
        let wait_index = usize::from(wait);
        let live = coherent_live.as_ref().map_or_else(
            || {
                (decision.attack_live_copies(wait_index) - f64::from(state.future_seen[wait_index]))
                    .max(0.0)
            },
            |live| live[wait_index],
        );
        let public = (decision.public.public_remaining(wait_index)
            - f64::from(state.future_seen[wait_index]))
        .max(0.0);
        let win_tile = representative_non_red_tile(wait);
        if projected_win_result_for_hand(
            observation,
            concealed.clone(),
            state.melds.clone(),
            win_tile,
            ActionType::Tsumo,
            state.assumed_riichi,
        )
        .is_some()
        {
            profile.tsumo_live_copies += live;
        }
        if !permanent_furiten
            && public > 0.01
            && projected_win_result_for_hand(
                observation,
                concealed.clone(),
                state.melds.clone(),
                win_tile,
                ActionType::Ron,
                state.assumed_riichi,
            )
            .is_some()
        {
            profile.ron_public_copies += public;
            profile.ron_wait_types = profile.ron_wait_types.saturating_add(1);
        }
    }
    (profile.tsumo_live_copies > 0.01 || profile.ron_public_copies > 0.01).then_some(profile)
}

fn rollout_tenpai_values(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
) -> RolloutWinValues {
    rollout_tenpai_values_for_mode(
        observation,
        state,
        decision,
        support_aware_rollout_legality_enabled(),
    )
}

fn rollout_tenpai_values_for_mode(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
    support_aware_ukeire: bool,
) -> RolloutWinValues {
    let concealed = state
        .hand
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect::<Vec<_>>();
    let evaluator = HandEvaluator::new(concealed.clone(), state.melds.clone());
    let waits = evaluator.get_waits_u8();
    let mut ron = ProjectedWinScoreDistribution::default();
    let mut tsumo = ProjectedWinScoreDistribution::default();
    let mut total = 0.0;
    let mut ron_total = 0.0;
    let mut tsumo_total = 0.0;
    for wait in waits {
        let remaining = (decision.attack_live_copies(usize::from(wait))
            - f64::from(state.future_seen[usize::from(wait)]))
        .max(0.0);
        if remaining <= 0.01 {
            continue;
        }
        let tile = representative_non_red_tile(wait);
        let ron_wait = projected_win_score_distribution_for_hand(
            observation,
            decision,
            &concealed,
            &state.melds,
            &state.future_seen,
            tile,
            ActionType::Ron,
            state.assumed_riichi,
        );
        let tsumo_wait = projected_win_score_distribution_for_hand(
            observation,
            decision,
            &concealed,
            &state.melds,
            &state.future_seen,
            tile,
            ActionType::Tsumo,
            state.assumed_riichi,
        );
        if let Some(wait_distribution) = ron_wait {
            ron.score_mass
                .add_scaled(&wait_distribution.score_mass, remaining);
            ron.expected_ura_han += remaining * wait_distribution.expected_ura_han;
            ron.any_ura_probability += remaining * wait_distribution.any_ura_probability;
            ron.ura_score_increase_probability +=
                remaining * wait_distribution.ura_score_increase_probability;
            ron.ura_no_point_change_probability +=
                remaining * wait_distribution.ura_no_point_change_probability;
            ron_total += remaining;
        }
        if let Some(wait_distribution) = tsumo_wait {
            tsumo
                .score_mass
                .add_scaled(&wait_distribution.score_mass, remaining);
            tsumo.expected_ura_han += remaining * wait_distribution.expected_ura_han;
            tsumo.any_ura_probability += remaining * wait_distribution.any_ura_probability;
            tsumo.ura_score_increase_probability +=
                remaining * wait_distribution.ura_score_increase_probability;
            tsumo.ura_no_point_change_probability +=
                remaining * wait_distribution.ura_no_point_change_probability;
            tsumo_total += remaining;
        }
        total += remaining;
    }
    if !support_aware_ukeire {
        if total <= 0.01 {
            return RolloutWinValues::default();
        }
        ron.score_mass.scale(1.0 / total);
        tsumo.score_mass.scale(1.0 / total);
        ron.expected_ura_han /= total;
        ron.any_ura_probability /= total;
        ron.ura_score_increase_probability /= total;
        ron.ura_no_point_change_probability /= total;
        tsumo.expected_ura_han /= total;
        tsumo.any_ura_probability /= total;
        tsumo.ura_score_increase_probability /= total;
        tsumo.ura_no_point_change_probability /= total;
        return RolloutWinValues { ron, tsumo };
    }
    if ron_total > 0.01 {
        ron.score_mass.scale(1.0 / ron_total);
        ron.expected_ura_han /= ron_total;
        ron.any_ura_probability /= ron_total;
        ron.ura_score_increase_probability /= ron_total;
        ron.ura_no_point_change_probability /= ron_total;
    }
    if tsumo_total > 0.01 {
        tsumo.score_mass.scale(1.0 / tsumo_total);
        tsumo.expected_ura_han /= tsumo_total;
        tsumo.any_ura_probability /= tsumo_total;
        tsumo.ura_score_increase_probability /= tsumo_total;
        tsumo.ura_no_point_change_probability /= tsumo_total;
    }
    RolloutWinValues { ron, tsumo }
}

fn rollout_tsumo_value(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
    draw_tile: u8,
) -> Option<ProjectedWinScoreDistribution> {
    let concealed = state
        .hand
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect::<Vec<_>>();
    projected_win_score_distribution_for_hand(
        observation,
        decision,
        &concealed,
        &state.melds,
        &state.future_seen,
        draw_tile,
        ActionType::Tsumo,
        state.assumed_riichi,
    )
}

fn rollout_effective_live_copies(
    hand: &[u32],
    shanten: i32,
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
) -> f64 {
    if shanten < 0 {
        return 0.0;
    }
    let shanten_after_draws = decision
        .batch_draw_shanten_enabled
        .then(|| calculate_shanten_after_draws(hand));
    let coherent_live = coherent_rollout_live(state, decision);
    (0..34usize)
        .filter_map(|tile_type| {
            let live = coherent_live.as_ref().map_or_else(
                || {
                    (decision.attack_live_copies(tile_type)
                        - f64::from(state.future_seen[tile_type]))
                    .max(0.0)
                },
                |live| live[tile_type],
            );
            if live <= 0.01 {
                return None;
            }
            // A synthetic rollout may retain four copies of a type while its
            // public-visible array still has a stale count.  Do not call the
            // shanten table with an impossible fifth copy.
            if hand
                .iter()
                .filter(|&&tile| (tile / 4) as usize == tile_type)
                .count()
                >= 4
            {
                return None;
            }
            let improved = shanten_after_draws.as_ref().map_or_else(
                || {
                    let mut next = hand.to_vec();
                    next.push(u32::from(representative_non_red_tile(tile_type as u8)));
                    calculate_shanten(&next)
                },
                |values| values[tile_type],
            );
            (improved < shanten).then_some(live)
        })
        .sum()
}

/// Candidate-only legality projection for a synthetic rollout discard.
///
/// `rollout_effective_live_copies` is intentionally frozen for the product
/// branch: it answers the structural question "does this draw lower
/// shanten?".  That answer is not sufficient once a rollout has reached
/// tenpai, however.  A self-river wait is permanently furiten for ron, a
/// structurally complete hand can still be without yaku, and a wait can be
/// physically exhausted.  H228 therefore asks the same legal-win helpers
/// used by the real action evaluator before allowing a tenpai synthetic
/// continuation to compete.  One-shanten inner branches remain on the cheap
/// structural path; the full legal continuation projection is reserved for
/// the actual/root evaluator.
///
/// The tuple is `(own_draw_progress_copies, ron_copies, conditional_points)`;
/// ron copies are deliberately kept as a separate terminal route and are
/// never added to own-draw progress.  The point value uses the same normalized
/// units as `projected_tenpai_value`.  `None` means that the synthetic route
/// has no legal ron or tsumo completion and must not win merely because its
/// raw ukeire is large.
fn support_aware_rollout_discard_metrics(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    hand: &[u32],
    discarded: u8,
    shanten: i32,
    decision: &CpuDecisionContext,
) -> Option<(f64, f64, f64)> {
    support_aware_rollout_discard_metrics_for_mode(
        observation,
        state,
        hand,
        discarded,
        shanten,
        decision,
        support_aware_rollout_legality_enabled(),
    )
}

fn support_aware_rollout_discard_metrics_for_mode(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    hand: &[u32],
    discarded: u8,
    shanten: i32,
    decision: &CpuDecisionContext,
    support_aware: bool,
) -> Option<(f64, f64, f64)> {
    // The inner rollout is intentionally kept cheap.  At one shanten the
    // full all-draw/all-continuation projection belongs to the actual/root
    // evaluator below; invoking it for every synthetic discard made H228
    // slower than the frozen policy without improving its terminal signal.
    // Once a sampled route actually reaches tenpai, the shanten==0 branch
    // applies the legal wait/ron/tsumo correction directly.
    if !support_aware || shanten != 0 {
        return None;
    }

    let player = observation.player_id as usize;
    let mut projected = observation.clone();
    projected.hands[player] = hand.to_vec();
    projected.melds[player] = state.melds.clone();
    projected.barrier_armed_players[player] = state.barrier_pending;
    projected.record_simulated_discard(player, u32::from(discarded));

    let mut projected_state = state.clone();
    projected_state.hand = hand.to_vec();
    projected_state.shanten = shanten;
    projected_state.current_discard_type = discarded / 4;
    // The discard happened in this synthetic branch.  Keeping this bit is
    // essential: `rollout_wait_profile` checks both the real river and future
    // simulated furiten markers.
    projected_state.record_furiten_discard(usize::from(discarded / 4));

    let profile = rollout_wait_profile(&projected, &projected_state, decision)?;
    if profile.tsumo_live_copies + profile.ron_public_copies <= 0.01 {
        return None;
    }
    let value = support_aware_tenpai_conditional_value_with_future_seen(
        &projected,
        hand,
        profile,
        decision,
        &projected_state.future_seen,
    )?;
    Some((profile.tsumo_live_copies, profile.ron_public_copies, value))
}

fn rollout_has_public_live_wait(
    hand: &[u32],
    melds: &[Meld],
    future_seen: &[u8; 34],
    decision: &CpuDecisionContext,
) -> bool {
    let concealed = hand
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect::<Vec<_>>();
    HandEvaluator::new(concealed, melds.to_vec())
        .get_waits_u8()
        .into_iter()
        .any(|wait| {
            decision.public.public_remaining(usize::from(wait))
                - f64::from(future_seen[usize::from(wait)])
                > 0.01
        })
}

fn rollout_best_discard(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    after_draw: Vec<u32>,
    decision: &CpuDecisionContext,
    future_cycle: usize,
    folding: bool,
) -> Option<(Vec<u32>, u8, i32, f64)> {
    let wall = coherent_rollout_live(state, decision).map_or_else(
        || {
            (decision.public.live_wall_total
                - state
                    .future_seen
                    .iter()
                    .map(|&count| f64::from(count))
                    .sum::<f64>())
            .max(1.0)
        },
        |live| live.iter().sum::<f64>().max(1.0),
    );
    let mut seen = [false; 68];
    let mut best: Option<(Vec<u32>, u8, i32, f64)> = None;
    let graph_discard = shape_graph::suggested_discard(observation, state, &after_draw, decision);
    let mut continuation_candidates = Vec::new();
    let mut frozen_index = 0;
    let dead_wait_policy = dead_wait_rollout_policy_enabled();
    // The candidate inspects waits only for structural tenpai. The first
    // implementation queried all 34 draw types in every rollout state and was
    // too expensive; H123 is intentionally limited to the reported pure-dead
    // defect instead of broadening the rule to every zero-ukeire shanten.
    let current_progress_shanten = if dead_wait_policy
        && state.shanten == 0
        && !rollout_has_public_live_wait(&state.hand, &state.melds, &state.future_seen, decision)
    {
        public_progress_shanten_for_phase(state.shanten, 0, observation.tiles_remaining, true)
    } else {
        state.shanten
    };
    for index in 0..after_draw.len() {
        let discarded = after_draw[index];
        let tile_type = (discarded / 4) as usize;
        let variant = tile_type * 2 + usize::from(is_red_five(discarded));
        if seen[variant] {
            continue;
        }
        seen[variant] = true;
        let mut hand = after_draw.clone();
        let discarded = hand.remove(index) as u8;
        let shanten = calculate_shanten(&hand);
        let frozen_shanten_admissible = folding || dead_wait_policy || shanten <= state.shanten;
        if !frozen_shanten_admissible && graph_discard != Some(tile_type as u8) {
            continue;
        }
        let effective = rollout_effective_live_copies(&hand, shanten, state, decision);
        let progress_shanten = if dead_wait_policy
            && shanten == 0
            // `effective` has already performed the exact public live-copy
            // calculation for this hypothetical discard. Reusing it avoids a
            // second HandEvaluator wait enumeration in every rollout branch.
            && effective <= 0.01
        {
            public_progress_shanten_for_phase(shanten, 0, observation.tiles_remaining, true)
        } else {
            shanten
        };
        let frozen_progress_admissible = folding || progress_shanten <= current_progress_shanten;
        if !frozen_progress_admissible && graph_discard != Some(tile_type as u8) {
            continue;
        }
        let support_metrics = support_aware_rollout_discard_metrics(
            observation,
            state,
            &hand,
            discarded,
            shanten,
            decision,
        );
        // A candidate-only synthetic branch with no legal completion receives
        // zero legal progress/value, so raw ukeire cannot make it outrank a
        // real route.  It is still retained as a last-resort continuation
        // when every branch is dead; otherwise the rollout would incorrectly
        // terminate as exhaustive noten instead of carrying the hand forward.
        // The frozen path keeps its historical raw score byte-for-byte.
        let progress = (effective / wall).clamp(0.0, 1.0);
        let legal_progress = match support_metrics {
            Some((tsumo_copies, _, _)) => (tsumo_copies / wall).clamp(0.0, 1.0),
            None if support_aware_rollout_legality_enabled() && shanten == 0 => 0.0,
            None => progress,
        };
        let mut all_tiles = hand.clone();
        for meld in &state.melds {
            all_tiles.extend(meld.tiles.iter().map(|&tile| u32::from(tile)));
        }
        let closed = state.melds.iter().all(|meld| !meld.opened);
        let value = score_tile_value(observation, &all_tiles, closed);
        // Shanten remains an ordinal state label, not the terminal objective.
        // Within every state, the exact live-copy transition probability and
        // retained hand value decide the continuation; a dead tenpai receives
        // no automatic winning-wait credit.
        let stage = match progress_shanten {
            value if value <= 0 => 180.0,
            1 => 125.0,
            2 => 78.0,
            3 => 42.0,
            _ => 12.0,
        };
        // The first H028/H029 continuation used only a shanten stage, live
        // ukeire and a cheap value proxy here. That made the agent simulated
        // inside the rollout materially different from the actual Orbit
        // policy: future safety, defensive reserve and placement-aware axis
        // weights were absent. In later-turn validation this optimistic inner
        // policy repeatedly made a current discard look stronger, even though
        // the real continuation would not follow the forecast route.
        //
        // Re-evaluate the hypothetical next discard with the same base-policy
        // axes used at the table. Exact live-copy progress remains a small
        // independent term; shanten itself is still only an intermediate
        // state. This is deliberately calculated from the already validated
        // rollout hand instead of calling the exhaustive public-ukeire helper:
        // the latter is defined for a real observation, not a synthetic hand
        // several future draws away.
        let quality = if full_completion_policy_consistent_continuation_enabled() {
            let player = observation.player_id as usize;
            let mut future = observation.clone();
            future.hands[player] = after_draw.clone();
            future.melds[player] = state.melds.clone();
            future.tiles_remaining = future.tiles_remaining.saturating_sub(4);
            let persona = CpuPersona {
                id: "orbit-balanced",
                name: "オービット",
                style: "速度・打点・安全度を均等評価",
                speed_weight: 1.0,
                value_weight: 1.0,
                safety_weight: 1.0,
                call_weight: 1.0,
                placement_weight: 1.0,
            };
            let speed_copies = support_metrics.map_or_else(
                || {
                    if support_aware_rollout_legality_enabled() && shanten == 0 {
                        0.0
                    } else {
                        effective
                    }
                },
                |(draw_copies, _, _)| draw_copies,
            );
            let speed = speed_score(&hand, progress_shanten, speed_copies.round() as i32);
            let value = support_metrics.map_or_else(
                || {
                    if support_aware_rollout_legality_enabled() && shanten == 0 {
                        0.0
                    } else {
                        value_score(&future, &hand)
                    }
                },
                |(_, _, legal_value)| legal_value,
            );
            let risk_cost = discard_risk_cost(&future, discarded as u8, decision);
            let risk_scale = push_fold_risk_scale(&future, progress_shanten, value);
            let weights = discard_axis_weights(&future, persona, progress_shanten, value, decision);
            let safety_reserve =
                safety_reserve_score(&future, &hand, &decision.public.visible_counts);
            let shanten_discipline = -f64::from(progress_shanten.max(0)) * 14.0;
            let value_coefficient = match progress_shanten {
                value if value <= 1 => 0.62,
                2 => 0.52,
                _ => 0.42,
            };
            let policy_utility = (speed + shanten_discipline) * weights.speed
                + value * value_coefficient * weights.value
                - risk_cost * risk_scale * weights.safety
                + safety_reserve * 0.08 * weights.safety
                + lone_non_value_honor_discard_bonus(&future, discarded / 4)
                + isolated_terminal_discard_bonus(&future, discarded / 4);
            policy_utility + legal_progress * 35.0
        } else {
            let value = support_metrics.map_or(
                if support_aware_rollout_legality_enabled() && shanten == 0 {
                    0.0
                } else {
                    value
                },
                |(_, _, legal_value)| legal_value,
            );
            stage + legal_progress * 120.0 + value * 0.24
        };
        let replace = frozen_shanten_admissible
            && frozen_progress_admissible
            && best.as_ref().is_none_or(|current| {
                quality
                    .total_cmp(&current.3)
                    .then_with(|| current.2.cmp(&shanten))
                    == Ordering::Greater
            });
        if replace {
            if decision.abstract_mode.safety || folding || graph_discard.is_some() {
                frozen_index = continuation_candidates.len();
            }
            best = Some((hand.clone(), discarded, shanten, quality));
        }
        if decision.abstract_mode.safety || folding || graph_discard.is_some() {
            continuation_candidates.push(abstract_planning::Continuation {
                hand,
                discard: discarded,
                shanten,
                quality,
                effective,
                value,
            });
        }
    }
    if !folding && graph_discard.is_some() {
        decision
            .abstract_counters
            .borrow_mut()
            .shape_advice_available += 1;
    }
    // Use the same bounded graph policy inside the terminal forecast. The
    // structural policy cannot override folding, lose retained value, or
    // increase the current modeled discard risk. Prefer a non-red copy.
    if !folding
        && let Some(discard_type) = graph_discard
        && let Some(frozen) = continuation_candidates.get(frozen_index)
        && let Some(index) = continuation_candidates
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                c.discard / 4 == discard_type
                    && c.shanten <= frozen.shanten + 1
                    && c.value + 1e-9 >= frozen.value
                    && discard_risk_cost(observation, c.discard, decision)
                        <= discard_risk_cost(observation, frozen.discard, decision) + 1e-9
            })
            .min_by_key(|(_, c)| is_red_five(u32::from(c.discard)))
            .map(|(i, _)| i)
    {
        decision.abstract_counters.borrow_mut().shape_advice_used += 1;
        let selected = continuation_candidates.swap_remove(index);
        return Some((
            selected.hand,
            selected.discard,
            selected.shanten,
            selected.quality,
        ));
    }
    if !folding && graph_discard.is_some() {
        decision.abstract_counters.borrow_mut().shape_advice_guarded += 1;
    }
    if (decision.abstract_mode.safety || folding) && !continuation_candidates.is_empty() {
        let selected = if folding {
            abstract_planning::resolve_fold(
                observation,
                decision,
                &continuation_candidates,
                future_cycle,
            )
        } else {
            abstract_planning::resolve_safety(
                observation,
                decision,
                &continuation_candidates,
                frozen_index,
                future_cycle,
            )
        };
        let selected = continuation_candidates.swap_remove(selected);
        return Some((
            selected.hand,
            selected.discard,
            selected.shanten,
            selected.quality,
        ));
    }
    best
}

fn sampled_rollout_call(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
    cycle: usize,
    quantile: f64,
) -> Option<RolloutCallOption> {
    // Exact upper bound: if no possible call can pass this sample, skip
    // evaluating its after-call discards. Search budget and sampling stay fixed.
    if quantile >= rollout_call_probability_upper_bound(observation, state, decision, cycle) {
        return None;
    }
    let options = rollout_call_options(observation, state, decision, cycle);
    if options.is_empty() {
        return None;
    }
    let no_call = options
        .iter()
        .fold(1.0, |remaining, option| remaining * (1.0 - option.hazard));
    let any_call = (1.0 - no_call).clamp(0.0, 1.0);
    if quantile >= any_call || any_call <= 1.0e-12 {
        return None;
    }
    let weights = options
        .iter()
        .map(|option| option.hazard)
        .collect::<Vec<_>>();
    let total = weights.iter().sum::<f64>();
    let target = (quantile / any_call).clamp(0.0, 1.0 - f64::EPSILON) * total;
    let mut cumulative = 0.0;
    for (option, weight) in options.into_iter().zip(weights) {
        cumulative += weight;
        if target < cumulative {
            return Some(option);
        }
    }
    None
}

fn rollout_call_probability_upper_bound(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
    cycle: usize,
) -> f64 {
    let player = observation.player_id as usize;
    let discard_number = observation.discards[player].len().saturating_add(cycle);
    let phase = match discard_number {
        0..=3 => 0,
        4..=7 => 1,
        8..=11 => 2,
        _ => 3,
    };
    let mut counts = [0u8; 34];
    for &tile in &state.hand {
        counts[(tile / 4) as usize] += 1;
    }
    let value_honor_only = full_completion_value_honor_calls_only();
    let include_chi = !value_honor_only;
    let mut no_call_lower_bound = 1.0;
    for tile_type in 0..34u8 {
        if value_honor_only && !is_value_honor_for(observation, player, tile_type) {
            continue;
        }
        let pon_possible = counts[usize::from(tile_type)] >= 2;
        let chi_possible = include_chi && tile_type < 27 && {
            let rank = tile_type % 9;
            let tile = usize::from(tile_type);
            (rank >= 2 && counts[tile - 2] > 0 && counts[tile - 1] > 0)
                || (rank >= 1 && rank <= 7 && counts[tile - 1] > 0 && counts[tile + 1] > 0)
                || (rank <= 6 && counts[tile + 1] > 0 && counts[tile + 2] > 0)
        };
        if !pon_possible && !chi_possible {
            continue;
        }
        let remaining = (decision.public.public_remaining(usize::from(tile_type))
            - f64::from(state.future_seen[usize::from(tile_type)]))
        .max(0.0);
        if remaining <= 0.01 {
            continue;
        }
        // A successful option is a subset of a structurally possible one:
        // legality, yaku and shanten improvement can only remove it. When
        // both calls are structurally possible, retain the larger hazard
        // even if only one eventually survives. Multiplying the remaining
        // no-call probabilities gives a lower bound on the exact no-call
        // probability, hence an upper bound on any call.
        let category = rollout_call_category(tile_type);
        let pon_per_copy = CALL_ANY_OPPONENT_PER_COPY[phase][category];
        let chi_per_copy = CALL_UPSTREAM_PER_COPY[phase][category];
        let per_copy = match (pon_possible, chi_possible) {
            (true, true) => pon_per_copy.max(chi_per_copy),
            (true, false) => pon_per_copy,
            (false, true) => chi_per_copy,
            (false, false) => unreachable!(),
        };
        no_call_lower_bound *= (1.0 - per_copy).powf(remaining);
    }
    if no_call_lower_bound == 1.0 {
        0.0
    } else {
        (1.0 - no_call_lower_bound + 1.0e-9).clamp(0.0, 1.0)
    }
}

fn rollout_call_options(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
    cycle: usize,
) -> Vec<RolloutCallOption> {
    let player = observation.player_id as usize;
    let discard_number = observation.discards[player].len().saturating_add(cycle);
    let phase = match discard_number {
        0..=3 => 0,
        4..=7 => 1,
        8..=11 => 2,
        _ => 3,
    };
    let mut result = Vec::new();
    let value_honor_only = full_completion_value_honor_calls_only();
    for tile_type in 0..34u8 {
        if value_honor_only && !is_value_honor_for(observation, player, tile_type) {
            continue;
        }
        let remaining = (decision.public.public_remaining(usize::from(tile_type))
            - f64::from(state.future_seen[usize::from(tile_type)]))
        .max(0.0);
        if remaining <= 0.01 {
            continue;
        }
        let pon = rollout_call_option(
            observation,
            state,
            decision,
            tile_type,
            ActionType::Pon,
            cycle,
        );
        let chi = (!value_honor_only)
            .then(|| {
                rollout_call_option(
                    observation,
                    state,
                    decision,
                    tile_type,
                    ActionType::Chi,
                    cycle,
                )
            })
            .flatten();
        let (mut option, per_copy) = match (pon, chi) {
            (Some(pon), Some(chi)) => {
                let best = if pon.quality >= chi.quality { pon } else { chi };
                (
                    best,
                    CALL_ANY_OPPONENT_PER_COPY[phase][rollout_call_category(tile_type)],
                )
            }
            (Some(pon), None) => (
                pon,
                CALL_ANY_OPPONENT_PER_COPY[phase][rollout_call_category(tile_type)],
            ),
            (None, Some(chi)) => (
                chi,
                CALL_UPSTREAM_PER_COPY[phase][rollout_call_category(tile_type)],
            ),
            (None, None) => continue,
        };
        option.hazard = (1.0 - (1.0 - per_copy).powf(remaining)).clamp(0.0, 1.0);
        result.push(option);
    }
    result
}

fn rollout_call_category(tile_type: u8) -> usize {
    if tile_type < 27 {
        usize::from(tile_type % 9)
    } else {
        9
    }
}

fn rollout_call_option(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    decision: &CpuDecisionContext,
    tile_type: u8,
    action_type: ActionType,
    cycle: usize,
) -> Option<RolloutCallOption> {
    let mut candidates = Vec::new();
    match action_type {
        ActionType::Pon => {
            let consumed = state
                .hand
                .iter()
                .filter(|&&tile| tile / 4 == u32::from(tile_type))
                .take(2)
                .map(|&tile| tile as u8)
                .collect::<Vec<_>>();
            if consumed.len() == 2 {
                candidates.push(consumed);
            }
        }
        ActionType::Chi if tile_type < 27 => {
            let suit_start = tile_type / 9 * 9;
            let rank = tile_type % 9;
            for start in rank.saturating_sub(2)..=rank.min(6) {
                let sequence = [
                    suit_start + start,
                    suit_start + start + 1,
                    suit_start + start + 2,
                ];
                let mut consumed = Vec::new();
                for needed in sequence.into_iter().filter(|&kind| kind != tile_type) {
                    let Some(&tile) = state
                        .hand
                        .iter()
                        .find(|&&tile| tile / 4 == u32::from(needed))
                    else {
                        consumed.clear();
                        break;
                    };
                    consumed.push(tile as u8);
                }
                if consumed.len() == 2 {
                    candidates.push(consumed);
                }
            }
        }
        _ => return None,
    }

    candidates
        .into_iter()
        .filter_map(|consumed| {
            let called = representative_non_red_tile(tile_type);
            let action = Action::new(
                action_type,
                Some(called),
                consumed.clone(),
                Some((observation.player_id + 3) % 4),
            );
            let mut future = observation.clone();
            let player = observation.player_id as usize;
            future.hands[player] = state.hand.clone();
            future.melds[player] = state.melds.clone();
            if call_yaku_path_penalty(&future, &action) >= 1_000.0 {
                return None;
            }
            let mut after_call = state.hand.clone();
            for tile in &consumed {
                remove_tile(&mut after_call, *tile);
            }
            let meld_type = if action_type == ActionType::Pon {
                MeldType::Pon
            } else {
                MeldType::Chi
            };
            let mut meld_tiles = consumed;
            meld_tiles.push(called);
            let mut call_state = state.clone();
            call_state
                .melds
                .push(Meld::new(meld_type, meld_tiles, true, -1, Some(called)));
            let (hand, discarded, shanten, quality) =
                rollout_best_discard(observation, &call_state, after_call, decision, cycle, false)?;
            (shanten < state.shanten).then_some(RolloutCallOption {
                hand,
                melds: call_state.melds,
                shanten,
                discard_type: discarded / 4,
                called_type: tile_type,
                hazard: 0.0,
                quality,
            })
        })
        .max_by(|left, right| left.quality.total_cmp(&right.quality))
}

/// D026's corrected 44-seed baseline places deal-ins at roughly 18% of
/// non-self-win hand endings.  Candidate tile danger moves that empirical base
/// within a bounded range; it does not change the calibrated total opponent-win
/// hazard.  H028 keeps this split explicit so it can later be replaced by the
/// opponent-specific discard/ron model without changing the state machine.
fn rollout_deal_in_share(
    observation: &Observation,
    discard_type: u8,
    decision: &CpuDecisionContext,
) -> f64 {
    let danger = discard_danger(observation, discard_type, decision) / 100.0;
    (0.08 + danger * 0.20).clamp(0.08, 0.28)
}

/// H029 replaces H028's table-wide danger scalar with a public-state forecast
/// for each opponent.  Tenpai probability is frozen from H012's held-out
/// calibration by meld count and future turn; the candidate tile then changes
/// only the conditional wait exposure.  The calibrated opponent-win hazard is
/// still owned by `completion_cycle_calibration`, so this function only splits
/// that terminal mass into direct deal-in versus somebody else's win.
fn rollout_deal_in_distribution(
    observation: &Observation,
    discard_type: u8,
    future_cycle: usize,
    decision: &CpuDecisionContext,
) -> (f64, [f64; 4]) {
    rollout_deal_in_distribution_with_mode(
        observation,
        discard_type,
        future_cycle,
        decision,
        full_completion_opponent_continuation_enabled(),
    )
}

/// Public-state probability that the tile being discarded is a ron tile now.
/// A declared riichi uses the held-out H093/H094 type-level calibration. For a
/// non-riichi hand, public tenpai probability is multiplied by the same
/// normalized wait support and a transparent yaku-availability shrinkage.
/// Opponents are combined as a union; target shares only allocate that mass.
fn rollout_direct_ron_distribution(
    observation: &Observation,
    discard_type: u8,
    future_cycle: usize,
    decision: &CpuDecisionContext,
) -> (f64, [f64; 4]) {
    let player = observation.player_id as usize;
    let mut target_risk = [0.0; 4];
    let mut no_ron = 1.0;
    for target in 0..4 {
        if target == player {
            continue;
        }
        let discarded = genbutsu_types_against_at(observation, target, future_cycle == 0)
            [usize::from(discard_type)];
        if discarded {
            continue;
        }
        let declared_riichi = observation.riichi_declared[target];
        let risk = if declared_riichi {
            let total_support = decision.ron_wait_support_total(observation, target);
            if total_support <= f64::EPSILON {
                0.0
            } else {
                let support = decision.opponent_beliefs.wait_support[target]
                    [usize::from(discard_type)]
                .max(0.0);
                if support <= f64::EPSILON {
                    0.0
                } else {
                    (2.0 * support / total_support).clamp(0.001, 0.95)
                }
            }
        } else {
            let total_support = decision.ron_wait_support_total(observation, target);
            let wait_probability = if total_support <= f64::EPSILON {
                0.0
            } else {
                let support = decision.opponent_beliefs.wait_support[target]
                    [usize::from(discard_type)]
                .max(0.0);
                if support <= f64::EPSILON {
                    0.0
                } else {
                    (2.0 * support / total_support).clamp(0.001, 0.35)
                }
            };
            let yaku_availability = if observation.melds[target].is_empty() {
                0.45
            } else {
                0.80
            };
            decision.public_tenpai_probability(observation, target, future_cycle)
                * wait_probability
                * yaku_availability
        }
        .clamp(0.0, 0.95);
        let risk = risk
            * direct_ron_target_confidence_multiplier(
                declared_riichi,
                decision.attack_inference_confidences[target],
                explainable_unified_direct_ron_non_riichi_confidence_weighted(),
            );
        target_risk[target] = risk;
        no_ron *= 1.0 - risk;
    }
    let any_ron = (1.0 - no_ron).clamp(0.0, 0.95);
    let total = target_risk.iter().sum::<f64>();
    let shares = if total <= 1.0e-12 {
        [0.0; 4]
    } else {
        target_risk.map(|risk| risk / total)
    };
    (any_ron, shares)
}

fn rollout_deal_in_distribution_with_mode(
    observation: &Observation,
    discard_type: u8,
    future_cycle: usize,
    decision: &CpuDecisionContext,
    opponent_continuation: bool,
) -> (f64, [f64; 4]) {
    let player = observation.player_id as usize;
    if !opponent_continuation {
        let share = rollout_deal_in_share(observation, discard_type, decision);
        let mut targets = [0.0; 4];
        for (target, probability) in targets.iter_mut().enumerate() {
            if target != player {
                *probability = 1.0 / 3.0;
            }
        }
        return (share, targets);
    }

    let mut target_risk = [0.0; 4];
    let mut no_target_wait = 1.0;
    for target in 0..4 {
        if target == player {
            continue;
        }
        let tenpai = decision.public_tenpai_probability(observation, target, future_cycle);
        let wait_exposure = tile_danger_against(
            observation,
            target,
            discard_type,
            &decision.public.visible_counts,
            decision,
        ) / 100.0;
        let risk = (tenpai * wait_exposure).clamp(0.0, 1.0);
        target_risk[target] = risk;
        no_target_wait *= 1.0 - risk;
    }

    let any_target_wait = (1.0 - no_target_wait).clamp(0.0, 1.0);
    let total_risk = target_risk.iter().sum::<f64>();
    if total_risk <= 1.0e-12 {
        return (0.0, [0.0; 4]);
    }
    let target_shares = target_risk.map(|risk| risk / total_risk);
    (
        (0.08 + any_target_wait * 0.20).clamp(0.0, 0.28),
        target_shares,
    )
}

/// Public-state tenpai estimate used consistently by immediate ron risk,
/// continuation rollouts, exhaustive-draw scoring, and call sequencing.
///
/// The ordered read adjusts current odds once. Subsequent turns retain
/// the prior's progress curve, without recounting the same hand change.
pub(crate) fn calibrated_public_tenpai_probability(
    observation: &Observation,
    target: usize,
    future_cycle: usize,
) -> f64 {
    calibrated_public_tenpai_probability_for_capability(observation, target, future_cycle, true)
}

fn calibrated_public_tenpai_probability_for_capability(
    observation: &Observation,
    target: usize,
    future_cycle: usize,
    uses_scene_understanding: bool,
) -> f64 {
    let legacy_future = legacy_public_tenpai_probability(observation, target, future_cycle);
    if !uses_scene_understanding
        || !crate::river_read::applies(observation, target)
        || observation.riichi_declared.get(target) == Some(&true)
    {
        return legacy_future;
    }
    let prior = legacy_public_tenpai_probability(observation, target, 0);
    let current = crate::river_read::read(observation, target, prior).probability;
    advance_public_tenpai_probability(observation, target, current, future_cycle)
}

fn advance_public_tenpai_probability(
    observation: &Observation,
    target: usize,
    current: f64,
    future_cycle: usize,
) -> f64 {
    if future_cycle == 0 || observation.riichi_declared.get(target) == Some(&true) {
        return current;
    }
    let legacy_current = legacy_public_tenpai_probability(observation, target, 0);
    let legacy_future = legacy_public_tenpai_probability(observation, target, future_cycle);
    let progress_offset = log_odds(legacy_future) - log_odds(legacy_current);
    logistic_probability(log_odds(current) + progress_offset)
}

fn legacy_public_tenpai_probability(
    observation: &Observation,
    target: usize,
    future_cycle: usize,
) -> f64 {
    if target >= 4 || target == observation.player_id as usize {
        return 0.0;
    }
    if observation.riichi_declared[target] {
        return 1.0;
    }
    let turn = observation.discards[target]
        .len()
        .saturating_add(future_cycle);
    let phase = match turn {
        0..=5 => 0,
        6..=8 => 1,
        9..=11 => 2,
        _ => 3,
    };
    match observation.melds[target].len() {
        0 => [0.005, 0.028, 0.055, 0.100][phase],
        1 => [0.044, 0.187, 0.414, 0.408][phase],
        2 => [0.163, 0.453, 0.553, 0.530][phase],
        _ => 0.780,
    }
}

fn log_odds(probability: f64) -> f64 {
    let bounded = probability.clamp(1.0e-9, 1.0 - 1.0e-9);
    (bounded / (1.0 - bounded)).ln()
}

fn logistic_probability(value: f64) -> f64 {
    if value >= 0.0 {
        1.0 / (1.0 + (-value).exp())
    } else {
        let exp = value.exp();
        exp / (1.0 + exp)
    }
}

/// Rates the escape routes still held after this discard. The immediate tile's
/// deal-in danger is evaluated separately; this score measures whether the
/// *remaining hand* can keep folding on later turns.
///
/// Both breadth and depth matter. Distinct common-safe tile types provide
/// alternatives if the threat changes, while duplicate safe copies can cover
/// consecutive turns. Using only the single safest type made this axis almost
/// a duplicate of the immediate-discard safety axis.
///
/// It is intentionally active only under an immediate threat: outside an
/// opponent riichi/open threat, hoarding genbutsu must not distort ordinary
/// efficiency.
fn safety_reserve_score(
    observation: &Observation,
    hand_after_discard: &[u32],
    visible: &[u8; 34],
) -> f64 {
    if !has_immediate_threat(observation) {
        return 0.0;
    }
    let mut copies = [0u8; 34];
    for &tile in hand_after_discard {
        copies[(tile / 4) as usize] = copies[(tile / 4) as usize].saturating_add(1);
    }
    let mut distinct_safety = copies
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .map(|(tile_type, _)| fast_defensive_safety(observation, tile_type as u8, visible))
        .collect::<Vec<_>>();
    distinct_safety.sort_by(|left, right| right.total_cmp(left));

    let mut copy_safety = copies
        .iter()
        .enumerate()
        .flat_map(|(tile_type, &count)| {
            std::iter::repeat_n(
                fast_defensive_safety(observation, tile_type as u8, visible),
                usize::from(count),
            )
        })
        .collect::<Vec<_>>();
    copy_safety.sort_by(|left, right| right.total_cmp(left));

    let breadth = weighted_top_scores(&distinct_safety, &[0.55, 0.18, 0.10]);
    let depth = weighted_top_scores(&copy_safety, &[0.08, 0.05, 0.025, 0.015]);
    (breadth + depth).clamp(0.0, 100.0)
}

fn weighted_top_scores(scores: &[f64], weights: &[f64]) -> f64 {
    scores
        .iter()
        .zip(weights)
        .map(|(score, weight)| score * weight)
        .sum()
}

/// Lightweight genbutsu/suji/wall estimate used only to value the escape tile
/// left in hand. Full deal-in/value inference remains in `discard_risk_cost`;
/// duplicating that expensive calculation for every retained tile would make a
/// CPU turn needlessly slow.
fn fast_defensive_safety(observation: &Observation, tile_type: u8, visible: &[u8; 34]) -> f64 {
    let mut found_threat = false;
    let mut safety: f64 = 100.0;
    for target in 0..4 {
        if target == observation.player_id as usize || threat_weight(observation, target) <= 0.0 {
            continue;
        }
        found_threat = true;
        let safe = genbutsu_types_against_at(observation, target, false);
        let discarded_types = (0u8..34)
            .filter(|&tile| safe[usize::from(tile)])
            .collect::<Vec<_>>();
        let against_target = if discarded_types.contains(&tile_type) {
            100.0
        } else if tile_type >= 27 {
            match visible[tile_type as usize] {
                4 => 97.0,
                3 => 92.0,
                2 => 76.0,
                1 => 58.0,
                _ => 42.0,
            }
        } else {
            let (suji, trap) = suji_status(observation, target, tile_type, &discarded_types);
            let suji_safety: f64 = match (suji, trap) {
                (SujiStatus::Full, false) => 72.0,
                (SujiStatus::Partial, false) => 58.0,
                (SujiStatus::Full | SujiStatus::Partial, true) => 46.0,
                (SujiStatus::None, _) => 28.0,
            };
            let wall_safety = (1.0 - sequence_wall_factor(tile_type, visible)) * 72.0;
            suji_safety.max(wall_safety)
        };
        safety = safety.min(against_target);
    }
    if found_threat { safety } else { 0.0 }
}

fn lone_non_value_honor_discard_bonus(observation: &Observation, tile_type: u8) -> f64 {
    if tile_type < 27 || has_immediate_threat(observation) {
        return 0.0;
    }
    let player = observation.player_id as usize;
    let copies = observation.hands[player]
        .iter()
        .filter(|&&tile| tile / 4 == u32::from(tile_type))
        .count();
    if copies != 1 || is_value_honor_for(observation, player, tile_type) {
        return 0.0;
    }
    benchmark_honor_discard_bonus()
}

fn benchmark_honor_discard_bonus() -> f64 {
    0.0
}

fn isolated_terminal_discard_bonus(observation: &Observation, tile_type: u8) -> f64 {
    if has_immediate_threat(observation) || !is_isolated_terminal(observation, tile_type) {
        return 0.0;
    }

    benchmark_terminal_discard_bonus()
}

fn is_isolated_terminal(observation: &Observation, tile_type: u8) -> bool {
    if tile_type >= 27 || !matches!(tile_type % 9, 0 | 8) {
        return false;
    }
    let player = observation.player_id as usize;
    let mut counts = [0u8; 34];
    for &tile in &observation.hands[player] {
        counts[(tile / 4) as usize] += 1;
    }
    if counts[tile_type as usize] != 1 {
        return false;
    }
    let support = if tile_type % 9 == 0 {
        [tile_type + 1, tile_type + 2]
    } else {
        [tile_type - 1, tile_type - 2]
    };
    support
        .iter()
        .all(|&neighbor| counts[neighbor as usize] == 0)
}

fn benchmark_terminal_discard_bonus() -> f64 {
    0.0
}

fn should_riichi(
    observation: &Observation,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> bool {
    let actions = observation.legal_actions_method();
    evaluate_riichi_decision(observation, &actions, persona, decision).choice
        == RiichiPolicyChoice::Declare
}

fn riichi_decision_rollout_count(decision: &CpuDecisionContext) -> usize {
    decision.capabilities.riichi_rollouts
}

fn evaluate_riichi_decision(
    observation: &Observation,
    actions: &[Action],
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> RiichiDecisionEvaluation {
    let mut evaluated = actions
        .iter()
        .filter(|action| action.action_type == ActionType::Discard)
        .map(|action| {
            (
                action,
                evaluate_discard(observation, action, persona, decision),
            )
        })
        .collect::<Vec<_>>();
    apply_two_step_progress_adjustment(observation, &mut evaluated);

    let best_tenpai = evaluated
        .iter()
        .copied()
        .filter(|(_, evaluation)| {
            evaluation.shanten == 0
                && (!dead_wait_progress_policy_enabled() || evaluation.ukeire > 0)
        })
        .max_by(|(_, left), (_, right)| left.utility.total_cmp(&right.utility));
    let best_rebuild = evaluated
        .iter()
        .copied()
        .filter(|(_, evaluation)| evaluation.shanten == 1)
        .max_by(|(_, left), (_, right)| {
            left.ukeire
                .cmp(&right.ukeire)
                .then_with(|| left.utility.total_cmp(&right.utility))
        });
    let Some((tenpai_action, tenpai_evaluation)) = best_tenpai else {
        return RiichiDecisionEvaluation {
            choice: RiichiPolicyChoice::Dama,
            riichi_over_dama: f64::NEG_INFINITY,
            riichi: FullCompletionProjection::default(),
            dama: FullCompletionProjection::default(),
            riichi_utility: f64::NEG_INFINITY,
            dama_utility: f64::NEG_INFINITY,
            tenpai_tile: None,
            rebuild_tile: None,
        };
    };

    let rollouts = riichi_decision_rollout_count(decision);
    // Common low-discrepancy samples make the difference attributable to the
    // declaration: both branches see the same public hidden-tile distribution.
    let dama = full_completion_after_discard_with_commitment(
        observation,
        tenpai_action,
        decision,
        false,
        rollouts,
        InitialTenpaiCommitment::Dama,
    );
    let riichi_commitment = if riichi_response_evidence_policy_enabled() {
        InitialTenpaiCommitment::RiichiEvidence
    } else {
        InitialTenpaiCommitment::Riichi
    };
    let riichi = full_completion_after_discard_with_commitment(
        observation,
        tenpai_action,
        decision,
        false,
        rollouts,
        riichi_commitment,
    );
    let dama_utility = full_completion_match_utility_with_declaration(
        observation,
        tenpai_action,
        decision,
        dama,
        false,
    );
    let riichi_utility = full_completion_match_utility_with_declaration(
        observation,
        tenpai_action,
        decision,
        riichi,
        true,
    );
    let riichi_over_dama = riichi_utility - dama_utility;

    let robust_riichi_over_dama: Option<f64> = None;
    let supported_riichi_over_dama =
        robust_riichi_over_dama.map_or(riichi_over_dama, |split| riichi_over_dama.min(split));

    let robust_riichi_evidence_margin = 0.0;

    let rebuild_candidate = best_rebuild.filter(|(_, rebuild)| {
        should_rebuild_bad_wait(observation.tiles_remaining, tenpai_evaluation, *rebuild)
    });
    let rebuild_projection = rebuild_candidate.map(|(action, _)| {
        full_completion_after_discard_with_commitment(
            observation,
            action,
            decision,
            full_completion_calls_enabled(),
            rollouts,
            InitialTenpaiCommitment::Automatic,
        )
    });
    let rebuild_utility =
        rebuild_candidate
            .zip(rebuild_projection)
            .map(|((action, _), projection)| {
                riichi_rebuild_match_utility(observation, action, decision, projection)
            });
    let rebuild_tile = rebuild_candidate.and_then(|(action, _)| action.tile);
    let best_ready_utility = dama_utility.max(riichi_utility);
    let choice = if rebuild_utility.is_some_and(|utility| utility > best_ready_utility)
        && !benchmark_lock_high_probability_ready_path(observation, riichi)
    {
        RiichiPolicyChoice::Rebuild
    } else if supported_riichi_over_dama
        > benchmark_riichi_minimum_advantage(observation, riichi).max(robust_riichi_evidence_margin)
    {
        RiichiPolicyChoice::Declare
    } else {
        RiichiPolicyChoice::Dama
    };

    RiichiDecisionEvaluation {
        choice,
        riichi_over_dama,
        riichi,
        dama,
        riichi_utility,
        dama_utility,
        tenpai_tile: tenpai_action.tile,
        rebuild_tile,
    }
}

fn riichi_declaration_evidence_margin(
    primary_advantage: f64,
    split_advantage: f64,
    riichi_win_probability: f64,
    primary_rollouts: usize,
    split_rollouts: usize,
) -> f64 {
    let loss = (1.0 - riichi_win_probability).clamp(0.0, 1.0);
    let sampling_variance = loss
        * (1.0 - loss)
        * (1.0 / primary_rollouts.max(1) as f64 + 1.0 / split_rollouts.max(1) as f64);
    let deposit_recovery_standard_error = 1_000.0 * sampling_variance.sqrt();
    (primary_advantage - split_advantage).abs() + deposit_recovery_standard_error
}

fn benchmark_lock_high_probability_ready_path(
    _observation: &Observation,
    _riichi: FullCompletionProjection,
) -> bool {
    false
}

fn benchmark_riichi_minimum_advantage(
    _observation: &Observation,
    _riichi: FullCompletionProjection,
) -> f64 {
    0.0
}

fn riichi_dama_commitment_enabled(
    observation: &Observation,
    decision: &CpuDecisionContext,
) -> bool {
    let enabled = decision.capabilities.riichi_dama_commitment;
    if !enabled {
        return false;
    }
    let within_calibrated_turns = observation
        .discards
        .iter()
        .map(Vec::len)
        .max()
        .is_none_or(|turn| turn <= 8);

    within_calibrated_turns
}

fn benchmark_transformer_promotes_riichi(
    _observation: &Observation,
    _current_action: &Action,
    _current_evaluation: DiscardEvaluation,
    _evaluation: RiichiDecisionEvaluation,
    _decision: &CpuDecisionContext,
) -> bool {
    false
}

fn should_rebuild_bad_wait(
    tiles_remaining: u8,
    tenpai: DiscardEvaluation,
    rebuild: DiscardEvaluation,
) -> bool {
    tiles_remaining >= 12
        && tenpai.ukeire <= 4
        && (tenpai.effective_types == 1
            || (dead_wait_progress_policy_enabled() && tenpai.ukeire == 0))
        && rebuild.ukeire >= 24
        && rebuild.ukeire >= tenpai.ukeire.saturating_mul(6)
        && (tenpai.value < 70.0 || rebuild.value >= tenpai.value - 12.0)
}

/// Compares a kan with the action the player would otherwise take.  Unlike the
/// previous fixed bonus, this constructs the post-kan hand and meld state, then
/// weights every publicly possible rinshan tile by the hidden-wall allocation.
/// The result is still a bounded heuristic, not a claimed win probability.
fn kan_evaluation(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Option<KanEvaluation> {
    if !matches!(
        action.action_type,
        ActionType::Ankan | ActionType::Kakan | ActionType::Daiminkan
    ) {
        return None;
    }

    let weights = decision_axis_weights(observation, persona);
    let baseline = kan_baseline_evaluation(observation, action, persona, decision)?;
    let after_declaration = observation_after_kan_declaration(observation, action)?;
    let projection = project_kan_rinshan_draws(&after_declaration, baseline, persona, decision)?;

    let shape_gain = (projection.expected_utility - baseline.utility).clamp(-28.0, 28.0);
    let dora_balance =
        expected_kan_dora_balance(&after_declaration, baseline.shanten, weights, decision);
    let chankan_penalty = if action.action_type == ActionType::Kakan {
        action.tile.map_or(0.0, |tile| {
            kakan_chankan_risk_cost(observation, tile, decision)
                * push_fold_risk_scale(observation, baseline.shanten, baseline.value)
                * weights.safety
                * 0.78
        })
    } else {
        0.0
    };
    let yaku_penalty = if action.action_type == ActionType::Daiminkan {
        call_yaku_path_penalty(observation, action)
    } else {
        0.0
    };
    let riichi_dora_penalty = kan_against_riichi_penalty(observation, baseline.shanten, weights);
    let ippatsu_adjustment = kan_ippatsu_adjustment(observation, weights);
    let placement_adjustment = kan_placement_adjustment(observation, weights);
    let daiminkan_commitment_penalty = if action.action_type == ActionType::Daiminkan
        && benchmark_daiminkan_commitment_enabled()
    {
        daiminkan_commitment_penalty(observation, baseline.shanten, weights)
    } else {
        0.0
    };
    let late_wall_penalty = kan_late_wall_penalty(
        observation.tiles_remaining,
        projection.rinshan_completion_share,
    );
    let declaration_cost = match action.action_type {
        // Ankan preserves menzen, but revealing a new dora is not free and the
        // fourth tile can have shape value before declaration.
        ActionType::Ankan => 3.5,
        // Kakan retains an already-open hand, but offers the added tile for ron.
        ActionType::Kakan => 2.0,
        // Daiminkan opens the hand, cancels ippatsu, and commits to an immediate
        // replacement draw/discard instead of the zero-risk pass branch.
        ActionType::Daiminkan => 6.0,
        _ => 0.0,
    };
    let utility = shape_gain + dora_balance + ippatsu_adjustment + placement_adjustment
        - chankan_penalty
        - riichi_dora_penalty
        - yaku_penalty
        - daiminkan_commitment_penalty
        - late_wall_penalty
        - declaration_cost
        + benchmark_unthreatened_kakan_bonus(observation, action, baseline.shanten)
        + benchmark_tenpai_kakan_bonus(observation, action, baseline.shanten);

    Some(KanEvaluation {
        utility,
        projected_shanten: projection.expected_shanten,
        projected_ukeire: projection.expected_ukeire,
        shape_gain,
        dora_balance,
        chankan_penalty,
        riichi_dora_penalty,
        yaku_penalty,
        ippatsu_adjustment,
        placement_adjustment,
        daiminkan_commitment_penalty,
        late_wall_penalty,
        rinshan_completion_share: projection.rinshan_completion_share,
    })
}

fn benchmark_unthreatened_kakan_bonus(
    _observation: &Observation,
    _action: &Action,
    _baseline_shanten: i32,
) -> f64 {
    0.0
}

fn benchmark_tenpai_kakan_bonus(
    _observation: &Observation,
    _action: &Action,
    _baseline_shanten: i32,
) -> f64 {
    0.0
}

fn kakan_chankan_risk_cost(
    observation: &Observation,
    tile: u8,
    decision: &CpuDecisionContext,
) -> f64 {
    // In the ordinary discard evaluator all four copies can be visible because
    // the candidate itself is still in our hand.  That does not make kakan
    // safe: the added tile leaves the hand and can complete an opponent's
    // sequence via chankan.  Remove only that physical tile before applying the
    // same public-threat model used for a real discard.
    let mut exposed = observation.clone();
    remove_tile(&mut exposed.hands[observation.player_id as usize], tile);
    discard_risk_cost(&exposed, tile, decision)
}

fn kan_against_riichi_penalty(
    observation: &Observation,
    baseline_shanten: i32,
    weights: AxisWeights,
) -> f64 {
    let player = observation.player_id as usize;
    let riichi_opponents = observation
        .riichi_declared
        .iter()
        .enumerate()
        .filter(|(target, declared)| *target != player && **declared)
        .count() as f64;
    if riichi_opponents == 0.0 {
        return 0.0;
    }
    // Even a genbutsu kakan is not free against riichi: the additional dora
    // indicator also creates another ura-dora condition for a hand already in
    // tenpai. Keep this separate from tile-specific chankan risk so the reason
    // remains visible in training output. A ready/riichi hand of our own gets a
    // smaller charge because it can use the same new indicator.
    let readiness = match baseline_shanten {
        value if value <= 0 => 3.0,
        1 => 5.0,
        _ => 7.0,
    };
    let own_riichi_discount = if observation.riichi_declared[player] {
        0.55
    } else {
        1.0
    };
    riichi_opponents * readiness * weights.safety * own_riichi_discount
}

fn kan_baseline_evaluation(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Option<DiscardEvaluation> {
    if matches!(action.action_type, ActionType::Ankan | ActionType::Kakan) {
        return best_discard_evaluation_for_hand(
            observation,
            persona,
            decision,
            observation.riichi_declared[observation.player_id as usize]
                .then_some(observation.drawn_tile)
                .flatten(),
        );
    }

    Some(kan_resting_hand_evaluation(observation, persona, decision))
}

fn kan_resting_hand_evaluation(
    observation: &Observation,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> DiscardEvaluation {
    let player = observation.player_id as usize;
    let hand = &observation.hands[player];
    let shanten = calculate_shanten(hand);
    let (ukeire, effective_types) =
        effective_tile_metrics_with_visible(hand, shanten, &decision.public.visible_counts);
    let speed = speed_score(hand, shanten, ukeire);
    let value = value_score(observation, hand);
    let safety_reserve = safety_reserve_score(observation, hand, &decision.public.visible_counts);
    let weights = discard_axis_weights(observation, persona, shanten, value, decision);
    let shanten_discipline = -f64::from(shanten.max(0)) * 14.0;
    let value_coefficient = match shanten {
        value if value <= 1 => 0.62,
        2 => 0.52,
        _ => 0.42,
    };
    DiscardEvaluation {
        utility: (speed + shanten_discipline) * weights.speed
            + value * value_coefficient * weights.value
            + safety_reserve * 0.08 * weights.safety,
        shanten,
        ukeire,
        effective_types,
        inferred_ukeire: f64::from(ukeire),
        value_access: 0.0,
        dora_access: 0.0,
        speed,
        value,
        danger: 0.0,
        safety_reserve,
        agari_ease: None,
    }
}

fn observation_after_kan_declaration(
    observation: &Observation,
    action: &Action,
) -> Option<Observation> {
    let player = observation.player_id as usize;
    let mut projected = observation.clone();
    let hand = &mut projected.hands[player];

    match action.action_type {
        ActionType::Ankan => {
            let tile_type = action
                .tile
                .or_else(|| action.consume_tiles.first().copied())?
                / 4;
            let before = hand.len();
            if action.consume_tiles.len() >= 4 {
                for &tile in action.consume_tiles.iter().take(4) {
                    remove_tile(hand, tile);
                }
            } else {
                for _ in 0..4 {
                    let tile = hand
                        .iter()
                        .find(|&&held| held / 4 == u32::from(tile_type))?;
                    let tile = u8::try_from(*tile).ok()?;
                    remove_tile(hand, tile);
                }
            }
            if before.saturating_sub(hand.len()) != 4 {
                return None;
            }
            let mut tiles = action.consume_tiles.clone();
            if tiles.len() < 4 {
                tiles = (0..4).map(|copy| tile_type * 4 + copy).collect();
            }
            projected.melds[player].push(Meld::new(MeldType::Ankan, tiles, false, -1, None));
        }
        ActionType::Kakan => {
            let tile = action.tile?;
            let before = hand.len();
            remove_tile(hand, tile);
            if before.saturating_sub(hand.len()) != 1 {
                return None;
            }
            let meld = projected.melds[player].iter_mut().find(|meld| {
                meld.meld_type == MeldType::Pon
                    && meld.tiles.first().is_some_and(|held| held / 4 == tile / 4)
            })?;
            meld.meld_type = MeldType::Kakan;
            meld.tiles.push(tile);
            meld.tiles.sort();
        }
        ActionType::Daiminkan => {
            let called = action.tile?;
            let before = hand.len();
            for &tile in action.consume_tiles.iter().take(3) {
                remove_tile(hand, tile);
            }
            if before.saturating_sub(hand.len()) != 3 {
                return None;
            }
            let mut tiles = action
                .consume_tiles
                .iter()
                .take(3)
                .copied()
                .collect::<Vec<_>>();
            tiles.push(called);
            tiles.sort();
            projected.melds[player].push(Meld::new(
                MeldType::Daiminkan,
                tiles,
                true,
                observation
                    .last_discard_player
                    .map_or(-1, |seat| seat as i8),
                Some(called),
            ));
        }
        _ => return None,
    }
    projected.drawn_tile = None;
    // A declared kan leaves a 3n+1 concealed hand (before the rinshan draw).
    // Malformed bridge/test observations must not reach the shanten tables,
    // whose compact lookup assumes a legal concealed-hand cardinality.
    if projected.hands[player].len() > 13 || projected.hands[player].len() % 3 != 1 {
        return None;
    }
    Some(projected)
}

fn project_kan_rinshan_draws(
    after_declaration: &Observation,
    _baseline: DiscardEvaluation,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Option<KanDrawProjection> {
    let player = after_declaration.player_id as usize;
    let projected_visible = public_visible_type_counts(after_declaration);
    let base_shanten = calculate_shanten(&after_declaration.hands[player]);
    let base_resting = kan_resting_hand_evaluation(after_declaration, persona, decision);
    let weights = discard_axis_weights(
        after_declaration,
        persona,
        base_resting.shanten,
        base_resting.value,
        decision,
    );
    let dead_wall_total: f64 = decision.opponent_beliefs.dead_wall_copies.iter().sum();
    let use_dead_wall = !strategy_first_policy_enabled() && dead_wall_total > 0.01;
    let mut total_weight = 0.0;
    let mut improvement_weight = 0.0;
    let mut completion_weight = 0.0;
    let mut forced_discard_danger = 0.0;

    for tile_type in 0..34usize {
        if projected_visible[tile_type] >= 4 {
            continue;
        }
        let weight = if use_dead_wall {
            decision.opponent_beliefs.dead_wall_copies[tile_type]
        } else {
            decision.public.public_remaining(tile_type)
        };
        if weight <= 0.001 {
            continue;
        }
        let draw = representative_non_red_tile(tile_type as u8);
        let mut hand_after_draw = after_declaration.hands[player].clone();
        hand_after_draw.push(u32::from(draw));
        total_weight += weight;

        let shanten_after_draw = calculate_shanten(&hand_after_draw);
        if shanten_after_draw < 0 {
            completion_weight += weight;
            continue;
        }
        if shanten_after_draw < base_shanten {
            improvement_weight += weight;
        } else {
            forced_discard_danger +=
                weight * discard_danger(after_declaration, tile_type as u8, decision);
        }
    }

    if total_weight <= 0.01 {
        return None;
    }
    let improvement_share = improvement_weight / total_weight;
    let completion_share = completion_weight / total_weight;
    let average_forced_danger = forced_discard_danger / total_weight;
    // A shanten-improving replacement draw has bounded speed value; a completed
    // rinshan branch is materially larger. These are shares of the calibrated
    // hidden-dead-wall allocation, not claims of an exact game win rate.
    let expected_utility = base_resting.utility
        + improvement_share * 12.0 * weights.speed
        + completion_share * (35.0 + base_resting.value * 0.20) * weights.value
        - average_forced_danger * 0.18 * weights.safety;
    Some(KanDrawProjection {
        expected_utility,
        expected_shanten: f64::from(base_shanten) - improvement_share,
        expected_ukeire: f64::from(base_resting.ukeire),
        rinshan_completion_share: completion_share,
    })
}

fn best_discard_evaluation_for_hand(
    observation: &Observation,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
    forced_discard: Option<u8>,
) -> Option<DiscardEvaluation> {
    let player = observation.player_id as usize;
    let actions = if let Some(tile) = forced_discard {
        vec![Action::new(
            ActionType::Discard,
            Some(tile),
            vec![],
            Some(observation.player_id),
        )]
    } else {
        let mut seen = [false; 136];
        observation.hands[player]
            .iter()
            .filter_map(|&tile| u8::try_from(tile).ok())
            .filter(|&tile| {
                let first = !seen[usize::from(tile)];
                seen[usize::from(tile)] = true;
                first
            })
            .map(|tile| {
                Action::new(
                    ActionType::Discard,
                    Some(tile),
                    vec![],
                    Some(observation.player_id),
                )
            })
            .collect::<Vec<_>>()
    };
    let requires_defense = requires_defensive_comparison(observation);
    let best = actions.iter().max_by(|left, right| {
        let (left_shanten, left_score) =
            kan_discard_preference(observation, left, persona, decision);
        let (right_shanten, right_score) =
            kan_discard_preference(observation, right, persona, decision);
        if !requires_defense && left_shanten != right_shanten {
            return right_shanten.cmp(&left_shanten);
        }
        left_score
            .total_cmp(&right_score)
            .then_with(|| right_shanten.cmp(&left_shanten))
    })?;
    Some(kan_discard_evaluation(observation, best, persona, decision))
}

fn kan_discard_preference(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> (i32, f64) {
    let Some(tile) = action.tile else {
        return (99, f64::NEG_INFINITY);
    };
    let mut hand = observation.hands[observation.player_id as usize].clone();
    remove_tile(&mut hand, tile);
    let shanten = calculate_shanten(&hand);
    let value = value_score(observation, &hand);
    let danger = discard_danger(observation, tile / 4, decision);
    let weights = discard_axis_weights(observation, persona, shanten, value, decision);
    let score = -f64::from(shanten.max(0)) * 14.0 * weights.speed + value * 0.48 * weights.value
        - danger * 0.18 * weights.safety;
    (shanten, score)
}

/// A kan branch needs hundreds of hypothetical discard comparisons. Reusing
/// the full production evaluator here would repeatedly run exact hand-value
/// and placement-risk distributions for states that never occur. This bounded
/// projection keeps the same observable axes while reserving the expensive
/// evaluator for the final real discard.
fn kan_discard_evaluation(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> DiscardEvaluation {
    let Some(tile) = action.tile else {
        return DiscardEvaluation {
            utility: f64::NEG_INFINITY,
            shanten: 99,
            ukeire: 0,
            effective_types: 0,
            inferred_ukeire: 0.0,
            value_access: 0.0,
            dora_access: 0.0,
            speed: 0.0,
            value: 0.0,
            danger: 100.0,
            safety_reserve: 0.0,
            agari_ease: None,
        };
    };
    let mut hand = observation.hands[observation.player_id as usize].clone();
    remove_tile(&mut hand, tile);
    let shanten = calculate_shanten(&hand);
    let (ukeire, effective_types) =
        effective_tile_metrics_with_visible(&hand, shanten, &decision.public.visible_counts);
    let speed = speed_score(&hand, shanten, ukeire);
    let value = value_score(observation, &hand);
    let danger = discard_danger(observation, tile / 4, decision);
    let weights = discard_axis_weights(observation, persona, shanten, value, decision);
    let value_coefficient = match shanten {
        value if value <= 1 => 0.62,
        2 => 0.52,
        _ => 0.42,
    };
    let utility = (speed - f64::from(shanten.max(0)) * 14.0) * weights.speed
        + value * value_coefficient * weights.value
        - danger * 0.18 * weights.safety;
    DiscardEvaluation {
        utility,
        shanten,
        ukeire,
        effective_types,
        inferred_ukeire: f64::from(ukeire),
        value_access: 0.0,
        dora_access: 0.0,
        speed,
        value,
        danger,
        safety_reserve: 0.0,
        agari_ease: None,
    }
}

fn expected_kan_dora_balance(
    after_declaration: &Observation,
    baseline_shanten: i32,
    weights: AxisWeights,
    decision: &CpuDecisionContext,
) -> f64 {
    let player = after_declaration.player_id as usize;
    let mut own_counts = [0.0; 34];
    for &tile in &after_declaration.hands[player] {
        own_counts[(tile / 4) as usize] += 1.0;
    }
    for meld in &after_declaration.melds[player] {
        for &tile in &meld.tiles {
            own_counts[usize::from(tile / 4)] += 1.0;
        }
    }

    let dead_wall_total: f64 = decision.opponent_beliefs.dead_wall_copies.iter().sum();
    let use_dead_wall = !strategy_first_policy_enabled() && dead_wall_total > 0.01;
    let indicator_total = if use_dead_wall {
        dead_wall_total
    } else {
        decision.public.public_unseen_total
    };
    if indicator_total <= 0.01 {
        return 0.0;
    }

    let own_readiness = match baseline_shanten {
        value if value <= 0 => 1.0,
        1 => 0.72,
        2 => 0.44,
        _ => 0.20,
    };
    let own_ura_factor = if after_declaration.riichi_declared[player] {
        1.75
    } else {
        1.0
    };
    let mut own_han = 0.0;
    let mut opponent_han = 0.0;
    for indicator in 0..34usize {
        let indicator_weight = if use_dead_wall {
            decision.opponent_beliefs.dead_wall_copies[indicator]
        } else {
            decision.public.public_remaining(indicator)
        } / indicator_total;
        if indicator_weight <= 0.0 {
            continue;
        }
        let dora = usize::from(next_dora_type(indicator as u8));
        own_han += indicator_weight * own_counts[dora] * own_readiness * own_ura_factor;
        for target in 0..4 {
            if target == player {
                continue;
            }
            let exposed = after_declaration.melds[target]
                .iter()
                .flat_map(|meld| &meld.tiles)
                .filter(|&&tile| usize::from(tile / 4) == dora)
                .count() as f64;
            let concealed = decision.opponent_beliefs.joint_opponent_counts[target][dora];
            let readiness = opponent_kan_dora_readiness(after_declaration, target);
            let ura_factor = if after_declaration.riichi_declared[target] {
                1.75
            } else {
                1.0
            };
            opponent_han += indicator_weight * (exposed + concealed) * readiness * ura_factor;
        }
    }

    (own_han * 5.0 * weights.value - opponent_han * 3.0 * weights.safety).clamp(-14.0, 12.0)
}

fn opponent_kan_dora_readiness(observation: &Observation, target: usize) -> f64 {
    if observation.riichi_declared[target] {
        return 1.0;
    }
    let river_phase = observation.discards[target].len().min(18) as f64 / 18.0;
    let open_progress = observation.melds[target].len().min(3) as f64 / 3.0;
    (0.12 + river_phase * 0.34 + open_progress * 0.34).clamp(0.12, 0.78)
}

fn kan_ippatsu_adjustment(observation: &Observation, weights: AxisWeights) -> f64 {
    let player = observation.player_id as usize;
    let opponent_cancellations = observation
        .ippatsu_available
        .iter()
        .enumerate()
        .filter(|(target, available)| *target != player && **available)
        .count() as f64;
    let own_cancellation = f64::from(observation.ippatsu_available[player]);
    opponent_cancellations * 3.0 * weights.safety - own_cancellation * 3.0 * weights.value
}

fn kan_placement_adjustment(observation: &Observation, weights: AxisWeights) -> f64 {
    let context = match_context(observation);
    let goal = placement_goal(&context);
    let phase = if goal.is_final_regular_hand {
        1.0
    } else {
        0.35
    };
    let adjustment = match goal.rank {
        0 => -4.0 * weights.safety,
        3 => match goal.direct_ron_points.unwrap_or(0) {
            ..=2_000 => -1.5 * weights.speed,
            2_001..=3_900 => 1.0 * weights.value,
            3_901..=8_000 => 4.0 * weights.value,
            8_001..=12_000 => 6.0 * weights.value,
            _ => 8.0 * weights.value,
        },
        _ => match goal.direct_ron_points.unwrap_or(0) {
            ..=3_900 => -0.5 * weights.speed,
            3_901..=8_000 => 1.5 * weights.value,
            _ => 3.0 * weights.value,
        },
    };
    adjustment * phase
}

fn daiminkan_commitment_penalty(
    observation: &Observation,
    resting_shanten: i32,
    weights: AxisWeights,
) -> f64 {
    let goal = placement_goal(&match_context(observation));
    // A placement requirement is not itself hand progress. In particular, a
    // far-away hand must not open the dead wall and give all opponents a new
    // dora merely because the player is last. Keep a smaller, independent
    // volatility charge for a leader; a genuinely strong immediate shape can
    // still overcome it through the rinshan projection.
    let readiness_scale = weights.speed.max(1.0);
    let readiness = match resting_shanten {
        value if value <= 0 => 0.0,
        1 => readiness_scale,
        2 => 4.0 * readiness_scale,
        value => (10.0 + f64::from(value - 3) * 4.0) * readiness_scale,
    };
    let placement_volatility = match goal.rank {
        0 => {
            (if goal.is_final_regular_hand {
                14.0
            } else {
                10.0
            }) * weights.safety
        }
        // Without a last-place comeback condition, Daiminkan must clear a
        // high bar: it gives all three opponents a new dora condition and
        // surrenders the zero-risk pass. Exceptionally large shape gain can
        // still overcome this charge.
        1 | 2 => 12.0 * weights.safety,
        _ => 0.0,
    };
    readiness + placement_volatility
}

fn benchmark_daiminkan_commitment_enabled() -> bool {
    true
}

fn kan_late_wall_penalty(tiles_remaining: u8, completion_share: f64) -> f64 {
    let base = match tiles_remaining {
        0..=4 => 4.0,
        5..=8 => 2.0,
        9..=12 => 0.75,
        _ => 0.0,
    };
    (base - completion_share * 12.0).max(0.0)
}

fn kan_training_summary(
    observation: &Observation,
    action: &Action,
    cached: Option<KanEvaluation>,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> String {
    let kind = match action.action_type {
        ActionType::Ankan => "暗槓",
        ActionType::Kakan => "加槓",
        ActionType::Daiminkan => "大明槓",
        _ => "槓",
    };
    let Some(evaluation) =
        cached.or_else(|| kan_evaluation(observation, action, persona, decision))
    else {
        return format!("{kind}後の状態を評価できないため見送ります");
    };
    let mut evidence = vec![format!(
        "槓後{:.1}向聴・受け入れ{:.1}枚相当",
        evaluation.projected_shanten, evaluation.projected_ukeire
    )];
    if evaluation.shape_gain.abs() >= 1.0 {
        evidence.push(if evaluation.shape_gain > 0.0 {
            "嶺上牌込みで手牌進行が改善".to_string()
        } else {
            "槓しない手順より手牌進行が低下".to_string()
        });
    }
    if evaluation.dora_balance.abs() >= 1.0 {
        evidence.push(if evaluation.dora_balance > 0.0 {
            "新ドラは自分側の価値が高い".to_string()
        } else {
            "新ドラは他家側の価値が高い".to_string()
        });
    }
    if evaluation.chankan_penalty >= 1.0 {
        evidence.push("加槓牌の槍槓危険を控除".to_string());
    }
    if evaluation.riichi_dora_penalty >= 1.0 {
        evidence.push("立直者へ新ドラ・裏ドラ条件を与える不利を控除".to_string());
    }
    if evaluation.yaku_penalty >= 1.0 {
        evidence.push("門前喪失後の役経路が不足".to_string());
    }
    if evaluation.ippatsu_adjustment.abs() >= 1.0 {
        evidence.push(if evaluation.ippatsu_adjustment > 0.0 {
            "他家の一発を消す価値あり".to_string()
        } else {
            "自分の一発消失を控除".to_string()
        });
    }
    if evaluation.placement_adjustment.abs() >= 1.0 {
        evidence.push(if evaluation.placement_adjustment > 0.0 {
            "必要打点条件で槓の価値が上昇".to_string()
        } else {
            "順位維持のため局面を荒らさない".to_string()
        });
    }
    if evaluation.daiminkan_commitment_penalty >= 1.0 {
        let goal = placement_goal(&match_context(observation));
        evidence.push(if evaluation.projected_shanten > 1.5 {
            "大明槓後も手が遠く新ドラ条件だけを増やす".to_string()
        } else if goal.rank == 0 {
            "トップ維持では大明槓の局面変動を控除".to_string()
        } else {
            "ラス条件がなければ他家へ新ドラを与える不利を重く見る".to_string()
        });
    }
    if evaluation.late_wall_penalty >= 1.0 {
        evidence.push("終盤で新ドラを活かす巡目が少ない".to_string());
    }
    if evaluation.rinshan_completion_share >= 0.08 {
        evidence.push("嶺上牌で即時完成する牌種が複数".to_string());
    }
    format!("{kind}: {}", evidence.join("・"))
}

fn call_utility(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> Option<f64> {
    let situation = persona_situation_axis_weights(&decision.public.match_context, persona);
    let weights = AxisWeights {
        speed: situation.speed * persona.speed_weight,
        value: situation.value * persona.value_weight,
        safety: situation.safety * persona.safety_weight,
    };
    if benchmark_legacy_kan_policy() {
        if action.action_type == ActionType::Ankan {
            return Some(
                if has_immediate_threat(observation) && weights.safety > weights.speed {
                    -1.0
                } else {
                    8.0 * weights.value
                },
            );
        }
        if action.action_type == ActionType::Kakan && has_immediate_threat(observation) {
            return Some(-4.0 * weights.safety);
        }
    } else if matches!(
        action.action_type,
        ActionType::Ankan | ActionType::Kakan | ActionType::Daiminkan
    ) {
        return kan_evaluation(observation, action, persona, decision)
            .map(|evaluation| evaluation.utility);
    }
    let yaku_path_penalty = call_yaku_path_penalty(observation, action);

    let player = observation.player_id as usize;
    let current_hand = observation.hands[player].clone();
    let current_shanten = calculate_shanten(&current_hand);
    let current_ukeire = effective_tile_metrics_with_visible(
        &current_hand,
        current_shanten,
        &decision.public.visible_counts,
    )
    .0;
    let current_speed = speed_score(&current_hand, current_shanten, current_ukeire);
    let current_value = decision_value_score(observation, &current_hand, current_shanten, decision);

    let mut after_call = current_hand;
    for &consumed in &action.consume_tiles {
        remove_tile(&mut after_call, consumed);
    }
    // The call itself is legal, but its apparent best continuation may not be:
    // same-tile and suji-kuikae discards are forbidden immediately after chi
    // or pon. Pricing the call from such a discard overstates both speed and
    // value even though the real engine will never offer that action.
    let forbidden = forbidden_discard_types_after_call(action);
    let best_after_discard = after_call
        .iter()
        .copied()
        .filter(|tile| !forbidden.contains(&((*tile / 4) as u8)))
        .map(|tile| {
            let mut hand = after_call.clone();
            remove_tile(&mut hand, tile as u8);
            let shanten = calculate_shanten(&hand);
            let ukeire = effective_tile_metrics_with_visible(
                &hand,
                shanten,
                &decision.public.visible_counts,
            )
            .0;
            let speed = speed_score(&hand, shanten, ukeire);
            let heuristic_value = value_score_after_call(observation, &hand, action);
            let value = if shanten == 0 {
                projected_tenpai_value(observation, &hand, Some(action), decision)
                    .map(|exact| heuristic_value * 0.25 + exact * 0.75)
                    .unwrap_or(heuristic_value)
            } else {
                heuristic_value
            };
            (speed, value, shanten)
        })
        .max_by(|left, right| {
            let left_score = (left.0 - f64::from(left.2.max(0)) * 14.0) * weights.speed
                + left.1 * 0.62 * weights.value;
            let right_score = (right.0 - f64::from(right.2.max(0)) * 14.0) * weights.speed
                + right.1 * 0.62 * weights.value;
            left_score
                .partial_cmp(&right_score)
                .unwrap_or(Ordering::Equal)
        })?;

    let current_progress = current_speed - f64::from(current_shanten.max(0)) * 14.0;
    let after_progress = best_after_discard.0 - f64::from(best_after_discard.2.max(0)) * 14.0;
    let speed_gain = after_progress - current_progress;
    let value_change = best_after_discard.1 - current_value;
    let call_cost = match action.action_type {
        ActionType::Chi => 6.0,
        ActionType::Pon => 4.0,
        ActionType::Daiminkan => 7.0,
        _ => 0.0,
    };
    let threat_cost = if has_immediate_threat(observation) {
        10.0 * weights.safety
    } else {
        0.0
    };
    Some(
        speed_gain * weights.speed + value_change * 0.62 * weights.value
            - call_cost
            - threat_cost
            - yaku_path_penalty,
    )
}

fn benchmark_legacy_kan_policy() -> bool {
    false
}

fn decision_axis_weights(observation: &Observation, persona: CpuPersona) -> AxisWeights {
    decision_axis_weights_for_context(&match_context(observation), persona)
}

fn decision_axis_weights_for_context(context: &MatchContext, persona: CpuPersona) -> AxisWeights {
    let situation = persona_situation_axis_weights(context, persona);
    AxisWeights {
        speed: situation.speed * persona.speed_weight,
        value: situation.value * persona.value_weight,
        safety: situation.safety * persona.safety_weight,
    }
}

fn persona_situation_axis_weights(context: &MatchContext, persona: CpuPersona) -> AxisWeights {
    // Every discard/call/riichi/kan path receives the same match objective
    // before it evaluates local hand axes. The policy currently preserves the
    // validated numerical weights while making their ownership explicit.
    let situation = strategic_policy(context).axis_weights;
    let blend = |weight: f64| 1.0 + (weight - 1.0) * persona.placement_weight;
    AxisWeights {
        speed: blend(situation.speed),
        value: blend(situation.value),
        safety: blend(situation.safety),
    }
}

fn discard_axis_weights(
    observation: &Observation,
    persona: CpuPersona,
    shanten: i32,
    value: f64,
    decision: &CpuDecisionContext,
) -> AxisWeights {
    let situation = persona_situation_axis_weights(&decision.public.match_context, persona);
    let base = AxisWeights {
        speed: situation.speed * persona.speed_weight,
        value: situation.value * persona.value_weight,
        safety: situation.safety * persona.safety_weight,
    };
    if !adaptive_discard_policy_enabled() {
        return base;
    }
    let mode = tactical_mode(observation, shanten, value);
    let (speed, hand_value, safety) = match mode {
        TacticalMode::Balanced => (1.0, 1.0, 1.0),
        TacticalMode::Speed => (1.08, 0.97, 0.97),
        TacticalMode::Value => (0.97, 1.09, 1.0),
        TacticalMode::Safety => (0.94, 0.96, 1.12),
    };
    AxisWeights {
        speed: (base.speed * speed).clamp(0.68, 1.55),
        value: (base.value * hand_value).clamp(0.68, 1.60),
        safety: (base.safety * safety).clamp(0.58, 1.65),
    }
}

/// Selects a hand-level emphasis inside the match-level placement policy.
/// Match context still decides the broad objective; this layer reacts to the
/// actual hand and visible threats instead of fixing one style for a hanchan.
fn tactical_mode(observation: &Observation, shanten: i32, value: f64) -> TacticalMode {
    let threatened = has_immediate_threat(observation);
    if threatened {
        return if shanten >= 2 || (shanten == 1 && value < 52.0) {
            TacticalMode::Safety
        } else if value >= 62.0 {
            TacticalMode::Value
        } else {
            TacticalMode::Balanced
        };
    }

    if observation.tiles_remaining <= 18 {
        return if shanten <= 1 {
            TacticalMode::Speed
        } else {
            TacticalMode::Safety
        };
    }
    if shanten >= 3 {
        return if value >= 50.0 {
            TacticalMode::Value
        } else {
            TacticalMode::Speed
        };
    }
    if shanten == 2 && value >= 58.0 {
        return TacticalMode::Value;
    }
    if shanten <= 1 {
        return TacticalMode::Speed;
    }
    TacticalMode::Balanced
}

fn adaptive_discard_policy_enabled() -> bool {
    false
}

fn match_context(observation: &Observation) -> MatchContext {
    MatchContext {
        player: observation.player_id as usize,
        dealer: observation.oya as usize,
        round_wind: observation.round_wind,
        round_index: observation.kyoku_index,
        honba: observation.honba,
        riichi_sticks: observation.riichi_sticks,
        scores: observation.scores,
        raw_score_recovery: crate::strategy_context::raw_score_recovery_enabled(),
    }
}

fn position_reason_strings(observation: &Observation) -> Vec<String> {
    let mut context = match_context(observation);
    context.raw_score_recovery =
        raw_score_recovery_for_capabilities(CpuCapabilities::resolve(CpuStrengthLevel::Level6));
    let strategy = strategic_policy(&context);
    let weights = strategy.axis_weights;
    let score_low = context.scores.iter().copied().min().unwrap_or(0);
    let score_high = context.scores.iter().copied().max().unwrap_or(0);
    let equal_score_opening = context.round_wind == 0
        && context.round_index == 0
        && context.honba == 0
        && context.riichi_sticks == 0
        && score_low == score_high;
    if equal_score_opening {
        // Seat-order tie breaking and tiny opening weights are not useful advice.
        // In particular, do not explain a zero-point "rank gap" as if it changed
        // an East-1 discard choice.
        return Vec::new();
    }

    let largest_axis_shift = [weights.speed, weights.value, weights.safety]
        .into_iter()
        .map(|weight| (weight - 1.0).abs())
        .fold(0.0_f64, f64::max);
    let has_final_condition = context.round_wind >= 1 || south_four_condition(&context).is_some();
    let has_table_value = context.honba >= 2 || context.riichi_sticks >= 2;
    if largest_axis_shift < 0.08 && !has_final_condition && !has_table_value {
        return Vec::new();
    }

    let player = context.player;
    let rank = rank_of(&context.scores, player);
    let mut order = [0usize, 1, 2, 3];
    order.sort_by(|&left, &right| {
        context.scores[right]
            .cmp(&context.scores[left])
            .then_with(|| left.cmp(&right))
    });
    let round_name = if context.round_wind == 0 {
        "東"
    } else {
        "南"
    };
    let mut reasons = vec![format!(
        "{}{}局{}本場、現在{}位・{}点です。",
        round_name,
        context.round_index + 1,
        context.honba,
        rank + 1,
        context.scores[player]
    )];
    if rank > 0 {
        let higher = order[rank - 1];
        reasons.push(format!(
            "ひとつ上の{}位とは{}点差です。",
            rank,
            context.scores[higher]
                .saturating_sub(context.scores[player])
                .max(0)
        ));
    }
    if rank + 1 < order.len() {
        let lower = order[rank + 1];
        reasons.push(format!(
            "ひとつ下の{}位とは{}点差です。",
            rank + 2,
            context.scores[player]
                .saturating_sub(context.scores[lower])
                .max(0)
        ));
    }
    reasons.push(format!(
        "点況補正は速度{:.2}・打点{:.2}・安全度{:.2}です。",
        weights.speed, weights.value, weights.safety
    ));
    match strategy.objective {
        StrategicObjective::Balanced => {}
        StrategicObjective::ProtectPlacement => reasons.push(
            "上位方針は着順防衛です。和了経路を残しながら、放銃で順位が下がる候補を避けます。"
                .to_string(),
        ),
        StrategicObjective::FastRankUp => reasons.push(format!(
            "上位方針は速度での着順上昇です。直撃約{}点の条件を満たす和了確率を優先します。",
            strategy.direct_ron_points.unwrap_or(0)
        )),
        StrategicObjective::BuildRequiredValue => reasons.push(format!(
            "上位方針は必要打点の構築です。直撃約{}点へ届く完成確率と通常の和了率を両方比べます。",
            strategy.direct_ron_points.unwrap_or(0)
        )),
        StrategicObjective::RecoverRawScore => reasons.push(
            "一局での着順逆転が現実的でないため、役満だけを無理に追わず素点回復を優先します。"
                .to_string(),
        ),
    }
    if let Some(condition) = south_four_condition(&context) {
        let required = condition.direct_ron_points.unwrap_or(0);
        reasons.push(format!(
            "南4局へ残る着順上昇条件は直撃約{}点、到達しやすさを{}%と見ています。",
            required,
            percent(condition.accessibility)
        ));
    }
    reasons
}

fn should_accept_win(
    observation: &Observation,
    action: &Action,
    persona: CpuPersona,
    decision: &CpuDecisionContext,
) -> bool {
    let context = match_context(observation);
    let goal = placement_goal(&context);
    let Some(projection) = project_visible_win(observation, action) else {
        // Missing ippatsu/ura information can make the local lower-bound calculator
        // underestimate a legal win. Never reject a win we cannot price reliably.
        return true;
    };
    let rank_up_path_remains = action.action_type == ActionType::Ron
        && best_visible_ron_can_rank_up(observation, &context, &goal);
    accepts_projected_win_with_raw_recovery(
        goal,
        projection,
        action.action_type,
        observation.riichi_declared[observation.player_id as usize],
        observation.tiles_remaining,
        rank_up_path_remains,
        persona,
        decision.public.match_context.raw_score_recovery,
    )
}

fn accepts_projected_win(
    goal: PlacementGoal,
    projection: WinProjection,
    action_type: ActionType,
    is_riichi: bool,
    tiles_remaining: u8,
    rank_up_path_remains: bool,
    persona: CpuPersona,
) -> bool {
    accepts_projected_win_with_raw_recovery(
        goal,
        projection,
        action_type,
        is_riichi,
        tiles_remaining,
        rank_up_path_remains,
        persona,
        crate::strategy_context::raw_score_recovery_enabled(),
    )
}

fn accepts_projected_win_with_raw_recovery(
    goal: PlacementGoal,
    projection: WinProjection,
    action_type: ActionType,
    is_riichi: bool,
    tiles_remaining: u8,
    rank_up_path_remains: bool,
    persona: CpuPersona,
    raw_recovery: bool,
) -> bool {
    if projection.rank_after < projection.rank_before
        || !goal.is_final_regular_hand
        || goal.dealer_win_keeps_condition_alive
        || goal.rank == 0
    {
        return true;
    }

    // Ending the match in fourth has no placement benefit. In placement-only
    // evaluation, even a tsumo or riichi win must meet the rank-up condition.
    // Second/third may still bank their current placement by ending the match.
    if !raw_recovery && goal.rank == 3 {
        return false;
    }

    // Declining a self-draw or a riichi ron is too destructive for a lightweight CPU:
    // the former breaks the current hand and the latter creates permanent furiten.
    if action_type == ActionType::Tsumo || is_riichi || tiles_remaining < 8 || !rank_up_path_remains
    {
        return true;
    }

    if !raw_recovery {
        return false;
    }

    // Raw score always remains worth one M.LEAGUE point per 1000 points. Pass only when
    // a visible rank-up route is still present and that placement bonus materially exceeds
    // the current recovery. Value-oriented Nova accepts a little more pursuit variance;
    // speed/safety-oriented personas bank the raw score sooner.
    let personality = persona.value_weight - persona.speed_weight.max(persona.safety_weight);
    let pursuit_fraction = (0.22 + personality * 0.50).clamp(0.16, 0.28);
    let recovery_limit = (f64::from(goal.rank_up_bonus) * pursuit_fraction).min(8_000.0);
    f64::from(projection.raw_gain) > recovery_limit
}

fn project_visible_win(observation: &Observation, action: &Action) -> Option<WinProjection> {
    let result = visible_win_result(observation, action.tile?, action.action_type)?;
    let player = observation.player_id as usize;
    let mut scores_after = observation.scores;
    match action.action_type {
        ActionType::Ron => {
            let target = usize::from(observation.last_discard_player?);
            let points = i32::try_from(result.ron_agari).ok()?;
            scores_after[player] = scores_after[player].saturating_add(points);
            scores_after[target] = scores_after[target].saturating_sub(points);
        }
        ActionType::Tsumo => {
            for target in 0..4 {
                if target == player {
                    continue;
                }
                let payment =
                    if player != observation.oya as usize && target == observation.oya as usize {
                        result.tsumo_agari_oya
                    } else {
                        result.tsumo_agari_ko
                    };
                let payment = i32::try_from(payment).ok()?;
                scores_after[player] = scores_after[player].saturating_add(payment);
                scores_after[target] = scores_after[target].saturating_sub(payment);
            }
        }
        _ => return None,
    }
    scores_after[player] = scores_after[player]
        .saturating_add(i32::try_from(observation.riichi_sticks.saturating_mul(1_000)).ok()?);

    Some(WinProjection {
        raw_gain: scores_after[player].saturating_sub(observation.scores[player]),
        rank_before: rank_of(&observation.scores, player),
        rank_after: rank_of(&scores_after, player),
    })
}

fn best_visible_ron_can_rank_up(
    observation: &Observation,
    context: &MatchContext,
    goal: &PlacementGoal,
) -> bool {
    if goal.rank == 0 {
        return false;
    }
    let player = observation.player_id as usize;
    let Some(target) = (0..4)
        .filter(|&candidate| candidate != player)
        .filter(|&candidate| observation.scores[candidate] >= observation.scores[player])
        .min_by_key(|&candidate| observation.scores[candidate])
    else {
        return false;
    };
    let hand = observation.hands[player]
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect::<Vec<_>>();
    let evaluator = HandEvaluator::new(hand, observation.melds[player].clone());
    evaluator.get_waits_u8().into_iter().any(|wait| {
        let Some(result) = visible_win_result(observation, wait.saturating_mul(4), ActionType::Ron)
        else {
            return false;
        };
        let Ok(points) = i32::try_from(result.ron_agari) else {
            return false;
        };
        let mut scores = context.scores;
        scores[player] = scores[player].saturating_add(points).saturating_add(
            i32::try_from(observation.riichi_sticks.saturating_mul(1_000)).unwrap_or(0),
        );
        scores[target] = scores[target].saturating_sub(points);
        rank_of(&scores, player) < goal.rank
    })
}

fn visible_win_result(
    observation: &Observation,
    win_tile: u8,
    action_type: ActionType,
) -> Option<riichienv_core::types::WinResult> {
    let player = observation.player_id as usize;
    let hand = observation.hands[player]
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect::<Vec<_>>();
    visible_win_result_for_hand(observation, hand, win_tile, action_type)
}

fn visible_win_result_for_hand(
    observation: &Observation,
    hand: Vec<u8>,
    win_tile: u8,
    action_type: ActionType,
) -> Option<riichienv_core::types::WinResult> {
    let player = observation.player_id as usize;
    let evaluator = HandEvaluator::new(hand, observation.melds[player].clone());
    let conditions = Conditions {
        tsumo: action_type == ActionType::Tsumo,
        riichi: observation.riichi_declared[player],
        double_riichi: observation.double_riichi_declared[player],
        ippatsu: observation.ippatsu_available[player],
        haitei: action_type == ActionType::Tsumo && observation.tiles_remaining == 0,
        houtei: action_type == ActionType::Ron && observation.tiles_remaining == 0,
        player_wind: Wind::from((observation.player_id + 4 - observation.oya) % 4),
        round_wind: Wind::from(observation.round_wind),
        riichi_sticks: observation.riichi_sticks,
        honba: u32::from(observation.honba),
        counted_yakuman_enabled: true,
        double_wind_pair_fu: false,
        kiriage_mangan_enabled: true,
        ..Default::default()
    };
    let dora_indicators = observation
        .dora_indicators
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect();
    let result = evaluator.calc(win_tile, dora_indicators, vec![], Some(conditions));
    result.is_win.then_some(result)
}

fn speed_score(hand: &[u32], shanten: i32, ukeire: i32) -> f64 {
    let base = 120.0 - f64::from(shanten.max(0)) * 30.0;
    let connectivity = hand_connectivity(hand) * 1.4;
    let ukeire_score = match shanten {
        value if value <= 1 => f64::from(ukeire.min(40)) * 0.9,
        2 => f64::from(ukeire.min(70)) * 0.65,
        _ => f64::from(ukeire.min(100)) * 0.45,
    };
    (base + ukeire_score + connectivity).clamp(0.0, 150.0)
}

fn hand_connectivity(hand: &[u32]) -> f64 {
    let mut counts = [0u8; 34];
    for &tile in hand {
        counts[(tile / 4) as usize] += 1;
    }
    let mut score = 0.0;
    for tile_type in 0..34 {
        if counts[tile_type] >= 2 {
            score += 0.8;
        }
        if tile_type < 27 {
            let rank = tile_type % 9;
            if rank < 8 && counts[tile_type] > 0 && counts[tile_type + 1] > 0 {
                score += 0.7;
            }
            if rank < 7 && counts[tile_type] > 0 && counts[tile_type + 2] > 0 {
                score += 0.35;
            }
        }
    }
    score
}

fn value_score(observation: &Observation, hand: &[u32]) -> f64 {
    let player = observation.player_id as usize;
    let mut all_tiles = hand.to_vec();
    for meld in &observation.melds[player] {
        all_tiles.extend(meld.tiles.iter().map(|&tile| u32::from(tile)));
    }
    score_tile_value(
        observation,
        &all_tiles,
        observation.melds[player].iter().all(|meld| !meld.opened),
    )
}

fn decision_value_score(
    observation: &Observation,
    hand: &[u32],
    shanten: i32,
    decision: &CpuDecisionContext,
) -> f64 {
    let heuristic = value_score(observation, hand);
    if shanten != 0 {
        return heuristic;
    }
    projected_tenpai_value(observation, hand, None, decision)
        .map(|exact| heuristic * 0.25 + exact * 0.75)
        .unwrap_or(heuristic)
}

/// Estimates the tenpai reached by the next improving draw from one shanten.
/// The probability of reaching tenpai is not treated as a win: the resulting
/// wait width, ron legality, and conditional points are carried into the
/// completion model separately.
fn projected_one_shanten_tenpai_value(
    observation: &Observation,
    hand: &[u32],
    decision: &CpuDecisionContext,
) -> Option<OneShantenValueProjection> {
    projected_one_shanten_tenpai_value_with_rollout_state(observation, hand, decision, None)
}

/// Candidate-only version of the one-shanten projection.  The frozen helper
/// above intentionally uses the real observation's public state.  Synthetic
/// rollout states may already contain sampled draws that are not in that
/// observation, so this variant carries their complete `future_seen` and
/// future-furiten state through every continuation.
fn projected_one_shanten_tenpai_value_with_rollout_state(
    observation: &Observation,
    hand: &[u32],
    decision: &CpuDecisionContext,
    rollout_state: Option<&FullCompletionRolloutState>,
) -> Option<OneShantenValueProjection> {
    if calculate_shanten(hand) != 1 {
        return None;
    }

    let mut weighted_value = 0.0;
    let mut weighted_live_waits = 0.0;
    let mut weighted_ron_public_copies = 0.0;
    let mut weighted_ron_wait_types = 0.0;
    let mut weighted_furiten = 0.0;
    let mut total_live = 0.0;
    for draw_type in 0..34usize {
        let already_seen =
            rollout_state.map_or(0.0, |state| f64::from(state.future_seen[draw_type]));
        let public_remaining =
            (decision.public.public_remaining(draw_type) - already_seen).max(0.0);
        let live = (decision.attack_live_copies(draw_type) - already_seen).min(public_remaining);
        if live <= 0.01 {
            continue;
        }
        // A synthetic hand can retain previously sampled copies.  Never push
        // a fifth physical tile even when the public-state estimate still has
        // a positive type-level weight.
        if rollout_state.is_some()
            && hand
                .iter()
                .filter(|&&tile| (tile / 4) as usize == draw_type)
                .count()
                >= 4
        {
            continue;
        }
        let mut after_draw = hand.to_vec();
        // A tile type's first physical five is red. Hypothetical type-level
        // draws use an ordinary five so the projection does not manufacture
        // akadora value on every five route.
        after_draw.push(u32::from(representative_non_red_tile(draw_type as u8)));
        let mut visible_after_draw = decision.public.visible_counts;
        if let Some(state) = rollout_state {
            for (tile_type, seen) in state.future_seen.iter().enumerate() {
                visible_after_draw[tile_type] =
                    visible_after_draw[tile_type].saturating_add(*seen).min(4);
            }
        }
        visible_after_draw[draw_type] = visible_after_draw[draw_type].saturating_add(1).min(4);

        // Red and ordinary fives share a type but not value. Keep both discard
        // variants while deduplicating equivalent physical copies.
        let mut seen_discard_variants = [false; 68];
        let mut continuations = Vec::new();
        for index in 0..after_draw.len() {
            let discard_type = (after_draw[index] / 4) as usize;
            let variant = discard_type * 2 + usize::from(is_red_five(after_draw[index]));
            if seen_discard_variants[variant] {
                continue;
            }
            seen_discard_variants[variant] = true;
            let mut tenpai_hand = after_draw.clone();
            let discarded = tenpai_hand.remove(index);
            if calculate_shanten(&tenpai_hand) != 0 {
                continue;
            }
            let (ukeire, _) =
                effective_tile_metrics_with_visible(&tenpai_hand, 0, &visible_after_draw);
            let speed = speed_score(&tenpai_hand, 0, ukeire);
            let heuristic = value_score(observation, &tenpai_hand);
            continuations.push((speed + heuristic * 0.62, speed, tenpai_hand, discarded));
        }
        continuations
            .sort_by(|left, right| right.0.partial_cmp(&left.0).unwrap_or(Ordering::Equal));

        let best = if support_aware_ukeire_candidate_enabled() {
            if let Some(state) = rollout_state {
                support_aware_best_rollout_one_shanten_continuation(
                    observation,
                    decision,
                    draw_type,
                    state,
                    continuations,
                )
            } else {
                support_aware_best_one_shanten_continuation(
                    observation,
                    decision,
                    draw_type,
                    continuations,
                )
                .map(|(_, speed, value, profile, _)| (speed + value * 0.62, value, profile))
            }
        } else {
            continuations
                .into_iter()
                .take(2)
                .filter_map(|(_, speed, tenpai_hand, discarded)| {
                    let value = projected_tenpai_value(observation, &tenpai_hand, None, decision)?;
                    let mut future = observation.clone();
                    let player = observation.player_id as usize;
                    future.hands[player] = tenpai_hand.clone();
                    future.record_simulated_discard(player, discarded);
                    let profile =
                        tenpai_wait_profile(&future, &tenpai_hand, decision, Some(draw_type))?;
                    (profile.tsumo_live_copies > 0.01 || profile.ron_public_copies > 0.01)
                        .then_some((speed + value * 0.62, value, profile))
                })
                .max_by(|left, right| left.0.partial_cmp(&right.0).unwrap_or(Ordering::Equal))
        };
        if let Some((_, value, profile)) = best {
            weighted_value += value * live;
            weighted_live_waits += profile.tsumo_live_copies * live;
            weighted_ron_public_copies += profile.ron_public_copies * live;
            weighted_ron_wait_types += f64::from(profile.ron_wait_types) * live;
            weighted_furiten += if profile.permanent_furiten { live } else { 0.0 };
            total_live += live;
        }
    }

    if total_live <= 0.01 {
        return None;
    }
    Some(OneShantenValueProjection {
        conditional_tenpai_value: weighted_value / total_live,
        improving_live_copies: total_live,
        conditional_tenpai_live_waits: weighted_live_waits / total_live,
        conditional_ron_public_copies: weighted_ron_public_copies / total_live,
        conditional_ron_wait_types: weighted_ron_wait_types / total_live,
        conditional_furiten_share: weighted_furiten / total_live,
    })
}

/// H228 evaluates every structural-tenpai continuation for exact win legality
/// before choosing one. The frozen product path above still keeps its raw
/// top-two shortlist; this helper is reached only through H228's candidate
/// switch. Raw speed is deliberately the last tie-break after the calibrated
/// legal win probability, conditional value, and exact wait profile.
fn support_aware_best_one_shanten_continuation(
    observation: &Observation,
    decision: &CpuDecisionContext,
    draw_type: usize,
    continuations: Vec<(f64, f64, Vec<u32>, u32)>,
) -> Option<(AgariEaseProjection, f64, f64, TenpaiWaitProfile, u32)> {
    continuations
        .into_iter()
        .filter_map(|(_, speed, tenpai_hand, discarded)| {
            let mut future = observation.clone();
            let player = observation.player_id as usize;
            future.hands[player] = tenpai_hand.clone();
            future.record_simulated_discard(player, discarded);
            let profile = tenpai_wait_profile(&future, &tenpai_hand, decision, Some(draw_type))?;
            let value = support_aware_tenpai_conditional_value(
                &future,
                &tenpai_hand,
                profile,
                decision,
                Some(draw_type),
            )?;
            let ease = tenpai_agari_ease_projection(&future, profile, value, decision);
            Some((ease, speed, value, profile, discarded))
        })
        .max_by(|left, right| {
            left.0
                .expected_value
                .total_cmp(&right.0.expected_value)
                .then_with(|| left.0.win_by_wall.total_cmp(&right.0.win_by_wall))
                .then_with(|| {
                    left.0
                        .win_within_three_cycles
                        .total_cmp(&right.0.win_within_three_cycles)
                })
                .then_with(|| left.0.ron_by_wall.total_cmp(&right.0.ron_by_wall))
                .then_with(|| left.0.tsumo_by_wall.total_cmp(&right.0.tsumo_by_wall))
                .then_with(|| (!left.3.permanent_furiten).cmp(&(!right.3.permanent_furiten)))
                .then_with(|| {
                    left.3
                        .ron_public_copies
                        .total_cmp(&right.3.ron_public_copies)
                })
                .then_with(|| {
                    left.3
                        .tsumo_live_copies
                        .total_cmp(&right.3.tsumo_live_copies)
                })
                .then_with(|| {
                    left.0
                        .conditional_value
                        .total_cmp(&right.0.conditional_value)
                })
                .then_with(|| left.1.total_cmp(&right.1))
                .then_with(|| right.4.cmp(&left.4))
        })
}

fn support_aware_best_rollout_one_shanten_continuation(
    observation: &Observation,
    decision: &CpuDecisionContext,
    draw_type: usize,
    state: &FullCompletionRolloutState,
    continuations: Vec<(f64, f64, Vec<u32>, u32)>,
) -> Option<(f64, f64, TenpaiWaitProfile)> {
    continuations
        .into_iter()
        .filter_map(|(_, speed, tenpai_hand, discarded)| {
            let player = observation.player_id as usize;
            let mut future = observation.clone();
            future.hands[player] = tenpai_hand.clone();
            future.melds[player] = state.melds.clone();
            future.barrier_armed_players[player] = state.barrier_pending;
            future.record_simulated_discard(player, discarded);

            let mut continuation_state = state.clone();
            continuation_state.hand = tenpai_hand.clone();
            continuation_state.melds = state.melds.clone();
            continuation_state.shanten = 0;
            continuation_state.future_seen[draw_type] =
                continuation_state.future_seen[draw_type].saturating_add(1);
            continuation_state.record_furiten_discard((discarded / 4) as usize);

            let profile = rollout_wait_profile(&future, &continuation_state, decision)?;
            let value = support_aware_tenpai_conditional_value_with_future_seen(
                &future,
                &tenpai_hand,
                profile,
                decision,
                &continuation_state.future_seen,
            )?;
            let legal_wait_mass = profile.tsumo_live_copies + profile.ron_public_copies;
            (legal_wait_mass > 0.01).then_some((speed + value * 0.62, value, profile))
        })
        .max_by(|left, right| {
            left.0
                .total_cmp(&right.0)
                .then_with(|| {
                    left.2
                        .tsumo_live_copies
                        .total_cmp(&right.2.tsumo_live_copies)
                })
                .then_with(|| {
                    left.2
                        .ron_public_copies
                        .total_cmp(&right.2.ron_public_copies)
                })
        })
}

/// Candidate-only conditional value for a legal tenpai profile. Unlike the
/// frozen fast estimate, this never mixes ron points into a permanent-furiten
/// route. Ron and tsumo are averaged over their independently legal waits and
/// then combined by the calibrated terminal probability of each route.
fn support_aware_tenpai_conditional_value(
    observation: &Observation,
    hand: &[u32],
    profile: TenpaiWaitProfile,
    decision: &CpuDecisionContext,
    consumed_draw_type: Option<usize>,
) -> Option<f64> {
    let mut future_seen = [0u8; 34];
    if let Some(draw_type) = consumed_draw_type {
        future_seen[draw_type] = 1;
    }
    support_aware_tenpai_conditional_value_with_future_seen(
        observation,
        hand,
        profile,
        decision,
        &future_seen,
    )
}

/// Variant used by synthetic rollouts, where more than one public draw may
/// already have been consumed.  Keeping the complete future-seen vector in
/// the denominator prevents a previously sampled wait tile from being counted
/// again as a live copy.
fn support_aware_tenpai_conditional_value_with_future_seen(
    observation: &Observation,
    hand: &[u32],
    profile: TenpaiWaitProfile,
    decision: &CpuDecisionContext,
    future_seen: &[u8; 34],
) -> Option<f64> {
    let player = observation.player_id as usize;
    let concealed = hand
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect::<Vec<_>>();
    let melds = observation.melds[player].clone();
    let waits = HandEvaluator::new(concealed.clone(), melds.clone()).get_waits_u8();
    if waits.is_empty() {
        return None;
    }
    let assume_riichi = melds.iter().all(|meld| !meld.opened);
    let mut ron_points = 0.0;
    let mut ron_weight = 0.0;
    let mut tsumo_points = 0.0;
    let mut tsumo_weight = 0.0;
    for wait in waits {
        let wait_type = usize::from(wait);
        let consumed = f64::from(future_seen[wait_type]);
        let live = (decision.attack_live_copies(wait_type) - consumed).max(0.0);
        let public = (decision.public.public_remaining(wait_type) - consumed).max(0.0);
        let win_tile = representative_non_red_tile(wait);
        if live > 0.01
            && let Some(value) = projected_win_score_distribution_for_hand(
                observation,
                decision,
                &concealed,
                &melds,
                &future_seen,
                win_tile,
                ActionType::Tsumo,
                assume_riichi,
            )
        {
            tsumo_points += value.expected_points() * live;
            tsumo_weight += live;
        }
        if !profile.permanent_furiten
            && public > 0.01
            && let Some(value) = projected_win_score_distribution_for_hand(
                observation,
                decision,
                &concealed,
                &melds,
                &future_seen,
                win_tile,
                ActionType::Ron,
                assume_riichi,
            )
        {
            ron_points += value.expected_points() * public;
            ron_weight += public;
        }
    }
    let ron_average = (ron_weight > 0.01).then_some(ron_points / ron_weight);
    let tsumo_average = (tsumo_weight > 0.01).then_some(tsumo_points / tsumo_weight);
    let route = tenpai_agari_ease_projection(observation, profile, 1.0, decision);
    let weighted_points = route.ron_by_wall * ron_average.unwrap_or(0.0)
        + route.tsumo_by_wall * tsumo_average.unwrap_or(0.0);
    let win = route.ron_by_wall + route.tsumo_by_wall;
    (win > 1.0e-12).then_some((weighted_points / win / 100.0).clamp(0.0, 180.0))
}

fn is_red_five(tile: u32) -> bool {
    matches!(tile, 16 | 52 | 88)
}

fn completion_route(observation: &Observation) -> CompletionRoute {
    let player = observation.player_id as usize;
    let closed = observation.melds[player].iter().all(|meld| !meld.opened);
    if observation.riichi_declared[player] || closed {
        CompletionRoute::Riichi
    } else {
        CompletionRoute::Open
    }
}

fn tenpai_wait_profile(
    observation: &Observation,
    hand: &[u32],
    decision: &CpuDecisionContext,
    consumed_draw_type: Option<usize>,
) -> Option<TenpaiWaitProfile> {
    let player = observation.player_id as usize;
    let concealed = hand
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect::<Vec<_>>();
    let melds = observation.melds[player].clone();
    let evaluator = HandEvaluator::new(concealed.clone(), melds.clone());
    let waits = evaluator.get_waits_u8();
    if waits.is_empty() {
        return None;
    }
    let closed = melds.iter().all(|meld| !meld.opened);
    let permanent_furiten = waits.iter().any(|wait| {
        observation
            .furiten_discards(player)
            .any(|discard| (*discard / 4) as u8 == *wait)
    });
    let mut profile = TenpaiWaitProfile {
        permanent_furiten,
        ..Default::default()
    };
    for wait in waits {
        let wait_type = usize::from(wait);
        let consumed = usize::from(consumed_draw_type == Some(wait_type));
        let live = (decision.attack_live_copies(wait_type) - consumed as f64).max(0.0);
        let public = (decision.public.public_remaining(wait_type) - consumed as f64).max(0.0);
        let win_tile = wait.saturating_mul(4);
        if projected_win_result_for_hand(
            observation,
            concealed.clone(),
            melds.clone(),
            win_tile,
            ActionType::Tsumo,
            closed,
        )
        .is_some()
        {
            profile.tsumo_live_copies += live;
        }
        if !permanent_furiten
            && projected_win_result_for_hand(
                observation,
                concealed.clone(),
                melds.clone(),
                win_tile,
                ActionType::Ron,
                closed,
            )
            .is_some()
            && public > 0.01
        {
            profile.ron_public_copies += public;
            profile.ron_wait_types = profile.ron_wait_types.saturating_add(1);
        }
    }
    (profile.tsumo_live_copies > 0.01 || profile.ron_public_copies > 0.01).then_some(profile)
}

/// Frozen from 80 calibration wall seeds (`967000...967079`) and 285,653
/// discard cycles. The route and discard-number bucket are public before the
/// action; candidate-specific legal waits rescale the ron anchor below.
fn completion_cycle_calibration(
    observation: &Observation,
    route: CompletionRoute,
    future_cycle: usize,
    decision: Option<&CpuDecisionContext>,
) -> CompletionCycleCalibration {
    let player = observation.player_id as usize;
    let discard_number = observation.discards[player]
        .len()
        .saturating_add(future_cycle)
        .max(1);
    let bucket = match discard_number {
        1..=4 => 0,
        5..=8 => 1,
        9..=12 => 2,
        _ => 3,
    };
    let closed_opponent_win = [0.002_385, 0.032_686, 0.099_620, 0.141_538][bucket];
    let riichi_opponent_win = [0.002_000, 0.033_102, 0.082_216, 0.098_967][bucket];
    let closed_exhaustive = [0.0, 0.0, 0.0, 0.096_084][bucket];
    let riichi_exhaustive = [0.0, 0.0, 0.0, 0.094_215][bucket];
    let response = match route {
        CompletionRoute::Riichi => {
            riichi_opponent_response_probability(observation, future_cycle, decision)
        }
        CompletionRoute::RiichiEvidence => {
            bounded_riichi_opponent_response_probability(observation, future_cycle, decision)
        }
        CompletionRoute::Closed | CompletionRoute::Open => 0.0,
    };
    let opponent_win = match route {
        CompletionRoute::Closed => closed_opponent_win,
        CompletionRoute::Open => [0.003_344, 0.031_010, 0.092_852, 0.139_273][bucket],
        // A public riichi is a strategic signal. The empirical riichi branch is
        // the full-response endpoint; opponents already in riichi or strongly
        // committed to tenpai cannot make that best response, so interpolate
        // back toward the closed-hand endpoint instead of granting free fear.
        CompletionRoute::Riichi | CompletionRoute::RiichiEvidence => {
            closed_opponent_win + (riichi_opponent_win - closed_opponent_win) * response
        }
    };
    let exhaustive = match route {
        CompletionRoute::Closed => closed_exhaustive,
        CompletionRoute::Open => [0.0, 0.0, 0.0, 0.083_967][bucket],
        CompletionRoute::Riichi | CompletionRoute::RiichiEvidence => {
            closed_exhaustive + (riichi_exhaustive - closed_exhaustive) * response
        }
    };
    let other_end = opponent_win + exhaustive;
    let riichi_ron_reference = [0.015_086, 0.048_306, 0.053_061, 0.052_479][bucket];
    let closed_ron_reference = riichi_ron_reference * 1.25;
    let reference_ron = if matches!(
        route,
        CompletionRoute::Riichi | CompletionRoute::RiichiEvidence
    ) {
        // Folding also makes our ron less likely. This is the price of the same
        // deterrence that suppresses opponents' wins; counting only the latter
        // would double-count riichi's strategic benefit.
        closed_ron_reference + (riichi_ron_reference - closed_ron_reference) * response
    } else {
        closed_ron_reference
    };
    CompletionCycleCalibration {
        other_end_before_next_draw: other_end,
        opponent_win_before_next_draw: opponent_win,
        exhaustive_before_next_draw: exhaustive,
        reference_ron_before_next_draw: reference_ron,
    }
}

/// Probability that the table can respond defensively to a declaration.
/// Already-declared players have no strategic freedom. For the others, the
/// frozen public tenpai model estimates how committed their private hand is;
/// open melds further reduce the remaining ability to abandon it.
///
/// Product Level 5 keeps the historical arithmetic mean. The validation-only
/// H215 policy also exposes a target-hazard-weighted point estimate and a
/// one-standard-uncertainty lower bound. This matters when (for example) one
/// opponent is already in riichi: that player's response is zero and their
/// share of the opponent-win hazard must not be diluted by two flexible
/// opponents. The lower bound is used only in late or already-threatened
/// positions, where paying the irreversible 1,000-point deposit on an
/// optimistic table-response estimate is most consequential.
fn riichi_opponent_response_probability(
    observation: &Observation,
    future_cycle: usize,
    decision: Option<&CpuDecisionContext>,
) -> f64 {
    riichi_opponent_response_breakdown(observation, future_cycle, decision).product_mean
}

fn bounded_riichi_opponent_response_probability(
    observation: &Observation,
    future_cycle: usize,
    decision: Option<&CpuDecisionContext>,
) -> f64 {
    let breakdown = riichi_opponent_response_breakdown(observation, future_cycle, decision);
    (breakdown.point - breakdown.standard_uncertainty).clamp(0.0, 1.0)
}

fn riichi_target_response_estimate(by_target: [f64; 4], hazard_weights: [f64; 4]) -> (f64, f64) {
    let point = by_target
        .iter()
        .zip(hazard_weights)
        .map(|(probability, weight)| probability * weight)
        .sum::<f64>()
        .clamp(0.0, 1.0);
    let standard_uncertainty = by_target
        .iter()
        .zip(hazard_weights)
        .map(|(probability, weight)| weight * weight * probability * (1.0 - probability))
        .sum::<f64>()
        .sqrt();
    (point, standard_uncertainty)
}

fn riichi_opponent_response_breakdown(
    observation: &Observation,
    future_cycle: usize,
    decision: Option<&CpuDecisionContext>,
) -> RiichiOpponentResponseBreakdown {
    let player = observation.player_id as usize;

    let mut by_target = [0.0; 4];
    let mut raw_hazard_weights = [0.0; 4];
    let mut response = 0.0;
    let mut opponents = 0.0;
    for target in 0..4 {
        if target == player {
            continue;
        }
        opponents += 1.0;
        let tenpai = decision.map_or_else(
            || calibrated_public_tenpai_probability(observation, target, future_cycle),
            |decision| decision.public_tenpai_probability(observation, target, future_cycle),
        );
        // Opponent-win allocation elsewhere in the rollout is tenpai
        // weighted. Reuse that public abstraction here so the response model
        // and the hazard it claims to suppress refer to the same target mix.
        raw_hazard_weights[target] = if observation.riichi_declared[target] {
            1.0
        } else {
            tenpai.clamp(0.05, 1.0)
        };
        if observation.riichi_declared[target] {
            continue;
        }
        let hand_flexibility = 1.0 - tenpai * 0.70;
        let open_commitment = match observation.melds[target].len() {
            0 => 1.0,
            1 => 0.82,
            2 => 0.62,
            _ => 0.42,
        };
        let baseline = hand_flexibility * open_commitment;

        let target_response = baseline;
        // H157 changes only opponent response heterogeneity. Tenpai, danger,
        // direct-ron and the 80-wall mean terminal calibration are untouched.
        by_target[target] = target_response;
        response += target_response;
    }
    if opponents <= f64::EPSILON {
        return RiichiOpponentResponseBreakdown::default();
    }
    let product_mean = (response / opponents).clamp(0.0, 1.0);
    let total_hazard_weight = raw_hazard_weights.iter().sum::<f64>();
    let hazard_weights = if total_hazard_weight <= f64::EPSILON {
        std::array::from_fn(|target| if target == player { 0.0 } else { 1.0 / 3.0 })
    } else {
        raw_hazard_weights.map(|weight| weight / total_hazard_weight)
    };
    let (point, standard_uncertainty) = riichi_target_response_estimate(by_target, hazard_weights);
    let selected = if riichi_response_evidence_policy_enabled()
        && riichi_response_evidence_scope(observation)
    {
        (point - standard_uncertainty).clamp(0.0, 1.0)
    } else {
        product_mean
    };
    RiichiOpponentResponseBreakdown {
        selected,
        product_mean,
        point,
        standard_uncertainty,
        by_target,
        hazard_weights,
    }
}

const fn riichi_response_evidence_policy_enabled() -> bool {
    false
}

fn riichi_response_evidence_policy_label() -> &'static str {
    if riichi_response_evidence_policy_enabled() {
        "target-hazard-lcb-v1"
    } else {
        "product-arithmetic-mean"
    }
}

fn riichi_response_evidence_scope(observation: &Observation) -> bool {
    let player = usize::from(observation.player_id);
    observation.tiles_remaining <= 32
        || observation
            .riichi_declared
            .iter()
            .enumerate()
            .any(|(seat, declared)| seat != player && *declared)
}

fn candidate_ron_hazard(
    calibration: CompletionCycleCalibration,
    ron_public_copies: f64,
    ron_wait_types: f64,
    furiten_share: f64,
) -> f64 {
    if ron_public_copies <= 0.01 || ron_wait_types <= 0.01 || furiten_share >= 0.999 {
        return 0.0;
    }
    let copy_scale = (ron_public_copies / 5.5).sqrt().clamp(0.20, 1.80);
    let type_scale = (0.85 + ron_wait_types.min(4.0) * 0.15).clamp(0.85, 1.45);
    (calibration.reference_ron_before_next_draw
        * copy_scale
        * type_scale
        * (1.0 - furiten_share).clamp(0.0, 1.0))
    .clamp(0.0, 0.18)
}

fn tenpai_agari_ease_projection(
    observation: &Observation,
    profile: TenpaiWaitProfile,
    conditional_value: f64,
    decision: &CpuDecisionContext,
) -> AgariEaseProjection {
    let route = completion_route(observation);
    let draws = usize::from(observation.tiles_remaining.div_ceil(4)).clamp(1, 18);
    let wall = decision.public.live_wall_total.max(1.0);
    let mut active = 1.0;
    let mut won = 0.0;
    let mut ron_won = 0.0;
    let mut tsumo_won = 0.0;
    let mut cycle_weighted_wins = 0.0;
    let mut within_one = 0.0;
    let mut within_three = 0.0;
    for cycle in 0..draws {
        let calibration = completion_cycle_calibration(observation, route, cycle, Some(decision));
        let ron_rate = candidate_ron_hazard(
            calibration,
            profile.ron_public_copies,
            f64::from(profile.ron_wait_types),
            f64::from(profile.permanent_furiten as u8),
        );
        let ron = active * ron_rate;
        let after_ron = active - ron;
        let after_competition =
            after_ron * (1.0 - calibration.other_end_before_next_draw).clamp(0.0, 1.0);
        let denominator = (wall - cycle as f64).max(1.0);
        let tsumo_rate = (profile.tsumo_live_copies / denominator).clamp(0.0, 1.0);
        let tsumo = after_competition * tsumo_rate;
        active = after_competition - tsumo;
        ron_won += ron;
        tsumo_won += tsumo;
        won += ron + tsumo;
        cycle_weighted_wins += ron * (cycle as f64 + 0.50) + tsumo * (cycle as f64 + 1.0);
        if cycle == 0 {
            within_one = won;
        }
        if cycle == 2 {
            within_three = won;
        }
    }
    if draws < 3 {
        within_three = won;
    }
    AgariEaseProjection {
        win_within_one_cycle: within_one,
        win_within_three_cycles: within_three,
        win_by_wall: won,
        ron_by_wall: ron_won,
        tsumo_by_wall: tsumo_won,
        expected_cycles_given_win: if won > 1.0e-9 {
            cycle_weighted_wins / won
        } else {
            draws as f64
        },
        conditional_value,
        expected_value: won * conditional_value,
    }
}

fn one_shanten_agari_ease_projection(
    observation: &Observation,
    projection: OneShantenValueProjection,
    decision: &CpuDecisionContext,
) -> AgariEaseProjection {
    let player = observation.player_id as usize;
    let pre_route = if observation.melds[player].iter().any(|meld| meld.opened) {
        CompletionRoute::Open
    } else {
        CompletionRoute::Closed
    };
    let tenpai_route = if pre_route == CompletionRoute::Open {
        CompletionRoute::Open
    } else {
        CompletionRoute::Riichi
    };
    let draws = usize::from(observation.tiles_remaining.div_ceil(4)).clamp(1, 18);
    let wall = decision
        .public
        .live_wall_total
        .max(projection.improving_live_copies)
        .max(1.0);
    let mut one_shanten = 1.0;
    let mut tenpai = 0.0;
    let mut won = 0.0;
    let mut ron_won = 0.0;
    let mut tsumo_won = 0.0;
    let mut cycle_weighted_wins = 0.0;
    let mut within_one = 0.0;
    let mut within_three = 0.0;
    for cycle in 0..draws {
        let denominator = (wall - cycle as f64).max(1.0);

        let ready_calibration =
            completion_cycle_calibration(observation, tenpai_route, cycle, Some(decision));
        let ron_rate = candidate_ron_hazard(
            ready_calibration,
            projection.conditional_ron_public_copies,
            projection.conditional_ron_wait_types,
            projection.conditional_furiten_share,
        );
        let ron = tenpai * ron_rate;
        let ready_after_ron = tenpai - ron;
        let ready_at_draw =
            ready_after_ron * (1.0 - ready_calibration.other_end_before_next_draw).clamp(0.0, 1.0);
        let tsumo_rate = (projection.conditional_tenpai_live_waits / denominator).clamp(0.0, 1.0);
        let tsumo = ready_at_draw * tsumo_rate;
        let surviving_ready = ready_at_draw - tsumo;

        let far_calibration =
            completion_cycle_calibration(observation, pre_route, cycle, Some(decision));
        let far_at_draw =
            one_shanten * (1.0 - far_calibration.other_end_before_next_draw).clamp(0.0, 1.0);
        let improve_rate = (projection.improving_live_copies / denominator).clamp(0.0, 1.0);
        let newly_ready = far_at_draw * improve_rate;
        one_shanten = far_at_draw - newly_ready;
        tenpai = surviving_ready + newly_ready;

        ron_won += ron;
        tsumo_won += tsumo;
        won += ron + tsumo;
        cycle_weighted_wins += ron * (cycle as f64 + 0.50) + tsumo * (cycle as f64 + 1.0);
        if cycle == 0 {
            within_one = won;
        }
        if cycle == 2 {
            within_three = won;
        }
    }
    if draws < 3 {
        within_three = won;
    }
    AgariEaseProjection {
        win_within_one_cycle: within_one,
        win_within_three_cycles: within_three,
        win_by_wall: won,
        ron_by_wall: ron_won,
        tsumo_by_wall: tsumo_won,
        expected_cycles_given_win: if won > 1.0e-9 {
            cycle_weighted_wins / won
        } else {
            draws as f64
        },
        conditional_value: projection.conditional_tenpai_value,
        expected_value: won * projection.conditional_tenpai_value,
    }
}

fn agari_ease_projection(
    observation: &Observation,
    hand: &[u32],
    shanten: i32,
    decision: &CpuDecisionContext,
) -> Option<AgariEaseProjection> {
    match shanten {
        0 => {
            let profile = tenpai_wait_profile(observation, hand, decision, None)?;
            let points = projected_tenpai_value(observation, hand, None, decision)?;
            Some(tenpai_agari_ease_projection(
                observation,
                profile,
                points,
                decision,
            ))
        }
        1 => projected_one_shanten_tenpai_value(observation, hand, decision)
            .map(|projection| one_shanten_agari_ease_projection(observation, projection, decision)),
        _ => None,
    }
}

fn projected_tenpai_value(
    observation: &Observation,
    hand: &[u32],
    pending_call: Option<&Action>,
    decision: &CpuDecisionContext,
) -> Option<f64> {
    let player = observation.player_id as usize;
    let concealed = hand
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect::<Vec<_>>();
    let mut melds = observation.melds[player].clone();
    if let Some(action) = pending_call {
        let meld_type = match action.action_type {
            ActionType::Chi => riichienv_core::types::MeldType::Chi,
            ActionType::Pon => riichienv_core::types::MeldType::Pon,
            ActionType::Daiminkan => riichienv_core::types::MeldType::Daiminkan,
            ActionType::Ankan => riichienv_core::types::MeldType::Ankan,
            ActionType::Kakan => riichienv_core::types::MeldType::Kakan,
            _ => return None,
        };
        let mut tiles = action.consume_tiles.clone();
        if let Some(tile) = action.tile {
            tiles.push(tile);
        }
        melds.push(riichienv_core::types::Meld::new(
            meld_type,
            tiles,
            action.action_type != ActionType::Ankan,
            -1,
            action.tile,
        ));
    }
    let evaluator = HandEvaluator::new(concealed.clone(), melds.clone());
    let waits = evaluator.get_waits_u8();
    if waits.is_empty() {
        return None;
    }

    let closed = melds.iter().all(|meld| !meld.opened);
    let mut weighted_points = 0.0;
    let mut total_remaining = 0.0;
    for wait in waits {
        let remaining = decision.attack_live_copies(wait as usize);
        if remaining <= 0.01 {
            continue;
        }
        let win_tile = wait.saturating_mul(4);
        let ron = projected_win_result_for_hand(
            observation,
            concealed.clone(),
            melds.clone(),
            win_tile,
            ActionType::Ron,
            closed,
        );
        let tsumo = projected_win_result_for_hand(
            observation,
            concealed.clone(),
            melds.clone(),
            win_tile,
            ActionType::Tsumo,
            closed,
        );
        let ron_points = ron.map_or(0.0, |result| f64::from(result.ron_agari));
        let tsumo_points = tsumo.map_or(0.0, |result| {
            if player == observation.oya as usize {
                f64::from(result.tsumo_agari_ko) * 3.0
            } else {
                f64::from(result.tsumo_agari_oya) + f64::from(result.tsumo_agari_ko) * 2.0
            }
        });
        // Wait width belongs to the speed term. Remaining copies are only used
        // to average the point value of different waits, avoiding double count.
        // The copy weight is conditioned on the same public-state/opponent model
        // as the discard decision, so a likely-live dora wait keeps its value.
        let expected_points = ron_points * 0.65 + tsumo_points * 0.35;
        weighted_points += expected_points * remaining;
        total_remaining += remaining;
    }
    if total_remaining <= 0.01 {
        return None;
    }
    Some((weighted_points / total_remaining / 100.0).clamp(0.0, 180.0))
}

fn small_combination(n: u8, k: usize) -> f64 {
    match k {
        0 => 1.0,
        1 => f64::from(n),
        2 => f64::from(n.saturating_mul(n.saturating_sub(1))) / 2.0,
        3 => {
            f64::from(
                n.saturating_mul(n.saturating_sub(1))
                    .saturating_mul(n.saturating_sub(2)),
            ) / 6.0
        }
        4 => {
            f64::from(
                n.saturating_mul(n.saturating_sub(1))
                    .saturating_mul(n.saturating_sub(2))
                    .saturating_mul(n.saturating_sub(3)),
            ) / 24.0
        }
        _ => 0.0,
    }
}

/// Exact public-information posterior for total ura-dora han. The hidden ura
/// indicators are sampled without replacement from physical copies that have
/// not appeared in our hand, rivers, melds, visible indicators, simulated
/// future events, or the winning tile. This directly captures facts such as
/// "all predecessor indicators of my triplet are already visible".
fn ura_indicator_distribution(
    public: &PublicDecisionState,
    completed_counts: &[u8; 34],
    future_seen: &[u8; 34],
    winning_tile_type: u8,
    indicator_count: usize,
) -> UraIndicatorDistribution {
    let indicator_count = indicator_count.min(MAX_URA_INDICATORS);
    if indicator_count == 0 {
        return UraIndicatorDistribution::default();
    }

    let remaining_by_type = std::array::from_fn::<_, 34, _>(|tile_type| {
        let public_remaining = 4u8.saturating_sub(public.visible_counts[tile_type]);
        let after_future = public_remaining.saturating_sub(future_seen[tile_type]);
        after_future.saturating_sub(u8::from(tile_type == usize::from(winning_tile_type)))
    });
    let remaining_total = remaining_by_type
        .iter()
        .map(|&count| usize::from(count))
        .sum::<usize>();
    if remaining_total < indicator_count {
        return UraIndicatorDistribution::default();
    }

    let mut weights = [[0.0; MAX_URA_HAN + 1]; MAX_URA_INDICATORS + 1];
    weights[0][0] = 1.0;

    for (tile_type, &available) in remaining_by_type.iter().enumerate() {
        if available == 0 {
            continue;
        }
        let previous_weights = weights;
        weights = [[0.0; MAX_URA_HAN + 1]; MAX_URA_INDICATORS + 1];
        let per_indicator_han =
            usize::from(completed_counts[usize::from(next_dora_type(tile_type as u8))]);

        for selected in 0..=indicator_count {
            for ura_han in 0..=MAX_URA_HAN {
                let previous = previous_weights[selected][ura_han];
                if previous <= 0.0 {
                    continue;
                }
                let max_choose = usize::from(available).min(indicator_count - selected);
                for choose in 0..=max_choose {
                    let next_selected = selected + choose;
                    let next_han = ura_han + choose * per_indicator_han;
                    if next_han > MAX_URA_HAN {
                        continue;
                    }
                    let contribution = previous * small_combination(available, choose);
                    if contribution <= 0.0 {
                        continue;
                    }
                    weights[next_selected][next_han] += contribution;
                }
            }
        }
    }

    let total = weights[indicator_count].iter().sum::<f64>();
    if total <= 1.0e-15 {
        return UraIndicatorDistribution::default();
    }
    let mut result = UraIndicatorDistribution {
        mass_by_han: [0.0; MAX_URA_HAN + 1],
    };
    for ura_han in 0..=MAX_URA_HAN {
        result.mass_by_han[ura_han] = weights[indicator_count][ura_han] / total;
    }
    result
}

fn projected_win_conditions(
    observation: &Observation,
    action_type: ActionType,
    assume_riichi: bool,
) -> Conditions {
    let player = observation.player_id as usize;
    Conditions {
        tsumo: action_type == ActionType::Tsumo,
        riichi: observation.riichi_declared[player] || assume_riichi,
        double_riichi: observation.double_riichi_declared[player],
        ippatsu: false,
        haitei: false,
        houtei: false,
        player_wind: Wind::from((observation.player_id + 4 - observation.oya) % 4),
        round_wind: Wind::from(observation.round_wind),
        riichi_sticks: observation.riichi_sticks,
        honba: u32::from(observation.honba),
        counted_yakuman_enabled: true,
        double_wind_pair_fu: false,
        kiriage_mangan_enabled: true,
        ..Default::default()
    }
}

fn win_score_outcome(
    observation: &Observation,
    action_type: ActionType,
    result: &riichienv_core::types::WinResult,
    probability: f64,
) -> WinScoreOutcome {
    let player = observation.player_id as usize;
    let total_points = if action_type == ActionType::Ron {
        result.ron_agari
    } else if player == observation.oya as usize {
        result.tsumo_agari_ko.saturating_mul(3)
    } else {
        result
            .tsumo_agari_oya
            .saturating_add(result.tsumo_agari_ko.saturating_mul(2))
    };
    WinScoreOutcome {
        probability,
        total_points,
        ron_payment: result.ron_agari,
        tsumo_oya_payment: result.tsumo_agari_oya,
        tsumo_ko_payment: result.tsumo_agari_ko,
    }
}

fn win_score_outcome_with_ura_han(
    observation: &Observation,
    action_type: ActionType,
    base: &riichienv_core::types::WinResult,
    ura_han: usize,
    probability: f64,
) -> WinScoreOutcome {
    // Ura-dora changes only han. Fu, yaku legality, and hand division are
    // already fixed by the base evaluator result, so rerunning the complete
    // hand evaluator for every probability bin would waste most CPU time.
    if base.yakuman || ura_han == 0 {
        return win_score_outcome(observation, action_type, base, probability);
    }
    let raw_han = base.han.saturating_add(ura_han as u32);
    let mut scoring_han = raw_han.min(12) as u8;
    if (scoring_han == 4 && base.fu == 30) || (scoring_han == 3 && base.fu == 60) {
        scoring_han = 5;
    }
    let score = riichienv_core::score::calculate_score(
        scoring_han,
        base.fu.min(u32::from(u8::MAX)) as u8,
        observation.player_id == observation.oya,
        action_type == ActionType::Tsumo,
        u32::from(observation.honba),
        4,
    );
    WinScoreOutcome {
        probability,
        total_points: score.total,
        ron_payment: score.pay_ron,
        tsumo_oya_payment: score.pay_tsumo_oya,
        tsumo_ko_payment: score.pay_tsumo_ko,
    }
}

fn projected_win_score_distribution_for_hand(
    observation: &Observation,
    decision: &CpuDecisionContext,
    hand: &[u8],
    melds: &[riichienv_core::types::Meld],
    future_seen: &[u8; 34],
    win_tile: u8,
    action_type: ActionType,
    assume_riichi: bool,
) -> Option<ProjectedWinScoreDistribution> {
    let mut key_hand = hand.to_vec();
    key_hand.sort_unstable();
    let mut key_melds = Vec::with_capacity(melds.len() * 7);
    for meld in melds {
        key_melds.push(meld.meld_type as u8);
        key_melds.push(u8::from(meld.opened));
        let mut tiles = meld.tiles.clone();
        tiles.sort_unstable();
        key_melds.push(tiles.len() as u8);
        key_melds.extend(tiles);
    }
    // Future draws affect only the ura distribution, not ordinary scoring.
    // Reuse the same exact score across rollout paths when ura is disabled.
    let has_ura = (observation.riichi_declared[observation.player_id as usize] || assume_riichi)
        && decision.capabilities.exact_ura_score_distribution
        && observation
            .dora_indicators
            .iter()
            .any(|&tile| u8::try_from(tile).is_ok());
    let key = ProjectedWinScoreCacheKey {
        hand: key_hand,
        melds: key_melds,
        future_seen: if has_ura { *future_seen } else { [0; 34] },
        win_tile,
        tsumo: action_type == ActionType::Tsumo,
        assume_riichi,
    };
    if let Some(cached) = decision.projected_win_score_cache.borrow().get(&key) {
        return *cached;
    }

    let projection = (|| {
        let evaluator = HandEvaluator::new(hand.to_vec(), melds.to_vec());
        let conditions = projected_win_conditions(observation, action_type, assume_riichi);
        let dora_indicators = observation
            .dora_indicators
            .iter()
            .filter_map(|&tile| u8::try_from(tile).ok())
            .collect::<Vec<_>>();
        let riichi = conditions.riichi;
        let indicator_count = dora_indicators.len();
        let base = evaluator.calc(win_tile, dora_indicators, vec![], Some(conditions));
        if !base.is_win {
            return None;
        }
        let base_outcome = win_score_outcome(observation, action_type, &base, 1.0);
        if !riichi || indicator_count == 0 || !decision.capabilities.exact_ura_score_distribution {
            let mut score_mass = WinScoreMass::default();
            score_mass.add(base_outcome);
            return Some(ProjectedWinScoreDistribution {
                score_mass,
                ..Default::default()
            });
        }

        // full_hand retains all physical copies, including the fourth kan
        // tile; the evaluator's separate normalized hand is not used here.
        let mut completed_counts = evaluator.full_hand.counts;
        completed_counts[usize::from(win_tile / 4)] =
            completed_counts[usize::from(win_tile / 4)].saturating_add(1);
        let ura = ura_indicator_distribution(
            &decision.public,
            &completed_counts,
            future_seen,
            win_tile / 4,
            indicator_count,
        );
        let mut projection = ProjectedWinScoreDistribution::default();
        for ura_han in 0..=MAX_URA_HAN {
            let probability = ura.mass_by_han[ura_han];
            if probability <= 1.0e-15 {
                continue;
            }
            let outcome = win_score_outcome_with_ura_han(
                observation,
                action_type,
                &base,
                ura_han,
                probability,
            );
            projection.score_mass.add(outcome);
            projection.expected_ura_han += probability * ura_han as f64;
            if ura_han > 0 {
                projection.any_ura_probability += probability;
                if outcome.total_points > base_outcome.total_points {
                    projection.ura_score_increase_probability += probability;
                } else {
                    projection.ura_no_point_change_probability += probability;
                }
            }
        }
        Some(projection)
    })();
    decision
        .projected_win_score_cache
        .borrow_mut()
        .insert(key, projection);
    projection
}

fn projected_win_result_for_hand(
    observation: &Observation,
    hand: Vec<u8>,
    melds: Vec<riichienv_core::types::Meld>,
    win_tile: u8,
    action_type: ActionType,
    assume_riichi: bool,
) -> Option<riichienv_core::types::WinResult> {
    let evaluator = HandEvaluator::new(hand, melds);
    let conditions = projected_win_conditions(observation, action_type, assume_riichi);
    let dora_indicators = observation
        .dora_indicators
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect();
    let result = evaluator.calc(win_tile, dora_indicators, vec![], Some(conditions));
    result.is_win.then_some(result)
}

fn value_score_after_call(observation: &Observation, hand: &[u32], action: &Action) -> f64 {
    let player = observation.player_id as usize;
    let mut all_tiles = hand.to_vec();
    for meld in &observation.melds[player] {
        all_tiles.extend(meld.tiles.iter().map(|&tile| u32::from(tile)));
    }
    all_tiles.extend(action.consume_tiles.iter().map(|&tile| u32::from(tile)));
    if let Some(tile) = action.tile {
        all_tiles.push(u32::from(tile));
    }
    let remains_closed = action.action_type == ActionType::Ankan
        && observation.melds[player].iter().all(|meld| !meld.opened);
    score_tile_value(observation, &all_tiles, remains_closed)
}

fn score_tile_value(observation: &Observation, tiles: &[u32], closed: bool) -> f64 {
    let mut counts = [0u8; 34];
    let mut suit_counts = [0u8; 3];
    let mut honors = 0u8;
    let mut simple_count = 0u8;
    let mut red_dora = 0u8;
    for &tile in tiles {
        let tile_type = (tile / 4) as usize;
        counts[tile_type] += 1;
        if tile_type < 27 {
            suit_counts[tile_type / 9] += 1;
            if (1..=7).contains(&(tile_type % 9)) {
                simple_count += 1;
            }
        } else {
            honors += 1;
        }
        if matches!(tile, 16 | 52 | 88) {
            red_dora += 1;
        }
    }

    let dora_types: Vec<u8> = observation
        .dora_indicators
        .iter()
        .map(|tile| next_dora_type((tile / 4) as u8))
        .collect();
    let dora_count: u8 = dora_types
        .iter()
        .map(|&tile_type| counts[tile_type as usize])
        .sum();
    let seat_wind = 27 + (observation.player_id + 4 - observation.oya) % 4;
    let round_wind = 27 + observation.round_wind;
    let mut yakuhai = 0.0;
    for tile_type in [31u8, 32, 33, seat_wind, round_wind] {
        yakuhai += match counts[tile_type as usize] {
            3.. => 16.0,
            2 => 7.0,
            _ => 0.0,
        };
    }

    let dominant_suit = *suit_counts.iter().max().unwrap_or(&0);
    let suited_total: u8 = suit_counts.iter().sum();
    let flush_value = if dominant_suit + honors == tiles.len() as u8 && dominant_suit >= 7 {
        if honors == 0 { 24.0 } else { 17.0 }
    } else if dominant_suit >= suited_total.saturating_sub(2) && dominant_suit >= 7 {
        8.0
    } else {
        0.0
    };
    let pair_count = counts.iter().filter(|&&count| count >= 2).count();
    let triplet_count = counts.iter().filter(|&&count| count >= 3).count();
    let pair_value = if pair_count >= 4 { 9.0 } else { 0.0 };
    let triplet_value = if triplet_count >= 2 {
        triplet_count as f64 * 4.0
    } else {
        0.0
    };
    let tanyao_value = if !tiles.is_empty() && usize::from(simple_count) * 10 >= tiles.len() * 8 {
        8.0
    } else {
        0.0
    };

    8.0 + f64::from(dora_count) * 18.0
        + f64::from(red_dora) * 18.0
        + yakuhai
        + flush_value
        + pair_value
        + triplet_value
        + tanyao_value
        + if closed { 6.0 } else { 0.0 }
}

fn hand_value_reason_strings(
    observation: &Observation,
    concealed_after_discard: &[u32],
) -> Vec<String> {
    let player = observation.player_id as usize;
    let mut all_tiles = concealed_after_discard.to_vec();
    for meld in &observation.melds[player] {
        all_tiles.extend(meld.tiles.iter().map(|&tile| u32::from(tile)));
    }
    let mut counts = [0u8; 34];
    let mut red_dora = 0u8;
    for &tile in &all_tiles {
        counts[(tile / 4) as usize] += 1;
        if matches!(tile, 16 | 52 | 88) {
            red_dora += 1;
        }
    }
    let dora_types = observation
        .dora_indicators
        .iter()
        .map(|tile| next_dora_type((tile / 4) as u8))
        .collect::<Vec<_>>();
    let dora_count: u8 = dora_types
        .iter()
        .map(|&tile_type| counts[tile_type as usize])
        .sum();
    let mut reasons = Vec::new();
    if dora_count > 0 || red_dora > 0 {
        reasons.push(format!(
            "打点材料はドラ{}枚・赤ドラ{}枚です。",
            dora_count, red_dora
        ));
    }
    let seat_wind = 27 + (observation.player_id + 4 - observation.oya) % 4;
    let round_wind = 27 + observation.round_wind;
    let value_honor_names = [
        (31u8, "白"),
        (32, "發"),
        (33, "中"),
        (seat_wind, "自風"),
        (round_wind, "場風"),
    ];
    let value_shapes = value_honor_names
        .into_iter()
        .filter_map(|(tile_type, name)| match counts[tile_type as usize] {
            3.. => Some(format!("{}刻子", name)),
            2 => Some(format!("{}対子", name)),
            _ => None,
        })
        .collect::<Vec<_>>();
    if !value_shapes.is_empty() {
        reasons.push(format!("役牌候補は{}です。", value_shapes.join(", ")));
    }
    if observation.melds[player].iter().all(|meld| !meld.opened) {
        reasons.push("門前を維持しており、リーチ・門前ツモの打点経路があります。".to_string());
    } else {
        reasons.push(format!(
            "副露{}組のため、確定役とドラを中心に手牌価値を見ています。",
            observation.melds[player]
                .iter()
                .filter(|meld| meld.opened)
                .count()
        ));
    }
    if reasons.is_empty() {
        reasons.push("明確な打点材料が少なく、速度を優先しやすい手牌です。".to_string());
    }
    reasons
}

fn push_fold_risk_scale(observation: &Observation, shanten: i32, value: f64) -> f64 {
    let riichi_count = observation
        .riichi_declared
        .iter()
        .enumerate()
        .filter(|(player, declared)| **declared && *player != observation.player_id as usize)
        .count();
    let base = if riichi_count > 0 {
        let hand_factor = match shanten {
            i if i <= 0 => 0.85,
            1 => 1.15,
            _ => 1.45,
        };
        let value_factor = if value >= 70.0 {
            0.78
        } else if value >= 48.0 {
            0.9
        } else {
            1.0
        };
        hand_factor * value_factor * (1.0 + (riichi_count.saturating_sub(1) as f64) * 0.18)
    } else if observation
        .melds
        .iter()
        .enumerate()
        .any(|(player, melds)| player != observation.player_id as usize && melds.len() >= 2)
    {
        0.52
    } else if observation
        .discards
        .iter()
        .enumerate()
        .any(|(player, river)| player != observation.player_id as usize && river.len() >= 12)
    {
        match shanten {
            value if value <= 0 => 0.50,
            1 => 0.85,
            _ => 1.30,
        }
    } else {
        0.18
    };
    let player = observation.player_id as usize;
    let own_hand_is_open = observation.melds[player].iter().any(|meld| meld.opened);
    base * (if own_hand_is_open { 1.32 } else { 1.0 })
        * benchmark_push_fold_risk_multiplier(observation, own_hand_is_open, shanten)
}

fn benchmark_push_fold_risk_multiplier(
    _observation: &Observation,
    _own_hand_is_open: bool,
    _shanten: i32,
) -> f64 {
    1.0
}

fn danger_explanation_snapshots(
    observation: &Observation,
    tile: u8,
    decision: &CpuDecisionContext,
) -> Vec<DangerExplanationSnapshot> {
    let tile_type = tile / 4;
    let visible = visible_counts(observation);
    let context = decision.public.match_context;
    let rank_before = rank_of(&context.scores, context.player);
    (0..4)
        .filter(|&target| target != observation.player_id as usize)
        .filter(|&target| threat_weight(observation, target) > 0.0)
        .map(|target| {
            let value = estimate_opponent_value_with_belief(
                observation,
                target,
                tile,
                &decision.opponent_beliefs.beliefs[target],
            );
            let expected_points = value.expected_points.round().max(0.0) as i32;
            let mut reasons =
                danger_reason_strings(observation, target, tile_type, &visible, decision);
            if expected_points > 0 {
                let mut projected_scores = context.scores;
                projected_scores[context.player] =
                    projected_scores[context.player].saturating_sub(expected_points);
                projected_scores[target] = projected_scores[target].saturating_add(expected_points);
                let rank_after = rank_of(&projected_scores, context.player);
                reasons.push(format!(
                    "約{}点を放銃すると自分は{}点から{}点になり、順位は{}位から{}位の見込みです。",
                    expected_points,
                    context.scores[context.player],
                    projected_scores[context.player],
                    rank_before + 1,
                    rank_after + 1
                ));
            }
            DangerExplanationSnapshot {
                player: target as u8,
                danger_score: tile_danger_against(
                    observation,
                    target,
                    tile_type,
                    &visible,
                    decision,
                )
                .round()
                .clamp(0.0, 100.0) as u8,
                pass_probability: riichi_pass_probability(observation, target, tile_type, decision),
                expected_points,
                mangan_probability: percent(value.mangan_or_more_probability),
                reasons,
                wait_examples: if genbutsu_types_against(observation, target)
                    [usize::from(tile_type)]
                {
                    Vec::new()
                } else {
                    coaching_wait_examples_with_belief(
                        observation,
                        target,
                        tile_type,
                        &decision.opponent_beliefs.beliefs[target],
                    )
                },
            }
        })
        .collect()
}

/// Converts the relative wait-support posterior into a calibrated probability
/// for a tile that is actually available in Orbit's hand. Complete-information
/// replay evaluation fixed the expected live wait-type prior at 2.0; the same
/// value was stable across the 935000, 937000, and 981249-981256 wall groups.
/// Only riichi opponents receive a value because their tenpai and yaku are
/// public facts. Genbutsu remains an exact 100% pass for ron.
/// Calibrated type-level ron probability for a single physical discard.
///
/// This is deliberately kept as an f64 internal primitive. The navigator's
/// integer pass percentage is only a presentation wrapper; candidate policies
/// must not make decisions from the rounded value.
/// Tile types another player discarded after `target` declared riichi. The
/// riichi hand is permanently furiten on every such type, so they are public
/// genbutsu (the tutorial teaches this; the engine enforces it). Only public
/// information is used. Within one go-around the dealer discards first, so
/// seat q's discard number k comes after the riichi player's discard number k
/// exactly when q sits after the riichi player in dealer order; otherwise q's
/// discard k+1 is the first one after it. Calls (by anyone but the
/// riichi player, who is closed) can advance a river by one discard relative
/// to the riichi player's, so that count is added to the threshold. A tile
/// discarded before the riichi is therefore never mistaken for a passed one;
/// in games with calls a few genuine passes are missed instead.
fn passed_tile_types_after_riichi(observation: &Observation, target: usize) -> [bool; 34] {
    let mut passed = [false; 34];
    if target >= 4 || !observation.riichi_declared[target] {
        return passed;
    }
    if let Some(types) = &observation.riichi_passed_tile_types {
        for &tile_type in &types[target] {
            if tile_type < 34 {
                passed[usize::from(tile_type)] = true;
            }
        }
        return passed;
    }
    let Some(declaration) = observation.riichi_sutehais[target] else {
        return passed;
    };
    let river = &observation.discards[target];
    let Some(index) = river
        .iter()
        .rposition(|&tile| tile == u32::from(declaration))
        .or_else(|| {
            river
                .iter()
                .rposition(|&tile| tile / 4 == u32::from(declaration / 4))
        })
    else {
        return passed;
    };
    let lead: usize = (0..4)
        .filter(|&seat| seat != target)
        .map(|seat| {
            observation.melds[seat]
                .iter()
                .filter(|meld| {
                    matches!(
                        meld.meld_type,
                        MeldType::Chi | MeldType::Pon | MeldType::Daiminkan | MeldType::Kakan
                    )
                })
                .count()
        })
        .sum();
    let oya = usize::from(observation.oya) % 4;
    let order = |seat: usize| (seat + 4 - oya) % 4;
    for seat in 0..4 {
        if seat == target {
            continue;
        }
        let same_round_is_after = order(seat) > order(target);
        let threshold = index + usize::from(!same_round_is_after) + lead;
        for (index, &tile) in observation.discards[seat]
            .iter()
            .enumerate()
            .skip(threshold)
        {
            if observation.barrier_protected_discards[seat].contains(&index) {
                continue;
            }
            if let Ok(tile_type) = usize::try_from(tile / 4)
                && tile_type < 34
            {
                passed[tile_type] = true;
            }
        }
    }
    passed
}

/// Same-go-around pass (合わせ打ち): when the most recent discard on the table
/// is our kamicha's, no other opponent has drawn since, so each of them either
/// passed on that type (temporary furiten until their next draw) or does not
/// wait on it. Either way it cannot be ronned by them now. Public information.
fn doujun_passed_type(observation: &Observation) -> Option<usize> {
    let player = usize::from(observation.player_id);
    let kamicha = (player + 3) % 4;
    match (observation.last_discard_player, observation.last_discard) {
        (Some(seat), Some(tile))
            if usize::from(seat) == kamicha
                && !observation.barrier_protected_discards[kamicha]
                    .contains(&observation.discards[kamicha].len().saturating_sub(1)) =>
        {
            usize::try_from(tile / 4)
                .ok()
                .filter(|&tile_type| tile_type < 34)
        }
        _ => None,
    }
}

/// Public genbutsu against `target`: its own river, the tiles passed after its
/// riichi declaration and (for the current discard) the kamicha's just-passed
/// tile. Every level uses this (bug fix 2026-09-28: the product previously read
/// only the riichi player's own river, contradicting the tutorial and the
/// engine's own furiten rule).
fn genbutsu_types_against(observation: &Observation, target: usize) -> [bool; 34] {
    genbutsu_types_against_at(observation, target, true)
}

fn genbutsu_types_against_at(
    observation: &Observation,
    target: usize,
    include_doujun: bool,
) -> [bool; 34] {
    let mut safe = passed_tile_types_after_riichi(observation, target);
    if include_doujun
        && target != (usize::from(observation.player_id) + 3) % 4
        && let Some(tile_type) = doujun_passed_type(observation)
    {
        safe[tile_type] = true;
    }
    for &tile in observation.furiten_discards(target) {
        if let Ok(tile_type) = usize::try_from(tile / 4)
            && tile_type < 34
        {
            safe[tile_type] = true;
        }
    }
    safe
}

fn riichi_ron_probability(
    observation: &Observation,
    target: usize,
    tile_type: u8,
    decision: &CpuDecisionContext,
) -> Option<f64> {
    if target >= 4 || !observation.riichi_declared[target] {
        return None;
    }
    let safe = genbutsu_types_against(observation, target);
    let discarded_types = (0u8..34)
        .filter(|&tile| safe[usize::from(tile)])
        .collect::<Vec<_>>();
    if discarded_types.contains(&tile_type) {
        return Some(0.0);
    }
    let total_support = decision.ron_wait_support_total(observation, target);
    if total_support <= f64::EPSILON {
        return None;
    }
    let candidate_support =
        decision.opponent_beliefs.wait_support[target][usize::from(tile_type)].max(0.0);
    if candidate_support <= f64::EPSILON {
        return Some(0.0);
    }
    Some((2.0 * candidate_support / total_support).clamp(0.001, 0.95))
}

fn riichi_pass_probability(
    observation: &Observation,
    target: usize,
    tile_type: u8,
    decision: &CpuDecisionContext,
) -> Option<u8> {
    riichi_ron_probability(observation, target, tile_type, decision)
        .map(|hit_probability| percent(1.0 - hit_probability))
}

fn danger_reason_strings(
    observation: &Observation,
    target: usize,
    tile_type: u8,
    visible: &[u8; 34],
    decision: &CpuDecisionContext,
) -> Vec<String> {
    let tile_name = tile_type_name(tile_type);
    let discards = &observation.discards[target];
    let flags = &observation.tsumogiri_flags[target];
    let safe = genbutsu_types_against(observation, target);
    let discarded_types = (0u8..34)
        .filter(|&tile| safe[usize::from(tile)])
        .collect::<Vec<_>>();
    if let Some(index) = discards
        .iter()
        .enumerate()
        .filter(|(index, _)| !observation.barrier_protected_discards[target].contains(index))
        .filter(|(_, discard)| (**discard / 4) as u8 == tile_type)
        .map(|(index, _)| index)
        .last()
    {
        return vec![format!(
            "{}は相手の{}巡目の河にあるため、ロンに対しては現物です。",
            tile_name,
            index + 1
        )];
    }
    if passed_tile_types_after_riichi(observation, target)[usize::from(tile_type)] {
        return vec![format!(
            "{}はリーチ後に他家が切って通った牌なので、リーチ者に対しては現物です。",
            tile_name
        )];
    }
    if target != (usize::from(observation.player_id) + 3) % 4
        && doujun_passed_type(observation) == Some(usize::from(tile_type))
    {
        return vec![format!(
            "{}は直前の上家の打牌で通ったため、この打牌では同巡の相手にロンされません。",
            tile_name
        )];
    }
    let hand_read_evidence = crate::opponent_value::hand_read_evidence(observation, target);
    let feasibility = hand_read_evidence
        .as_ref()
        .map(|evidence| crate::wait_shape_inference::ron_route_feasibility(evidence, tile_type));
    if feasibility.is_some_and(|routes| !routes.any()) {
        let mut reasons = vec![format!(
            "{}で和了する形は、見えている牌と相手の捨て牌からすべて除外できます。この相手にはロンされません。",
            tile_name
        )];
        if let Some(evidence) = hand_read_evidence.as_ref()
            && (tile_type >= 27 || matches!(tile_type % 9 + 1, 1 | 9))
        {
            if evidence.meld_count > 0 {
                reasons.push(format!(
                    "相手は{}組鳴いているので、鳴かずに作る国士無双は成立しません。",
                    evidence.meld_count
                ));
            }
            let blockers =
                crate::wait_shape_inference::kokushi_blocking_yaochu(evidence, tile_type)
                    .into_iter()
                    .map(tile_type_name)
                    .collect::<Vec<_>>();
            if !blockers.is_empty() {
                reasons.push(format!(
                    "国士無双に必要な{}は、自分の手牌と卓に4枚すべて見えています。相手が持てないので、国士無双の待ちもありません。",
                    blockers.join("・")
                ));
            }
        }
        return reasons;
    }
    let mut reasons = Vec::new();
    if observation.riichi_declared[target] {
        reasons.push("相手はリーチしているので、あと1枚で和了できる状態です。".to_string());
    } else if !observation.melds[target].is_empty() {
        reasons.push(format!(
            "相手は{}組鳴いています。手が進んでいる可能性がありますが、テンパイかは未確認です。",
            observation.melds[target].len()
        ));
    } else {
        reasons.push(format!(
            "相手の捨て牌は{}枚です。終盤なので、リーチしていない手のテンパイも警戒します。",
            discards.len()
        ));
    }

    if tile_type >= 27 {
        if visible[usize::from(tile_type)] >= 4
            && feasibility.is_some_and(|routes| routes.kokushi_only())
        {
            reasons.push(format!(
                "{}は自分の手牌を含めて4枚見えています。ただし、国士無双でこの牌だけを待っている可能性は残るので、安全とは言い切れません。",
                tile_name
            ));
        }
        reasons.push(format!(
            "{}は自分の手牌を含めて{}枚見えています。字牌には順子の待ちはないので、相手が残りを対子や単騎に使えるかを確認します。",
            tile_name, visible[tile_type as usize]
        ));
    } else {
        if visible[tile_type as usize] >= 4 {
            let routes = feasibility.unwrap_or_default();
            let mut remaining_routes = Vec::new();
            if routes.sequence {
                remaining_routes.push("順子待ち");
            }
            if routes.kokushi_single || routes.kokushi_thirteen_sided {
                remaining_routes.push("国士単騎");
            }
            reasons.push(format!(
                "{}は自分の手牌を含めて4枚見えています。それでも、切った1枚が{}の和了牌になる可能性は残っています。",
                tile_name,
                remaining_routes.join("・")
            ));
        }
        let anchors = suji_anchors(tile_type);
        let suit = tile_type / 9;
        let anchor_evidence = anchors
            .iter()
            .filter_map(|rank| {
                let anchor = suit * 9 + rank - 1;
                discarded_types
                    .iter()
                    .rposition(|&discard| discard == anchor)
                    .map(|index| {
                        let origin = if flags.get(index).copied().unwrap_or(false) {
                            "ツモ切り"
                        } else {
                            "手出し"
                        };
                        format!("{}巡目の{}{}", index + 1, tile_type_name(anchor), origin)
                    })
            })
            .collect::<Vec<_>>();
        let (suji, trap) = suji_status(observation, target, tile_type, &discarded_types);
        if !anchor_evidence.is_empty() {
            let status = match suji {
                SujiStatus::Full => "両筋",
                SujiStatus::Partial => "片筋",
                SujiStatus::None => "無筋",
            };
            reasons.push(format!(
                "相手の{}を確認できるため、{}です{}。",
                anchor_evidence.join("・"),
                status,
                if trap {
                    "が、リーチ宣言の近くで切った牌なので、両面以外の待ちにも注意が必要です"
                } else {
                    ""
                }
            ));
        } else {
            reasons.push(format!(
                "{}は相手の現物ではなく、両面待ちを消せる筋の牌も捨てられていません。",
                tile_name
            ));
        }

        let recent_matagi = discards
            .iter()
            .enumerate()
            .rev()
            .filter(|(index, _)| !flags.get(*index).copied().unwrap_or(false))
            .take(3)
            .find(|(_, discard)| is_matagi_target((**discard / 4) as u8, tile_type));
        if let Some((index, discard)) = recent_matagi {
            reasons.push(format!(
                "相手は{}巡目に{}を手出ししています。近くの形を組み替えた可能性があり、またぎ筋の待ちを警戒します（推測）。",
                index + 1,
                tile_type_name((discard / 4) as u8)
            ));
        }
        if both_adjacent_tiles_were_tedashi(observation, target, tile_type) {
            reasons.push(format!(
                "相手は{}の両隣の牌を手出ししています。近くの形を手放した可能性がありますが、同じ牌を引き直すこともあります。",
                tile_name
            ));
        }
        let wall_tiles = (tile_type.saturating_sub(2)..=tile_type.saturating_add(2))
            .filter(|&candidate| candidate < 27 && candidate / 9 == tile_type / 9)
            .filter(|&candidate| candidate != tile_type && visible[candidate as usize] >= 3)
            .map(|candidate| {
                format!(
                    "{}{}枚見え",
                    tile_type_name(candidate),
                    visible[candidate as usize]
                )
            })
            .collect::<Vec<_>>();
        if feasibility.map(|routes| routes.sequence).unwrap_or(true) && !wall_tiles.is_empty() {
            reasons.push(format!(
                "{}です。相手が順子待ちに使える組み合わせは少なくなりますが、単騎や対子の待ちは別に確認が必要です。",
                wall_tiles.join("・")
            ));
        }
    }

    let wait_support = decision.opponent_beliefs.wait_support[target][usize::from(tile_type)];
    if wait_support >= 1.08 {
        reasons.push(format!(
            "河と鳴いた牌から、{}を待ちに使う可能性は他の局面より高めと推測しています。待ちの断定ではありません。",
            tile_name
        ));
    } else if wait_support <= 0.92 {
        reasons.push(format!(
            "河と鳴いた牌から、{}を待ちに使う可能性は低めと推測しています。ただし、安全が確定した牌ではありません。",
            tile_name
        ));
    }
    if is_dora_type(observation, tile_type) {
        reasons.push(format!(
            "{}はドラです。相手が手に残している可能性と、放銃したときの点数の両方に注意します。",
            tile_name
        ));
    }
    if is_value_honor_for(observation, target, tile_type)
        && feasibility.is_some_and(|routes| routes.shanpon)
    {
        reasons.push(format!(
            "{}は相手の役牌です。対子で残して、3枚目を待っている可能性があります。",
            tile_name
        ));
    }
    if flush_threat(observation, target, tile_type) {
        reasons.push(format!(
            "相手の鳴いた牌は色や字牌が偏っています。{}は{}にも使えるので警戒します（推測）。",
            tile_name,
            if tile_type >= 27 {
                "混一色や字一色"
            } else {
                "その色の染め手"
            }
        ));
    }
    reasons
}

fn discard_danger(observation: &Observation, tile_type: u8, decision: &CpuDecisionContext) -> f64 {
    aggregate_discard_danger(observation, tile_type.saturating_mul(4), false, decision)
        .clamp(0.0, 100.0)
}

fn discard_risk_cost(observation: &Observation, tile: u8, decision: &CpuDecisionContext) -> f64 {
    aggregate_discard_danger(observation, tile, true, decision).clamp(0.0, 160.0)
}

fn aggregate_discard_danger(
    observation: &Observation,
    tile: u8,
    include_match_consequence: bool,
    decision: &CpuDecisionContext,
) -> f64 {
    let tile_type = tile / 4;
    let visible = visible_counts(observation);
    let context = decision.public.match_context;
    let mut threats = Vec::new();
    for target in 0..4 {
        if target == observation.player_id as usize {
            continue;
        }
        let threat_weight = threat_weight(observation, target);
        if threat_weight <= 0.0 {
            continue;
        }
        let consequence = if include_match_consequence {
            let base = deal_in_impact_multiplier_with_belief(
                observation,
                &context,
                target,
                tile,
                &decision.opponent_beliefs.beliefs[target],
            );
            if strategy_rank_loss_safety_enabled() {
                let strategy = strategic_policy(&context);
                let rank_loss = deal_in_rank_loss_probability_with_belief(
                    observation,
                    &context,
                    target,
                    tile,
                    &decision.opponent_beliefs.beliefs[target],
                );
                // Rank loss is an additional safety consequence, never an
                // attack signal. The phase gate keeps opening hands from
                // overreacting to provisional seat-order ties.
                base * (1.0 + rank_loss * strategy.phase_strength * 0.35)
            } else {
                base
            }
        } else {
            1.0
        };
        threats.push(
            tile_danger_against(observation, target, tile_type, &visible, decision)
                * threat_weight
                * decision.skill_signals.multiplier(target)
                * consequence,
        );
    }
    threats.sort_by(|left, right| right.partial_cmp(left).unwrap_or(Ordering::Equal));
    let Some(&largest) = threats.first() else {
        return 0.0;
    };
    let secondary: f64 =
        threats.iter().skip(1).sum::<f64>() * benchmark_secondary_threat_weight(observation);
    largest + secondary
}

fn benchmark_secondary_threat_weight(_observation: &Observation) -> f64 {
    0.22
}

fn threat_weight(observation: &Observation, target: usize) -> f64 {
    if observation.riichi_declared[target] {
        return 1.0;
    }
    let meld_count = observation.melds[target].len();
    let turn = observation.discards[target].len();
    match meld_count {
        3.. => 0.78,
        2 => 0.58,
        1 if turn >= 9 => 0.34,
        _ if turn >= 12 => 0.48,
        _ => 0.0,
    }
}

fn has_public_discard_threat(observation: &Observation) -> bool {
    (0..4).any(|target| {
        target != observation.player_id as usize && threat_weight(observation, target) > 0.0
    })
}

fn tile_danger_against(
    observation: &Observation,
    target: usize,
    tile_type: u8,
    visible: &[u8; 34],
    decision: &CpuDecisionContext,
) -> f64 {
    let safe = genbutsu_types_against(observation, target);
    let discarded_types: Vec<u8> = (0u8..34).filter(|&tile| safe[usize::from(tile)]).collect();
    let has_discarded = discarded_types.contains(&tile_type);
    // A tile already discarded by the target is genbutsu for ron regardless
    // of whether that player is closed, open, or has declared riichi.
    if has_discarded {
        return 0.0;
    }
    // A 0 support value is emitted only after every complete-hand family has
    // been disproved from public copy counts (including chiitoitsu/kokushi)
    // and route-level permanent furiten.  Merely seeing four copies of an
    // honor is insufficient: that tile can still be the missing kokushi type.
    if decision.opponent_beliefs.wait_support[target][usize::from(tile_type)] <= f64::EPSILON {
        return 0.0;
    }
    let mut danger = if tile_type >= 27 {
        match visible[tile_type as usize] {
            // Honors cannot complete a sequence. A live honor is therefore
            // safer than an un-suji terminal against a closed tenpai; each
            // additional visible copy sharply removes shanpon/tanki routes.
            // The former 58/31/10 scale reversed that ordering and caused the
            // CPU to push terminals while holding safer honors.
            0..=1 => 30.0,
            2 => 15.0,
            3 => 5.0,
            _ => 0.8,
        }
    } else {
        match tile_type % 9 + 1 {
            1 | 9 => 38.0,
            2 | 8 => 51.0,
            3 | 7 => 62.0,
            4 | 6 => 71.0,
            5 => 78.0,
            _ => 70.0,
        }
    };
    if tile_type < 27 {
        let (suji, trap) = suji_status(observation, target, tile_type, &discarded_types);
        danger *= match (suji, trap) {
            (SujiStatus::Full, false) => 0.58,
            (SujiStatus::Partial, false) => 0.78,
            (SujiStatus::Full | SujiStatus::Partial, true) => declaration_suji_trap_factor(),
            (SujiStatus::None, _) => 1.0,
        };
        danger *= sequence_wall_factor(tile_type, visible);
        danger += discard_order_adjustment(observation, target, tile_type);
        if both_adjacent_tiles_were_tedashi(observation, target, tile_type) {
            // Both neighboring tiles leaving the hand weakens ordinary
            // adjacent shapes, but it does not prove that every copy left.
            // The benchmark-only duplicate-aware candidate retains probability
            // for a duplicated neighbor (for example 677p -> discard one 7p)
            // instead of treating two distinct tedashi events as near-exhaustion.
            danger *= adjacent_tedashi_safety_factor(tile_type, visible);
        }
    }

    // Public discards describe more than generic suji: they change which
    // concealed tiles the opponent is likely to retain. A flush-looking river
    // therefore raises wait support inside that suit and lowers it outside.
    // This remains a bounded inference and can never override genbutsu above.
    danger *= decision.opponent_beliefs.wait_support[target][usize::from(tile_type)];

    if is_dora_type(observation, tile_type) {
        danger += 9.0;
    }
    if is_value_honor_for(observation, target, tile_type) {
        danger += 7.0;
    }
    if flush_threat(observation, target, tile_type) {
        danger += 6.0;
    }
    danger.clamp(0.0, 100.0)
}

fn declaration_suji_trap_factor() -> f64 {
    0.86
}

fn adjacent_tedashi_safety_factor(tile_type: u8, visible: &[u8; 34]) -> f64 {
    {
        let _ = (tile_type, visible);
        0.45
    }
}

fn duplicate_aware_adjacent_tedashi_factor(tile_type: u8, visible: &[u8; 34]) -> f64 {
    if tile_type >= 27 || tile_type % 9 == 0 || tile_type % 9 == 8 {
        return 1.0;
    }
    let left = usize::from(tile_type - 1);
    let right = usize::from(tile_type + 1);
    let left_public_remaining = 4u8.saturating_sub(visible[left]);
    let right_public_remaining = 4u8.saturating_sub(visible[right]);
    // One visible copy of each neighbor still leaves three possible duplicate
    // copies on both sides, so the compound signal is only a modest discount.
    // It becomes strong only when public exhaustion independently removes the
    // duplicate explanation. This uses public counts, never the true wall or
    // concealed opponent hand.
    let duplicate_capacity = left_public_remaining.min(right_public_remaining);
    (0.45 + 0.10 * f64::from(duplicate_capacity)).clamp(0.45, 0.75)
}

fn both_adjacent_tiles_were_tedashi(
    observation: &Observation,
    target: usize,
    tile_type: u8,
) -> bool {
    if tile_type >= 27 {
        return false;
    }
    let rank = tile_type % 9;
    if rank == 0 || rank == 8 {
        return false;
    }
    let left = tile_type - 1;
    let right = tile_type + 1;
    let discards = &observation.discards[target];
    let flags = &observation.tsumogiri_flags[target];
    [left, right].into_iter().all(|neighbor| {
        discards.iter().enumerate().any(|(index, &tile)| {
            tile / 4 == u32::from(neighbor) && !flags.get(index).copied().unwrap_or(false)
        })
    })
}

fn suji_status(
    observation: &Observation,
    target: usize,
    tile_type: u8,
    discarded_types: &[u8],
) -> (SujiStatus, bool) {
    let anchors = suji_anchors(tile_type);
    if anchors.is_empty() {
        return (SujiStatus::None, false);
    }
    let suit = tile_type / 9;
    let discarded_anchors: Vec<u8> = anchors
        .iter()
        .copied()
        .map(|rank| suit * 9 + rank - 1)
        .filter(|anchor| discarded_types.contains(anchor))
        .collect();
    let status = match discarded_anchors.len() {
        0 => SujiStatus::None,
        count if count == anchors.len() => SujiStatus::Full,
        _ => SujiStatus::Partial,
    };
    let declaration_type = observation.riichi_sutehais[target].map(|tile| tile / 4);
    let last_tedashi_type = observation.last_tedashis[target].map(|tile| tile / 4);
    let trap = discarded_anchors
        .iter()
        .any(|anchor| Some(*anchor) == declaration_type || Some(*anchor) == last_tedashi_type);
    (status, trap)
}

fn suji_anchors(tile_type: u8) -> Vec<u8> {
    let rank = tile_type % 9 + 1;
    match rank {
        1 => vec![4],
        2 => vec![5],
        3 => vec![6],
        4 => vec![1, 7],
        5 => vec![2, 8],
        6 => vec![3, 9],
        7 => vec![4],
        8 => vec![5],
        9 => vec![6],
        _ => Vec::new(),
    }
}

fn sequence_wall_factor(tile_type: u8, visible: &[u8; 34]) -> f64 {
    let suit_start = tile_type / 9 * 9;
    let rank = (tile_type % 9 + 1) as i8;
    let mut patterns = Vec::new();
    for pair in [
        (rank - 2, rank - 1),
        (rank - 1, rank + 1),
        (rank + 1, rank + 2),
    ] {
        if pair.0 < 1 || pair.1 > 9 {
            continue;
        }
        let counts = [
            visible[(suit_start + (pair.0 as u8 - 1)) as usize],
            visible[(suit_start + (pair.1 as u8 - 1)) as usize],
        ];
        let availability = if counts.iter().any(|&count| count >= 4) {
            0.0
        } else if counts.iter().any(|&count| count == 3) {
            0.35
        } else if counts.iter().any(|&count| count == 2) {
            0.7
        } else {
            1.0
        };
        patterns.push(availability);
    }
    if patterns.is_empty() {
        return 1.0;
    }
    let average = patterns.iter().sum::<f64>() / patterns.len() as f64;
    0.58 + average * 0.42
}

fn discard_order_adjustment(observation: &Observation, target: usize, tile_type: u8) -> f64 {
    let discards = &observation.discards[target];
    let flags = &observation.tsumogiri_flags[target];
    let declaration_index = observation.riichi_sutehais[target].and_then(|declaration| {
        discards
            .iter()
            .rposition(|&discard| discard == u32::from(declaration))
    });
    let cutoff = declaration_index.unwrap_or_else(|| discards.len().saturating_sub(1));
    let tedashi: Vec<(usize, u8)> = discards
        .iter()
        .enumerate()
        .filter(|(index, _)| *index <= cutoff && !flags.get(*index).copied().unwrap_or(false))
        .map(|(index, tile)| (index, (tile / 4) as u8))
        .collect();

    let mut adjustment: f64 = 0.0;
    for (distance, (_, discarded)) in tedashi.iter().rev().take(3).enumerate() {
        if is_matagi_target(*discarded, tile_type) {
            adjustment += match distance {
                0 => 12.0,
                1 => 7.0,
                _ => 4.0,
            };
        }
    }
    for &(index, discarded) in tedashi.iter().take(4) {
        if index <= 5 && is_outside_of(tile_type, discarded) {
            adjustment -= 2.0;
        }
        if index <= 5 && is_urasuji_target(discarded, tile_type) {
            adjustment += 3.0;
        }
    }
    adjustment.clamp(-8.0, 20.0)
}

fn is_matagi_target(discarded: u8, candidate: u8) -> bool {
    if discarded >= 27 || candidate >= 27 || discarded / 9 != candidate / 9 {
        return false;
    }
    let difference = (i16::from(discarded % 9) - i16::from(candidate % 9)).abs();
    difference == 1 || difference == 2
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

fn flush_threat(observation: &Observation, target: usize, tile_type: u8) -> bool {
    if observation.melds[target].len() < 2 {
        return false;
    }
    let mut suits = Vec::new();
    for meld in &observation.melds[target] {
        for &tile in &meld.tiles {
            let kind = tile / 4;
            if kind < 27 {
                suits.push(kind / 9);
            }
        }
    }
    let Some(&first) = suits.first() else {
        return tile_type >= 27;
    };
    suits.iter().all(|&suit| suit == first) && (tile_type >= 27 || tile_type / 9 == first)
}

fn is_value_honor_for(observation: &Observation, target: usize, tile_type: u8) -> bool {
    if tile_type >= 31 {
        return true;
    }
    let seat_wind = 27 + (target as u8 + 4 - observation.oya) % 4;
    tile_type == seat_wind || tile_type == 27 + observation.round_wind
}

fn visible_counts(observation: &Observation) -> [u8; 34] {
    public_visible_type_counts(observation)
}

fn effective_tile_metrics_with_visible(
    hand: &[u32],
    current_shanten: i32,
    visible: &[u8; 34],
) -> (i32, i32) {
    let profile = effective_tile_profile_with_visible_and_own_discards(
        hand,
        current_shanten,
        visible,
        &[],
        None,
    );
    (profile.structural_copies, profile.structural_types)
}

/// Splits structural acceptance into clean draws and reacquisitions of a type
/// the player has discarded.  `visible` must already describe the physical
/// public state before or after the hypothetical hand-to-river move: that move
/// does not change public visibility, so `hypothetical_current_discard` is used
/// only for semantic classification and is never subtracted a second time.
fn effective_tile_profile_with_visible_and_own_discards(
    hand: &[u32],
    current_shanten: i32,
    visible: &[u8; 34],
    own_river: &[u32],
    hypothetical_current_discard: Option<u8>,
) -> EffectiveTileProfile {
    let mut discarded_types = [false; 34];
    for &tile in own_river {
        let tile_type = usize::try_from(tile / 4).unwrap_or(34);
        if tile_type < discarded_types.len() {
            discarded_types[tile_type] = true;
        }
    }
    if let Some(tile) = hypothetical_current_discard {
        discarded_types[usize::from(tile / 4)] = true;
    }

    // Exact 34-type ukeire enumeration is a hot path for explanations and the
    // H228 public Pareto filter. This batched Nyanten helper is equivalent to
    // pushing every type and calling `calculate_shanten`, but reuses the three
    // unaffected suit hashes. It also returns `MAX` for an impossible fifth
    // copy, independently of a caller's synthetic visibility bookkeeping.
    let shanten_after_draws = calculate_shanten_after_draws(hand);
    let mut profile = EffectiveTileProfile::default();
    for tile_type in 0..34u32 {
        if visible[tile_type as usize] >= 4 {
            continue;
        }
        if shanten_after_draws[tile_type as usize] < current_shanten {
            let copies = 4 - i32::from(visible[tile_type as usize]);
            profile.structural_copies += copies;
            profile.structural_types += 1;
            if discarded_types[tile_type as usize] {
                profile.reacquisition_copies += copies;
                profile.reacquisition_types += 1;
            } else {
                profile.clean_copies += copies;
                profile.clean_types += 1;
            }
        }
    }
    debug_assert_eq!(
        profile.structural_copies,
        profile.clean_copies + profile.reacquisition_copies
    );
    debug_assert_eq!(
        profile.structural_types,
        profile.clean_types + profile.reacquisition_types
    );
    profile
}

fn support_aware_ukeire_candidate_enabled() -> bool {
    false
}

thread_local! {
    /// H229's legal-win correction is scoped to one call/pass comparison.
    /// Keeping it thread-local prevents a response experiment from silently
    /// changing ordinary discard or riichi rollouts elsewhere in the process.
    static SUPPORT_AWARE_CALL_ROLLOUT_SCOPE: Cell<bool> = const { Cell::new(false) };
}

fn with_support_aware_call_rollout<T>(enabled: bool, evaluate: impl FnOnce() -> T) -> T {
    SUPPORT_AWARE_CALL_ROLLOUT_SCOPE.with(|scope| {
        // Set the requested scope exactly, then restore the caller's value.
        // H229 deliberately nests a `false` product fallback inside its
        // candidate-only `true` evaluation; OR-ing the values here allowed
        // the legal-win experiment to leak into actions that had failed the
        // candidate evidence gate.
        let previous = scope.replace(enabled);
        let result = evaluate();
        scope.set(previous);
        result
    })
}

/// Legal-win normalization is useful independently of H228's far-hand
/// discard experiment. H229 enables it only inside the call/pass scope above:
/// synthetic tenpai must retain a live, non-furiten ron/tsumo route with a
/// formally scorable hand before it contributes win probability or value.
fn support_aware_rollout_legality_enabled() -> bool {
    support_aware_ukeire_candidate_enabled() || SUPPORT_AWARE_CALL_ROLLOUT_SCOPE.with(Cell::get)
}

fn dead_wait_progress_policy_name() -> Option<&'static str> {
    Some("direct-only-v2")
}

fn dead_wait_progress_policy_enabled() -> bool {
    dead_wait_progress_policy_name().is_some()
}

fn dead_wait_rollout_policy_enabled() -> bool {
    // H123 also changed the lightweight agent simulated inside every rollout.
    // H124 keeps the user-visible/direct decision correction but deliberately
    // leaves that synthetic continuation policy frozen until there is return
    // evidence that the broader mutation helps.
    dead_wait_progress_policy_name() == Some("public-effective-v1")
}

fn public_progress_shanten_for_policy(shanten: i32, ukeire: i32, enabled: bool) -> i32 {
    if enabled && shanten == 0 && ukeire <= 0 {
        shanten.saturating_add(1)
    } else {
        shanten
    }
}

fn public_progress_shanten_for_phase(
    shanten: i32,
    ukeire: i32,
    tiles_remaining: u8,
    enabled: bool,
) -> i32 {
    // With at most roughly two table cycles left, a publicly empty wait still
    // owns legitimate exhaustive-draw value. Earlier in the hand it must not
    // masquerade as live winning progress. Eight rather than four is the
    // conservative boundary: a replayed turn-18 case at eight tiles otherwise
    // broke formal tenpai against a riichi to chase a one-shanten rebuild.
    let preserve_formal_tenpai = shanten == 0 && ukeire <= 0 && tiles_remaining <= 8;
    public_progress_shanten_for_policy(shanten, ukeire, enabled && !preserve_formal_tenpai)
}

fn public_progress_shanten(shanten: i32, ukeire: i32, tiles_remaining: u8) -> i32 {
    public_progress_shanten_for_phase(
        shanten,
        ukeire,
        tiles_remaining,
        dead_wait_progress_policy_enabled(),
    )
}

fn offensive_projection(
    observation: &Observation,
    hand: &[u32],
    current_shanten: i32,
    decision: &CpuDecisionContext,
) -> OffensiveProjection {
    let mut inferred_ukeire = 0.0;
    let mut value_access = 0.0;
    let mut dora_access = 0.0;
    let player = observation.player_id as usize;
    let mut own_counts = [0u8; 34];
    for &tile in hand {
        own_counts[(tile / 4) as usize] += 1;
    }
    for tile_type in 0..34u32 {
        let inferred = decision.attack_live_copies(tile_type as usize);
        if inferred <= 0.01 {
            continue;
        }
        let mut candidate = hand.to_vec();
        candidate.push(u32::from(representative_non_red_tile(tile_type as u8)));
        if calculate_shanten(&candidate) < current_shanten {
            inferred_ukeire += inferred;
            let dora_han = observation
                .dora_indicators
                .iter()
                .filter(|&&indicator| next_dora_type((indicator / 4) as u8) == tile_type as u8)
                .count() as f64;
            dora_access += inferred * dora_han;
            let completes_value_honor = f64::from(
                own_counts[tile_type as usize] >= 2
                    && is_value_honor_for(observation, player, tile_type as u8),
            );
            // Only immediately verifiable value is admitted here. Speculative
            // future yaku paths previously slowed the hand too much in paired
            // seed tests. One unit corresponds to one certain han on acquisition.
            value_access += inferred * (dora_han + completes_value_honor);
        }
    }
    OffensiveProjection {
        inferred_ukeire,
        value_access,
        dora_access,
    }
}

fn representative_non_red_tile(tile_type: u8) -> u8 {
    tile_type.saturating_mul(4) + u8::from(matches!(tile_type, 4 | 13 | 22))
}

fn call_yaku_path_penalty(observation: &Observation, action: &Action) -> f64 {
    if matches!(action.action_type, ActionType::Ankan | ActionType::Kakan) {
        return 0.0;
    }
    let player = observation.player_id as usize;
    let called_type = action.tile.map(|tile| tile / 4);
    if matches!(action.action_type, ActionType::Pon | ActionType::Daiminkan)
        && called_type.is_some_and(|tile| is_value_honor_for(observation, player, tile))
    {
        return 0.0;
    }
    if observation.melds[player].iter().any(|meld| {
        meld.tiles.first().is_some_and(|tile| {
            meld.meld_type != riichienv_core::types::MeldType::Chi
                && is_value_honor_for(observation, player, tile / 4)
        })
    }) {
        return 0.0;
    }

    let mut concealed = observation.hands[player].clone();
    for &consumed in &action.consume_tiles {
        remove_tile(&mut concealed, consumed);
    }
    // Calling an unrelated tile does not erase a yakuhai triplet that is
    // already complete in the concealed hand.  The old gate only recognized
    // the called tile and previously opened melds, so e.g. EEE + 22m could be
    // assigned the hard "no yaku" penalty when ponning 2m in East round.
    // Count the post-consumption hand so this exception cannot be triggered by
    // tiles that the call itself removed.
    let mut concealed_counts = [0u8; 34];
    for &tile in &concealed {
        concealed_counts[usize::try_from(tile / 4).unwrap_or_default()] =
            concealed_counts[usize::try_from(tile / 4).unwrap_or_default()].saturating_add(1);
    }
    if concealed_counts
        .iter()
        .enumerate()
        .any(|(tile_type, &copies)| {
            copies >= 3 && is_value_honor_for(observation, player, tile_type as u8)
        })
    {
        return 0.0;
    }
    let mut fixed_tiles = Vec::new();
    for meld in &observation.melds[player] {
        fixed_tiles.extend(meld.tiles.iter().map(|&tile| u32::from(tile)));
    }
    fixed_tiles.extend(action.consume_tiles.iter().map(|&tile| u32::from(tile)));
    if let Some(tile) = action.tile {
        fixed_tiles.push(u32::from(tile));
    }
    let fixed_are_simple = fixed_tiles.iter().all(|tile| {
        let kind = tile / 4;
        kind < 27 && (1..=7).contains(&(kind % 9))
    });
    let concealed_blockers = concealed
        .iter()
        .filter(|tile| {
            let kind = **tile / 4;
            kind >= 27 || matches!(kind % 9, 0 | 8)
        })
        .count();
    if fixed_are_simple && concealed_blockers <= 1 {
        return 2.0;
    }
    let mut all_tiles = fixed_tiles;
    all_tiles.extend(concealed.iter().copied());
    let numbered_suits: Vec<u32> = all_tiles
        .iter()
        .map(|tile| tile / 4)
        .filter(|&kind| kind < 27)
        .map(|kind| kind / 9)
        .collect();
    if !numbered_suits.is_empty() {
        let dominant_suit = (0..3)
            .max_by_key(|suit| {
                numbered_suits
                    .iter()
                    .filter(|&&value| value == *suit)
                    .count()
            })
            .unwrap_or(0);
        let off_suit = numbered_suits
            .iter()
            .filter(|&&suit| suit != dominant_suit)
            .count();
        if off_suit == 0 {
            return 3.0;
        }
    }
    // Do not open a hand on speed alone when no concrete yaku route remains.
    // A large finite value keeps the utility arithmetic inspectable while
    // making the action unreachable under the bounded score components.
    10_000.0
}

fn has_immediate_threat(observation: &Observation) -> bool {
    observation
        .riichi_declared
        .iter()
        .enumerate()
        .any(|(player, &declared)| player != observation.player_id as usize && declared)
        || observation.melds.iter().enumerate().any(|(player, melds)| {
            player != observation.player_id as usize
                && (melds.len() >= 2
                    || (melds.len() == 1 && observation.discards[player].len() >= 9))
        })
}

fn remove_tile(hand: &mut Vec<u32>, tile: u8) {
    if let Some(index) = hand.iter().position(|&held| held == u32::from(tile)) {
        hand.remove(index);
    } else if let Some(index) = hand
        .iter()
        .position(|&held| held / 4 == u32::from(tile / 4))
    {
        hand.remove(index);
    }
}

fn is_dora_type(observation: &Observation, tile_type: u8) -> bool {
    observation
        .dora_indicators
        .iter()
        .any(|indicator| next_dora_type((indicator / 4) as u8) == tile_type)
}

fn next_dora_type(indicator: u8) -> u8 {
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
