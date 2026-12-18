use serde::{Deserialize, Serialize};

pub(crate) const CPU_POLICY_SCHEMA_VERSION: u8 = 1;
pub(crate) const CPU_CAPABILITY_PROFILE_VERSION: u8 = 7;

/// Stable product-facing difficulty. The implementation behind a level may
/// gain newly validated capabilities, while the serialized value remains
/// backward compatible.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum CpuStrengthLevel {
    Level0,
    Level1,
    Level2,
    #[default]
    Level3,
    Level4,
    Level5,
    Level6,
    Level7,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CpuSeatPolicy {
    pub(crate) level: CpuStrengthLevel,
}

impl Default for CpuSeatPolicy {
    fn default() -> Self {
        Self {
            level: CpuStrengthLevel::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CpuPolicyConfiguration {
    #[serde(default = "default_schema_version")]
    pub(crate) schema_version: u8,
    pub(crate) seats: [CpuSeatPolicy; 4],
}

const fn default_schema_version() -> u8 {
    CPU_POLICY_SCHEMA_VERSION
}

impl Default for CpuPolicyConfiguration {
    fn default() -> Self {
        Self::uniform(CpuStrengthLevel::default())
    }
}

impl CpuPolicyConfiguration {
    pub(crate) const fn uniform(level: CpuStrengthLevel) -> Self {
        Self {
            schema_version: CPU_POLICY_SCHEMA_VERSION,
            seats: [CpuSeatPolicy { level }; 4],
        }
    }

    pub(crate) fn is_valid(self) -> bool {
        self.schema_version == CPU_POLICY_SCHEMA_VERSION
    }

    pub(crate) fn level_for(self, player: u8) -> CpuStrengthLevel {
        self.seats
            .get(usize::from(player))
            .copied()
            .unwrap_or_default()
            .level
    }
}

/// Internal capability resolution. CPU code depends on this profile instead
/// of matching on level, so a future search/model/reading feature has one
/// explicit promotion point and can be independently tested before release.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CpuCapabilities {
    pub(crate) level: CpuStrengthLevel,
    pub(crate) opponent_reading_scale: f64,
    pub(crate) full_completion_selection: bool,
    pub(crate) full_completion_rollouts: usize,
    pub(crate) riichi_rollouts: usize,
    pub(crate) exact_ura_score_distribution: bool,
    pub(crate) strategy_objective_selection: bool,
    /// Compares chi/pon and pass with the same normalized hand-end outcome
    /// distribution. Kept behind the capability table so Level 3 remains the
    /// frozen product baseline while the candidate is evaluated independently.
    pub(crate) call_outcome_distribution: bool,
    /// Reserved promotion gate for an accepted explainable learned-policy
    /// correction. It deliberately remains false until its holdout improves.
    pub(crate) learned_policy_refinement: bool,
    /// Independent H095 terminal-return policy. Unlike a learned refinement,
    /// this replaces the staged chooser and remains fully decomposable into
    /// model return, uncertainty, transition, and bounded style utility.
    pub(crate) explainable_unified_policy: bool,
    /// Adaptive H095 confirms only its shortlist. This product-specific cap
    /// preserves the measured 32→96 policy rather than silently treating a
    /// 160-rollout research audit as the shipping behavior.
    pub(crate) explainable_unified_confirmation_rollouts: usize,
    /// Exact execution optimizations for H095. They are capability-audited so
    /// the product digest records latency behavior as well as score behavior.
    pub(crate) terminal_projection_parallelism: usize,
    pub(crate) exact_batched_draw_shanten: bool,
    pub(crate) skip_redundant_unified_confirmation: bool,
    /// Uses ordered discards and hand changes in the
    /// open/late/threat-response scope. Keeping this explicit prevents lower
    /// levels from silently inheriting Level 5 opponent understanding.
    pub(crate) river_reading: bool,
    /// Executes the same tile-type branch that the riichi/dama rollout chose,
    /// while retaining the existing late-hand safety re-selection.
    pub(crate) riichi_dama_commitment: bool,
    /// True only for the highest profile that passed the same-wall practical
    /// benchmark. This is deliberately independent of raw compute budget.
    pub(crate) empirically_promoted: bool,
    /// Book-derived public river ordering hypotheses, evaluated separately.
    pub(crate) sequence_flush_reading: bool,
    /// Research-only future commitment, safety dominance and call progression.
    pub(crate) abstract_continuation_planning: bool,
    /// Adopted V10: race-terminal shape search, support guard and live frontier.
    pub(crate) v10_planning: bool,
}

impl CpuCapabilities {
    pub(crate) const fn resolve(level: CpuStrengthLevel) -> Self {
        match level {
            CpuStrengthLevel::Level0 => Self {
                level,
                opponent_reading_scale: 0.0,
                full_completion_selection: false,
                full_completion_rollouts: 0,
                riichi_rollouts: 0,
                exact_ura_score_distribution: false,
                strategy_objective_selection: false,
                call_outcome_distribution: false,
                learned_policy_refinement: false,
                explainable_unified_policy: false,
                explainable_unified_confirmation_rollouts: 0,
                terminal_projection_parallelism: 1,
                exact_batched_draw_shanten: true,
                skip_redundant_unified_confirmation: false,
                river_reading: false,
                riichi_dama_commitment: false,
                empirically_promoted: false,
                sequence_flush_reading: false,
                abstract_continuation_planning: false,
                v10_planning: false,
            },
            CpuStrengthLevel::Level1 => Self {
                level,
                opponent_reading_scale: 0.0,
                full_completion_selection: false,
                full_completion_rollouts: 24,
                riichi_rollouts: 24,
                exact_ura_score_distribution: false,
                strategy_objective_selection: false,
                call_outcome_distribution: false,
                learned_policy_refinement: false,
                explainable_unified_policy: false,
                explainable_unified_confirmation_rollouts: 0,
                terminal_projection_parallelism: 1,
                exact_batched_draw_shanten: true,
                skip_redundant_unified_confirmation: false,
                river_reading: false,
                riichi_dama_commitment: false,
                empirically_promoted: false,
                sequence_flush_reading: false,
                abstract_continuation_planning: false,
                v10_planning: false,
            },
            CpuStrengthLevel::Level2 => Self {
                level,
                opponent_reading_scale: 0.45,
                full_completion_selection: false,
                full_completion_rollouts: 48,
                riichi_rollouts: 48,
                exact_ura_score_distribution: false,
                strategy_objective_selection: false,
                call_outcome_distribution: false,
                learned_policy_refinement: false,
                explainable_unified_policy: false,
                explainable_unified_confirmation_rollouts: 0,
                terminal_projection_parallelism: 1,
                exact_batched_draw_shanten: true,
                skip_redundant_unified_confirmation: false,
                river_reading: false,
                riichi_dama_commitment: false,
                empirically_promoted: false,
                sequence_flush_reading: false,
                abstract_continuation_planning: false,
                v10_planning: false,
            },
            // Level 3 retains the existing 1.7 capability budget.
            CpuStrengthLevel::Level3 => Self {
                level,
                opponent_reading_scale: 1.0,
                full_completion_selection: true,
                full_completion_rollouts: 96,
                riichi_rollouts: 96,
                exact_ura_score_distribution: true,
                strategy_objective_selection: true,
                call_outcome_distribution: false,
                learned_policy_refinement: false,
                explainable_unified_policy: false,
                explainable_unified_confirmation_rollouts: 0,
                terminal_projection_parallelism: 1,
                exact_batched_draw_shanten: true,
                skip_redundant_unified_confirmation: false,
                river_reading: false,
                riichi_dama_commitment: false,
                empirically_promoted: false,
                sequence_flush_reading: false,
                abstract_continuation_planning: false,
                v10_planning: false,
            },
            CpuStrengthLevel::Level4 => Self {
                level,
                opponent_reading_scale: 1.10,
                full_completion_selection: true,
                full_completion_rollouts: 160,
                riichi_rollouts: 160,
                exact_ura_score_distribution: true,
                strategy_objective_selection: true,
                call_outcome_distribution: false,
                learned_policy_refinement: false,
                explainable_unified_policy: false,
                explainable_unified_confirmation_rollouts: 0,
                terminal_projection_parallelism: 1,
                exact_batched_draw_shanten: true,
                skip_redundant_unified_confirmation: false,
                river_reading: false,
                riichi_dama_commitment: false,
                empirically_promoted: false,
                sequence_flush_reading: false,
                abstract_continuation_planning: false,
                v10_planning: false,
            },
            CpuStrengthLevel::Level5 => Self {
                level,
                // H039 retained the measured-best 160/110 base model. H095
                // now replaces its staged final chooser with one explainable
                // terminal-return score. The promoted product configuration is
                // the measured adaptive 32->96 strategic-resilient profile;
                // the 160 values remain available to the underlying model and
                // to final external-validation runs.
                opponent_reading_scale: 1.10,
                full_completion_selection: true,
                full_completion_rollouts: 160,
                riichi_rollouts: 160,
                exact_ura_score_distribution: true,
                strategy_objective_selection: true,
                call_outcome_distribution: false,
                learned_policy_refinement: false,
                explainable_unified_policy: true,
                explainable_unified_confirmation_rollouts: 96,
                terminal_projection_parallelism: 4,
                exact_batched_draw_shanten: true,
                skip_redundant_unified_confirmation: true,
                river_reading: true,
                // H040: 144 paired hanchan were non-inferior on every tracked
                // metric in aggregate; 108 untouched hanchan were identical.
                riichi_dama_commitment: true,
                empirically_promoted: true,
                sequence_flush_reading: false,
                abstract_continuation_planning: false,
                v10_planning: false,
            },
            CpuStrengthLevel::Level6 | CpuStrengthLevel::Level7 => Self {
                level,
                sequence_flush_reading: false,
                abstract_continuation_planning: true,
                v10_planning: true,
                explainable_unified_confirmation_rollouts: 160,
                // Adoption is authorized; reproducible statistical superiority
                // remains unconfirmed and is not implied by this flag.
                empirically_promoted: false,
                ..Self::resolve(CpuStrengthLevel::Level5)
            },
        }
    }

    pub(crate) fn snapshot(self) -> CpuCapabilitySnapshot {
        CpuCapabilitySnapshot {
            profile_version: if self.v10_planning {
                10
            } else {
                CPU_CAPABILITY_PROFILE_VERSION
            },
            level: self.level,
            opponent_reading_percent: (self.opponent_reading_scale * 100.0).round() as u16,
            full_completion_selection: self.full_completion_selection,
            full_completion_rollouts: self.full_completion_rollouts,
            riichi_rollouts: self.riichi_rollouts,
            exact_ura_score_distribution: self.exact_ura_score_distribution,
            strategy_objective_selection: self.strategy_objective_selection,
            call_outcome_distribution: self.call_outcome_distribution,
            learned_policy_refinement: self.learned_policy_refinement,
            explainable_unified_policy: self.explainable_unified_policy,
            explainable_unified_confirmation_rollouts: self
                .explainable_unified_confirmation_rollouts,
            terminal_projection_parallelism: self.terminal_projection_parallelism,
            exact_batched_draw_shanten: self.exact_batched_draw_shanten,
            skip_redundant_unified_confirmation: self.skip_redundant_unified_confirmation,
            river_reading: self.river_reading,
            riichi_dama_commitment: self.riichi_dama_commitment,
            empirically_promoted: self.empirically_promoted,
            sequence_flush_reading: self.sequence_flush_reading,
            abstract_continuation_planning: self.abstract_continuation_planning,
            v10_planning: self.v10_planning,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CpuCapabilitySnapshot {
    profile_version: u8,
    level: CpuStrengthLevel,
    opponent_reading_percent: u16,
    full_completion_selection: bool,
    full_completion_rollouts: usize,
    riichi_rollouts: usize,
    exact_ura_score_distribution: bool,
    strategy_objective_selection: bool,
    call_outcome_distribution: bool,
    learned_policy_refinement: bool,
    explainable_unified_policy: bool,
    explainable_unified_confirmation_rollouts: usize,
    terminal_projection_parallelism: usize,
    exact_batched_draw_shanten: bool,
    skip_redundant_unified_confirmation: bool,
    river_reading: bool,
    riichi_dama_commitment: bool,
    empirically_promoted: bool,
    #[serde(skip_serializing_if = "is_false")]
    sequence_flush_reading: bool,
    #[serde(skip_serializing_if = "is_false")]
    abstract_continuation_planning: bool,
    #[serde(skip_serializing_if = "is_false")]
    v10_planning: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}
