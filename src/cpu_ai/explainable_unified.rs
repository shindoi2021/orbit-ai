//! H095 product policy: one explainable match-return objective for
//! every ordinary legal action, followed by an explicit bounded style utility.
//!
//! It does not consume Mortal actions, Mortal Q values, H078 weights, or a
//! staged Level 5 action. The outcome estimator always uses a neutral persona.
//! A style may change how the same forecast is valued, but it cannot change
//! tile availability, opponent belief, win probability, or deal-in probability.

use super::*;

#[path = "level7.rs"]
pub(super) mod level7;

const POLICY_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_POLICY";
const STYLE_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_STYLE";
const INTENSITY_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_STYLE_INTENSITY";
const EV_BUDGET_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EV_BUDGET";
const ADAPTIVE_CLOSE_MARGIN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_ADAPTIVE_CLOSE_MARGIN";
const ADAPTIVE_STRUCTURAL_FRONTIER_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_ADAPTIVE_STRUCTURAL_FRONTIER";
const REPAIR_MODE_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_REPAIR_MODE";
const BALANCE_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_BALANCE";
const BALANCE_SPEED_COST_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_BALANCE_SPEED_COST";
const BALANCE_RIICHI_RISK_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_BALANCE_RIICHI_RISK";
const UKEIRE_PRIORITY_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_UKEIRE_PRIORITY";
const AUDIT_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_AUDIT";
const TERMINAL_CALIBRATION_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_TERMINAL_CALIBRATION_AUDIT";
const TRANSITION_SCALE_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_TRANSITION_SCALE";
const THREAT_TERMINAL_DOMINANCE_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_THREAT_TERMINAL_DOMINANCE";
const SCOPE_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_SCOPE";
const PARALLELISM_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_PARALLELISM";
const FORCE_CONFIRMATION_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_FORCE_CONFIRMATION";
const CONFIRMATION_BUDGET_OVERRIDE_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_CONFIRMATION_BUDGET_OVERRIDE";
const CALL_SEQUENCE_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_CALL_SEQUENCE";
const CALL_FRONTIER_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_CALL_FRONTIER_AUDIT";
const CRITIC_GATE_AUDIT_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_CRITIC_GATE_AUDIT";
const TENPAI_PUSH_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_TENPAI_PUSH";
const PUSH_BUDGET_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_PUSH_BUDGET";
const PUSH_BUDGET_AUDIT_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_PUSH_BUDGET_AUDIT";
const RIICHI_LIVE_WAIT_GUARD_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_RIICHI_LIVE_WAIT_GUARD";
const RIICHI_FIXED_PREFERENCE_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_RIICHI_FIXED_PREFERENCE";
const RIICHI_EVIDENCE_POLICY_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_RIICHI_EVIDENCE_POLICY";
const FINAL_LEADER_DAMA_GUARD_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_FINAL_LEADER_DAMA_GUARD";
const DEFENSIVE_PREPARATION_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_DEFENSIVE_PREPARATION";
const EARLY_DEFENSE_POLICY_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EARLY_DEFENSE";
const DISCARD_COMPETING_RISK_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_DISCARD_COMPETING_RISK";
const DISCARD_COMPETING_RISK_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_DISCARD_COMPETING_RISK_AUDIT";
const DISCARD_COMPETING_RISK_MIN_GAIN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_DISCARD_COMPETING_RISK_MIN_GAIN";
const DISCARD_ROLLOUT_CONSENSUS_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_DISCARD_ROLLOUT_CONSENSUS";
const DISCARD_ROLLOUT_CONSENSUS_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_DISCARD_ROLLOUT_CONSENSUS_AUDIT";
const DISCARD_ROLLOUT_CONSENSUS_MIN_GAIN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_DISCARD_ROLLOUT_CONSENSUS_MIN_GAIN";
const QUIESCENCE_FALLBACK_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_QUIESCENCE_FALLBACK";
const QUIESCENCE_FALLBACK_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_QUIESCENCE_FALLBACK_AUDIT";
const QUIESCENCE_FALLBACK_MIN_GAIN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_QUIESCENCE_FALLBACK_MIN_GAIN";
const PUBLIC_BELIEF_REGRET_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_PUBLIC_BELIEF_REGRET";
const PUBLIC_BELIEF_REGRET_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_PUBLIC_BELIEF_REGRET_AUDIT";
const PUBLIC_BELIEF_REGRET_MIN_GAIN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_PUBLIC_BELIEF_REGRET_MIN_GAIN";
const GOAL_DISTRIBUTION_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_GOAL_DISTRIBUTION";
const GOAL_DISTRIBUTION_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_GOAL_DISTRIBUTION_AUDIT";
const GOAL_DISTRIBUTION_MAX_REGRET_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_GOAL_DISTRIBUTION_MAX_REGRET";
const GOAL_DISTRIBUTION_MIN_PROBABILITY_GAIN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_GOAL_DISTRIBUTION_MIN_PROBABILITY_GAIN";
const GOAL_DISTRIBUTION_MAX_RISK_INCREASE_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_GOAL_DISTRIBUTION_MAX_RISK_INCREASE";
const GOAL_DISTRIBUTION_OBJECTIVE_SCOPE_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_GOAL_DISTRIBUTION_OBJECTIVE_SCOPE";
const GOAL_DISTRIBUTION_CONSENSUS_MIN_GAIN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_GOAL_DISTRIBUTION_CONSENSUS_MIN_GAIN";
const GOAL_DISTRIBUTION_AFTERSTATE_MIN_GAIN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_GOAL_DISTRIBUTION_AFTERSTATE_MIN_GAIN";
const GOAL_DISTRIBUTION_ACTION_SCOPE_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_GOAL_DISTRIBUTION_ACTION_SCOPE";

const THREAT_OPTION_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_THREAT_OPTION_AUDIT";
const POPULATION_CONSENSUS_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_POPULATION_CONSENSUS_AUDIT";
const PUBLIC_LEAF_RESOLVER_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_PUBLIC_LEAF_RESOLVER";
const PUBLIC_LEAF_RESOLVER_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_PUBLIC_LEAF_RESOLVER_AUDIT";
const FACTORIZED_HAND_RETURN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_FACTORIZED_HAND_RETURN";
const FACTORIZED_HAND_RETURN_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_FACTORIZED_HAND_RETURN_AUDIT";
const EARLY_OPTION_PRUNING_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EARLY_OPTION_PRUNING";
const EARLY_OPTION_PRUNING_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EARLY_OPTION_PRUNING_AUDIT";
const FIRST_RIICHI_RESPONSE_FOLD_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_FIRST_RIICHI_RESPONSE_FOLD";
const FIRST_RIICHI_RESPONSE_FOLD_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_FIRST_RIICHI_RESPONSE_FOLD_AUDIT";
const EARLY_CENTRAL_DOMAIN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EARLY_CENTRAL_DOMAIN";
const EARLY_CENTRAL_DOMAIN_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EARLY_CENTRAL_DOMAIN_AUDIT";
const EARLY_CENTRAL_DOMAIN_MIN_RETURN_GAIN_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EARLY_CENTRAL_DOMAIN_MIN_RETURN_GAIN";
const EARLY_CENTRAL_DOMAIN_MIN_SPLIT_WIN_EV_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EARLY_CENTRAL_DOMAIN_MIN_SPLIT_WIN_EV";
const EARLY_CENTRAL_DOMAIN_MIN_MEAN_WIN_EV_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EARLY_CENTRAL_DOMAIN_MIN_MEAN_WIN_EV";
const FAR_HAND_FRONTIER_ENV: &str = "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_FAR_HAND_FRONTIER";
const FAR_HAND_FRONTIER_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_FAR_HAND_FRONTIER_AUDIT";
const EARLY_PUBLIC_DOMINANCE_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EARLY_PUBLIC_DOMINANCE";
const EARLY_PUBLIC_DOMINANCE_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_EARLY_PUBLIC_DOMINANCE_AUDIT";
const ACTION_CONDITIONED_CALL_PARETO_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_ACTION_CONDITIONED_CALL_PARETO";
const ACTION_CONDITIONED_CALL_PARETO_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_ACTION_CONDITIONED_CALL_PARETO_AUDIT";
const VALUE_HONOR_CALL_RESOLVER_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_VALUE_HONOR_CALL_RESOLVER";
const VALUE_HONOR_CALL_RESOLVER_AUDIT_ENV: &str =
    "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_VALUE_HONOR_CALL_RESOLVER_AUDIT";

const PRODUCT_MAX_PARALLELISM: usize = 4;

const MATCH_UTILITY_POINTS_PER_RETURN: f64 = 10_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PolicyMode {
    DirectV1,
    AdaptiveV1,
    DirectV2,
    AdaptiveV2,
    DirectV3,
    AdaptiveV3,
    DirectV4,
    AdaptiveV4,
    DirectV5,
    AdaptiveV5,
    DirectV6,
    AdaptiveV6,
    DirectV7,
    AdaptiveV7,
    DirectV8,
    AdaptiveV8,
}

impl PolicyMode {
    fn adaptive(self) -> bool {
        matches!(
            self,
            Self::AdaptiveV1
                | Self::AdaptiveV2
                | Self::AdaptiveV3
                | Self::AdaptiveV4
                | Self::AdaptiveV5
                | Self::AdaptiveV6
                | Self::AdaptiveV7
                | Self::AdaptiveV8
        )
    }

    fn robust(self) -> bool {
        matches!(
            self,
            Self::DirectV2
                | Self::AdaptiveV2
                | Self::DirectV3
                | Self::AdaptiveV3
                | Self::DirectV4
                | Self::AdaptiveV4
                | Self::DirectV5
                | Self::AdaptiveV5
                | Self::DirectV6
                | Self::AdaptiveV6
                | Self::DirectV7
                | Self::AdaptiveV7
                | Self::DirectV8
                | Self::AdaptiveV8
        )
    }

    fn transition_consistent(self) -> bool {
        matches!(
            self,
            Self::DirectV3
                | Self::AdaptiveV3
                | Self::DirectV4
                | Self::AdaptiveV4
                | Self::DirectV5
                | Self::AdaptiveV5
                | Self::DirectV6
                | Self::AdaptiveV6
                | Self::DirectV7
                | Self::AdaptiveV7
                | Self::DirectV8
                | Self::AdaptiveV8
        )
    }

    fn continuation_critic(self) -> bool {
        matches!(self, Self::DirectV5 | Self::AdaptiveV5)
    }

    fn single_match_context(self) -> bool {
        matches!(self, Self::DirectV6 | Self::AdaptiveV6)
    }

    fn continuation_critic_gate(self) -> bool {
        matches!(
            self,
            Self::DirectV7 | Self::AdaptiveV7 | Self::DirectV8 | Self::AdaptiveV8
        )
    }

    fn residual_critic_gate(self) -> bool {
        matches!(self, Self::DirectV8 | Self::AdaptiveV8)
    }
}

#[derive(Clone, Copy, Debug)]
struct RolloutPlan {
    screen: usize,
    confirmation: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct StyleProfile {
    id: &'static str,
    call: f64,
    speed: f64,
    value: f64,
    safety: f64,
    riichi: f64,
    default_ev_budget: f64,
}

impl StyleProfile {
    const BALANCED: Self = Self {
        id: "balanced",
        call: 0.0,
        speed: 0.0,
        value: 0.0,
        safety: 0.0,
        riichi: 0.0,
        default_ev_budget: 0.0,
    };

    const STRATEGIC_RESILIENT: Self = Self {
        id: "strategic-resilient",
        call: 0.05,
        speed: 0.65,
        value: 0.30,
        safety: 0.70,
        riichi: 0.40,
        default_ev_budget: 2_000.0,
    };

    fn configured(decision: &CpuDecisionContext) -> Self {
        let configured = configuration_value(STYLE_ENV);
        let profile = match configured.as_deref() {
            Some("balanced") => Self::BALANCED,
            Some("open-speed") => Self {
                id: "open-speed",
                call: 0.90,
                speed: 0.70,
                value: -0.20,
                safety: -0.10,
                riichi: -0.10,
                default_ev_budget: 1_600.0,
            },
            Some("open-safe") => Self {
                id: "open-safe",
                call: 0.70,
                speed: 0.35,
                value: -0.10,
                safety: 0.75,
                riichi: -0.20,
                default_ev_budget: 1_600.0,
            },
            Some("high-value") => Self {
                id: "high-value",
                call: -0.35,
                speed: -0.20,
                value: 1.00,
                safety: 0.05,
                riichi: 0.20,
                default_ev_budget: 1_800.0,
            },
            Some("defensive") => Self {
                id: "defensive",
                call: -0.20,
                speed: -0.25,
                value: -0.10,
                safety: 1.00,
                riichi: -0.25,
                default_ev_budget: 1_400.0,
            },
            Some("closed-value") => Self {
                id: "closed-value",
                call: -1.40,
                speed: -0.15,
                value: 0.80,
                safety: 0.35,
                riichi: 0.20,
                default_ev_budget: 2_200.0,
            },
            Some("survival") => Self {
                id: "survival",
                call: -0.80,
                speed: -0.40,
                value: -0.10,
                safety: 1.40,
                riichi: -0.35,
                default_ev_budget: 2_200.0,
            },
            Some("opportunistic") => Self {
                id: "opportunistic",
                call: -0.50,
                speed: 0.40,
                value: 0.25,
                safety: 0.50,
                riichi: 0.10,
                default_ev_budget: 2_000.0,
            },
            Some("pressure") => Self {
                id: "pressure",
                call: 0.15,
                speed: 0.55,
                value: 0.20,
                safety: -0.45,
                riichi: 0.80,
                default_ev_budget: 1_800.0,
            },
            Some("strategic-adaptive") => Self {
                id: "strategic-adaptive",
                call: -0.20,
                speed: 0.45,
                value: 0.35,
                safety: 0.45,
                riichi: 0.15,
                default_ev_budget: 2_000.0,
            },
            Some("strategic-pressure") => Self {
                id: "strategic-pressure",
                call: 0.05,
                speed: 0.65,
                value: 0.25,
                safety: 0.45,
                riichi: 0.45,
                default_ev_budget: 2_200.0,
            },
            Some("strategic-resilient") | None => Self::STRATEGIC_RESILIENT,
            Some(_) => Self::STRATEGIC_RESILIENT,
        };
        if !policy_mode().single_match_context()
            && matches!(
                profile.id,
                "strategic-adaptive" | "strategic-pressure" | "strategic-resilient"
            )
        {
            profile.adapt_to_match(decision)
        } else {
            profile
        }
    }

    /// H153 imports an options-controller pattern: keep the frozen product
    /// expert by default, and enter a defensive expert only while a public
    /// immediate threat overlaps a placement-protection objective. The gate
    /// is fully explainable and does not inspect hidden tiles or Mortal.
    fn configured_for_observation(
        observation: &Observation,
        decision: &CpuDecisionContext,
    ) -> Self {
        let configured = configuration_value(STYLE_ENV);
        let enters_full_defense = match configured.as_deref() {
            Some("threat-adaptive") => {
                has_immediate_threat(observation)
                    && strategic_policy(&decision.public.match_context).objective
                        == StrategicObjective::ProtectPlacement
            }
            Some("threat-adaptive-v2") => has_immediate_threat(observation),
            _ => false,
        };
        if enters_full_defense {
            Self::threat_defense()
        } else if configured.as_deref() == Some("threat-risk-budget-v1")
            && has_immediate_threat(observation)
        {
            // H154 keeps the product expert's offensive preferences intact.
            // The option changes only risk tolerance: a safer action may spend
            // at most 1,400 points-equivalent, while calls, speed, value and
            // riichi receive exactly the same preference as current Level 5.
            Self::configured(decision).with_threat_risk_budget()
        } else {
            Self::configured(decision)
        }
    }

    fn with_threat_risk_budget(mut self) -> Self {
        self.id = "threat-risk-budget";
        self.safety = self.safety.max(1.0);
        self.default_ev_budget = self.default_ev_budget.min(1_400.0);
        self
    }

    fn threat_defense() -> Self {
        Self {
            id: "threat-defense",
            call: -0.20,
            speed: -0.25,
            value: -0.10,
            safety: 1.00,
            riichi: -0.25,
            default_ev_budget: 1_400.0,
        }
    }

    /// H176's population members are fixed, named preferences over one shared
    /// terminal forecast. They do not estimate hidden tiles independently and
    /// therefore cannot accidentally count belief evidence four times.
    fn population(decision: &CpuDecisionContext) -> [Self; 4] {
        let mut strategic = Self {
            id: "strategic-adaptive",
            call: -0.20,
            speed: 0.45,
            value: 0.35,
            safety: 0.45,
            riichi: 0.15,
            default_ev_budget: 2_000.0,
        };
        if !policy_mode().single_match_context() {
            strategic = strategic.adapt_to_match(decision);
        }
        [
            Self {
                id: "open-speed",
                call: 0.90,
                speed: 0.70,
                value: -0.20,
                safety: -0.10,
                riichi: -0.10,
                default_ev_budget: 1_600.0,
            },
            Self {
                id: "high-value",
                call: -0.35,
                speed: -0.20,
                value: 1.00,
                safety: 0.05,
                riichi: 0.20,
                default_ev_budget: 1_800.0,
            },
            Self::threat_defense(),
            strategic,
        ]
    }

    /// Convert the already-selected match objective into a named preference
    /// shift. This never changes beliefs or terminal probabilities: it only
    /// changes how the same forecast values speed, value, safety and calls.
    fn adapt_to_match(mut self, decision: &CpuDecisionContext) -> Self {
        let strategy = strategic_policy(&decision.public.match_context);
        self = self.adapt_to_strategy(strategy);
        self
    }

    fn adapt_to_strategy(mut self, strategy: StrategicPolicy) -> Self {
        let phase = strategy.phase_strength;
        match strategy.objective {
            StrategicObjective::Balanced => {}
            StrategicObjective::ProtectPlacement => {
                self.call -= 0.40 * phase;
                self.speed += 0.15 * phase;
                self.value -= 0.15 * phase;
                self.safety += 0.85 * phase;
                self.riichi -= 0.25 * phase;
            }
            StrategicObjective::FastRankUp => {
                self.call += 0.40 * phase;
                self.speed += 0.75 * phase;
                self.value -= 0.10 * phase;
                self.safety -= 0.30 * phase;
                self.riichi += 0.25 * phase;
            }
            StrategicObjective::BuildRequiredValue => {
                self.call -= 0.35 * phase;
                self.speed -= 0.20 * phase;
                self.value += 1.00 * phase;
                self.safety -= 0.10 * phase;
                self.riichi += 0.35 * phase;
            }
            StrategicObjective::RecoverRawScore => {
                self.speed += 0.25 * phase;
                self.value += 0.35 * phase;
                self.riichi += 0.15 * phase;
            }
        }
        // A personality may tolerate more risk, but must never turn modeled
        // deal-in probability into a positive reward.
        self.safety = self.safety.max(0.0);
        self
    }

    fn intensity(self) -> f64 {
        configured_number(INTENSITY_ENV, 1.0, 0.0, 2.0)
    }

    fn ev_budget(self) -> f64 {
        configured_number(EV_BUDGET_ENV, self.default_ev_budget, 0.0, 5_000.0)
    }
}

/// H167's option boundary is deliberately structural rather than a tuned
/// danger threshold. A threat may switch the policy expert only on an
/// ordinary draw where every available route remains at least two shanten.
/// Tenpai/one-shanten hands, riichi choices and response actions stay with the
/// frozen product expert, preventing H153B's observed over-fold failures.
fn best_post_discard_shanten(observation: &Observation, actions: &[Action]) -> Option<i32> {
    let hand = &observation.hands[usize::from(observation.player_id)];
    actions
        .iter()
        .filter(|action| action.action_type == ActionType::Discard)
        .filter_map(|action| action.tile)
        .map(|tile| {
            let mut after_discard = hand.clone();
            remove_tile(&mut after_discard, tile);
            calculate_shanten(&after_discard)
        })
        .min()
}

fn distant_threat_option_is_active(
    immediate_threat: bool,
    ordinary_discard_only: bool,
    riichi_available: bool,
    best_post_discard_shanten: Option<i32>,
) -> bool {
    immediate_threat
        && ordinary_discard_only
        && !riichi_available
        && best_post_discard_shanten.is_some_and(|shanten| shanten >= 2)
}

fn distant_threat_replacement_is_supported(
    changes_action: bool,
    both_discards: bool,
    deal_in_probability_gain: f64,
    rank_loss_probability_increase: f64,
    model_regret_points: f64,
) -> bool {
    changes_action
        && both_discards
        && deal_in_probability_gain >= 0.000_5
        && rank_loss_probability_increase <= 1.0e-9
        && model_regret_points <= 800.0 + 1.0e-9
}

/// Re-score the already-computed public terminal projections with the
/// defensive expert. Unlike H153B, the expert cannot replace the frozen
/// product choice merely because its style total is larger: the replacement
/// must demonstrably reduce modeled deal-in risk without increasing modeled
/// rank-loss risk, and may sacrifice at most 800 points of product return.
/// No rollout is repeated and no hidden/Mortal signal enters the decision.
fn distant_threat_option_override(
    observation: &Observation,
    actions: &[Action],
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(STYLE_ENV).as_deref() != Some("threat-distant-v3") {
        return selected;
    }
    let best_shanten = best_post_discard_shanten(observation, actions);
    if !distant_threat_option_is_active(
        has_immediate_threat(observation),
        actions
            .iter()
            .all(|action| action.action_type == ActionType::Discard),
        actions
            .iter()
            .any(|action| action.action_type == ActionType::Riichi),
        best_shanten,
    ) {
        return selected;
    }
    let Some(baseline) = evaluations.get(selected) else {
        return selected;
    };
    let defensive = StyleProfile::threat_defense();
    let mut rescored = evaluations.to_vec();
    for evaluation in &mut rescored {
        let Some(projection) = evaluation.projection else {
            continue;
        };
        evaluation.terms = style_terms(defensive, evaluation.action.action_type, projection);
        evaluation.style_adjustment = evaluation
            .terms
            .total()
            .clamp(-defensive.ev_budget(), defensive.ev_budget());
        evaluation.total_utility = evaluation.policy_utility + evaluation.style_adjustment;
    }
    let candidate_index = select_candidate(&rescored, defensive).unwrap_or(selected);
    let candidate = &evaluations[candidate_index];
    let projections = baseline.projection.zip(candidate.projection);
    let (deal_in_gain, rank_loss_increase) = projections
        .map(|(baseline, candidate)| {
            (
                baseline.deal_in - candidate.deal_in,
                candidate.deal_in_rank_loss - baseline.deal_in_rank_loss,
            )
        })
        .unwrap_or((f64::NEG_INFINITY, f64::INFINITY));
    let model_regret = baseline.policy_utility - candidate.policy_utility;
    let supported = distant_threat_replacement_is_supported(
        candidate_index != selected,
        baseline.action.action_type == ActionType::Discard
            && candidate.action.action_type == ActionType::Discard,
        deal_in_gain,
        rank_loss_increase,
        model_regret,
    );
    if configuration_value(THREAT_OPTION_AUDIT_ENV).as_deref() == Some("1") {
        eprintln!(
            "ORBIT_THREAT_OPTION {}",
            serde_json::json!({
                "schemaVersion": 2,
                "option": "distant-hand-defense-v3",
                "seat": observation.player_id,
                "turn": observation.discards[usize::from(observation.player_id)].len(),
                "tilesRemaining": observation.tiles_remaining,
                "bestPostDiscardShanten": best_shanten,
                "baselineAction": baseline.action.to_mjai(),
                "defensiveCandidateAction": candidate.action.to_mjai(),
                "dealInProbabilityGain": deal_in_gain,
                "dealInRankLossProbabilityIncrease": rank_loss_increase,
                "modelRegretPoints": model_regret,
                "supported": supported,
                "reason": if supported {
                    "lower-deal-in-risk-with-bounded-return-regret"
                } else {
                    "defensive-candidate-failed-risk-or-return-guard"
                },
            })
        );
    }
    if supported { candidate_index } else { selected }
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct StyleTerms {
    call_preference: f64,
    speed_preference: f64,
    value_preference: f64,
    safety_preference: f64,
    riichi_preference: f64,
}

impl StyleTerms {
    fn total(self) -> f64 {
        self.call_preference
            + self.speed_preference
            + self.value_preference
            + self.safety_preference
            + self.riichi_preference
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct UncertaintyTerms {
    sampling: f64,
    structural_transition: f64,
    outcome_disagreement: f64,
}

/// H106 keeps tactical calls explainable by exposing every non-terminal term.
/// Positive values are benefits of calling; negative values are costs. The
/// terminal call/pass return remains the primary score.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct CallSequenceTerms {
    ippatsu_cancellation: f64,
    haitei_shift: f64,
    immediate_discard_safety: f64,
    safety_reserve_change: f64,
    post_call_safety_shortfall: f64,
    conservative_call_cap: f64,
    prospective_yaku_route_score: f64,
    prospective_yaku_penalty: f64,
    counterfactual_frontier: bool,
    legacy_transition_suppressed: bool,
    legacy_transition_without_yaku: f64,
    bounded_transition_prior: f64,
    irreversible_option_cost: f64,
    conservative_deviation_gate: bool,
    deviation_supported: bool,
    split_sample_consensus: bool,
    split_sample_supported: bool,
    split_sample_utility_gain: f64,
    split_sample_win_gain: f64,
    split_sample_deal_in_increase: f64,
    split_sample_rank_loss_increase: f64,
    split_sample_placement_component_gain: f64,
    split_expected_win_points_gain: f64,
    pareto_evidence_gate: bool,
    pareto_supported: bool,
    pareto_base_gain: f64,
    pareto_win_gain: f64,
    pareto_deal_in_increase: f64,
    pareto_rank_loss_increase: f64,
    pareto_placement_component_gain: f64,
    primary_expected_win_points_gain: f64,
    speculative_yaku_value_gate: bool,
    speculative_yaku_value_supported: bool,
    primary_conditional_win_points: f64,
    split_conditional_win_points: f64,
    concrete_yaku_gate: bool,
    concrete_yaku_supported: bool,
    exact_tenpai_yaku_confidence: bool,
    post_call_candidates: usize,
    tactical_yaku_override: bool,
}

/// H120 makes the direct riichi taste conditional on the same projected
/// match return used by dama. It does not add a second riichi threshold: the
/// personality term is merely prevented from overturning evidence stronger
/// than the forecast's own sampling allowance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct RiichiEvidenceTerms {
    active: bool,
    paired_dama_policy_utility: f64,
    riichi_minus_dama_policy_utility: f64,
    sampling_allowance: f64,
    preference_scale: f64,
    original_preference: f64,
    applied_preference: f64,
}

/// Value of retaining escape tiles before a threat is declared. The term is
/// deliberately bounded and only resolves close efficiency choices for a
/// weak/distant hand or a placement-protection context.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct DefensivePreparationTerms {
    active: bool,
    context_strength: f64,
    shanten: i32,
    hand_value: f64,
    retained_safety: f64,
    best_retained_safety: f64,
    adjustment: f64,
}

/// H121 separates the macro intent of a late weak hand from ordinary tile
/// efficiency.  Every field is public-state evidence or a projection from the
/// same terminal model used by the base policy.  In particular, `call_access`
/// is not a deal-in probability: it is only an estimate that the placement
/// rival can consume the discard with chi/pon.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct EarlyDefenseTerms {
    active: bool,
    intent: &'static str,
    reason: &'static str,
    phase_strength: f64,
    best_win_probability: f64,
    best_short_tenpai_probability: f64,
    best_mangan_probability: f64,
    best_conditional_win_points: f64,
    best_shanten: i32,
    dealer_target: Option<usize>,
    placement_rival_target: Option<usize>,
    placement_rival_gap: Option<i32>,
    offense_gap: f64,
    immediate_target_safety: f64,
    retained_dealer_safety: f64,
    retained_rival_safety: f64,
    call_access: f64,
    camouflage_score: f64,
    adjustment: f64,
}

impl Default for EarlyDefenseTerms {
    fn default() -> Self {
        Self {
            active: false,
            intent: "normal",
            reason: "ordinary-return",
            phase_strength: 0.0,
            best_win_probability: 0.0,
            best_short_tenpai_probability: 0.0,
            best_mangan_probability: 0.0,
            best_conditional_win_points: 0.0,
            best_shanten: 99,
            dealer_target: None,
            placement_rival_target: None,
            placement_rival_gap: None,
            offense_gap: 0.0,
            immediate_target_safety: 0.0,
            retained_dealer_safety: 0.0,
            retained_rival_safety: 0.0,
            call_access: 0.0,
            camouflage_score: 0.0,
            adjustment: 0.0,
        }
    }
}

impl CallSequenceTerms {
    fn total(self) -> f64 {
        (self.ippatsu_cancellation
            + self.haitei_shift
            + self.immediate_discard_safety
            + self.safety_reserve_change
            + self.post_call_safety_shortfall
            + self.conservative_call_cap)
            .clamp(-2_500.0, 2_000.0)
            + self.bounded_transition_prior
            + self.irreversible_option_cost
            + self.prospective_yaku_penalty
    }
}

impl UncertaintyTerms {
    fn total(self) -> f64 {
        self.sampling + self.structural_transition + self.outcome_disagreement
    }
}

/// Research-only regularization in the existing point/placement utility unit.
/// These costs do not pretend to be extra terminal probability mass.
#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct BalanceTerms {
    speed_active: bool,
    best_shanten: i32,
    shanten: i32,
    best_live_acceptance: f64,
    live_acceptance: f64,
    live_wall: f64,
    speed_cost: f64,
    paired_dama_risk: f64,
    committed_risk: f64,
    riichi_risk_cost: f64,
}

impl BalanceTerms {
    fn adjustment(self) -> f64 {
        -self.speed_cost - self.riichi_risk_cost
    }
}

#[derive(Clone, Debug)]
struct ActionEvaluation {
    action: Action,
    macro_discard: Option<u8>,
    source: &'static str,
    base_match_utility: f64,
    projection: Option<FullCompletionProjection>,
    terms: StyleTerms,
    style_adjustment: f64,
    uncertainty_terms: UncertaintyTerms,
    model_uncertainty_penalty: f64,
    transition_regularization: f64,
    call_sequence_terms: CallSequenceTerms,
    call_sequence_adjustment: f64,
    riichi_evidence_terms: RiichiEvidenceTerms,
    balance_terms: BalanceTerms,
    defensive_preparation_terms: DefensivePreparationTerms,
    defensive_preparation_adjustment: f64,
    early_defense_terms: EarlyDefenseTerms,
    early_defense_adjustment: f64,

    policy_utility: f64,
    total_utility: f64,
    rollouts: usize,
    eligible_for_selection: bool,
}

#[derive(Clone, Debug)]
struct DrawProjectionTask {
    action: Action,
    discard: Action,
    macro_discard: Option<u8>,
    source: &'static str,
    include_calls: bool,
    commitment: InitialTenpaiCommitment,
    declares_riichi: bool,
}

pub(crate) const UNIFIED_CRITIC_CONCEPT_NAMES: [&str; 11] = [
    "modelReturn",
    "winProbability",
    "avoidDealIn",
    "avoidRankLoss",
    "avoidOtherWin",
    "tenpaiWithinThreeCycles",
    "tenpaiByWall",
    "shortTenpaiTime",
    "conditionalWinValue",
    "manganOrMore",
    "hanemanOrMore",
];

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UnifiedCriticFeatureSnapshot {
    pub concept_names: [&'static str; 11],
    pub baseline_action: String,
    pub candidate_action: String,
    pub strategic_context: StrategicContextSnapshot,
    pub baseline_concepts: [f32; 11],
    pub candidate_concepts: [f32; 11],
    pub concept_delta: [f32; 11],
}

pub(super) fn enabled(decision: &CpuDecisionContext) -> bool {
    decision.capabilities.explainable_unified_policy
        || matches!(
            configuration_value(POLICY_ENV).as_deref(),
            Some(
                "1" | "on"
                    | "true"
                    | "direct-v1"
                    | "adaptive-v1"
                    | "direct-v2"
                    | "adaptive-v2"
                    | "direct-v3"
                    | "adaptive-v3"
                    | "direct-v4"
                    | "adaptive-v4"
                    | "direct-v5"
                    | "adaptive-v5"
                    | "direct-v6"
                    | "adaptive-v6"
                    | "direct-v7"
                    | "adaptive-v7"
                    | "direct-v8"
                    | "adaptive-v8"
                    | "h095",
            )
        )
}

fn policy_mode() -> PolicyMode {
    PolicyMode::AdaptiveV4
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CallSequenceMode {
    Off,
    /// H107: jointly choose the call and its immediate discard, then charge
    /// the loss of present and future safety. It deliberately has no ippatsu,
    /// haitei, or yaku-path exception so the first product candidate changes
    /// only the ordinary quality of an open-call continuation.
    PostCallV1,
    /// H108: H107 plus an absolute escape-tile floor under an immediate
    /// threat. The floor follows the already-selected match safety weight, so
    /// protecting a lead requires more reserve while a necessary comeback
    /// hand is not forced to satisfy the same defensive threshold.
    PostCallV2,
    /// H109: refine the continuation and allow it to reject an optimistic
    /// product call, but cap its call score at the old local-continuation
    /// estimate so the extra search cannot create a new call by itself.
    PostCallV3,
    /// H110: leave call/pass evaluation untouched and refine only the real
    /// discard immediately after our accepted chi/pon under a live threat.
    PostDiscardV1,
    /// H111: replace the legacy all-or-nothing no-yaku rejection only when the
    /// accepted call+discard leaves a strong, open-hand yaku route, one
    /// shanten or better, adequate safety, and enough wall. The route score is
    /// a structural viability index, not a claimed probability.
    YakuRouteV1,
    /// H111b: fixes H111's contradictory reserve gate. The product reserve
    /// axis is intentionally zero before a threat exists, so this version
    /// relies on the terminal downside model in unthreatened positions and
    /// excludes bonus-only material such as dora from the yaku route.
    YakuRouteV2,
    /// H112: only an exact post-call tenpai with a formally evaluated open
    /// yaku on at least 85% of weighted waits may replace the fixed no-yaku
    /// veto. This deliberately excludes one-shanten structural forecasts.
    ExactTenpaiYakuV1,
    /// H113: H112 plus removal of the generic fixed structural-transition
    /// uncertainty when the call is already proven to leave an exact tenpai
    /// with a formal open yaku. Sampling uncertainty, terminal downside,
    /// transition quality, post-call discard risk, and closed-hand value all
    /// remain in the common return.
    ExactTenpaiConfidenceV1,
    /// H160: score pass and each (call, immediate discard) continuation on
    /// one counterfactual frontier. The old local call score is retained only
    /// as a small bounded prior; its fixed no-yaku veto and fixed open-call
    /// uncertainty are replaced by explicit yaku-route and safety terms.
    /// This mirrors regret-search systems in imperfect-information games:
    /// local knowledge constrains an action but does not overrule its shared
    /// continuation return by a different, unbounded utility scale.
    CounterfactualFrontierV1,
    /// H161: safe policy improvement over the frozen product response policy.
    /// Existing concrete-yaku calls keep their H125 evaluation. Only a call
    /// previously made unreachable by the no-yaku veto enters H160's joint
    /// frontier, and it must satisfy an explicit multi-axis evidence gate.
    ConservativeFrontierV2,
    /// H162: H161 with a model-predictive trust region. A speculative
    /// no-yaku deviation is available only while the hand is closed. Once it
    /// opens, continuation returns to H125, preventing synthetic open-state
    /// model error from compounding across a chain of calls.
    ClosedHandTrustRegionV3,
    /// H163: H162 plus an independent 48-rollout determinization. The primary
    /// and secondary hidden-wall samples must both support the deviation,
    /// importing robust search consensus without pretending 96 samples are a
    /// complete statistical proof.
    SplitSampleConsensusV4,
    /// H164: H163 plus an asymmetric trust penalty for an irreversible call.
    /// The legacy structural evaluator is allowed to express lost menzen,
    /// shape, value, and defensive options after removing its hard no-yaku
    /// veto. Positive evidence remains a small prior; negative evidence keeps
    /// its original transition scale, capped so it cannot become another
    /// all-or-nothing veto. This is a conservative-policy-improvement lower
    /// bound, not an imitation target.
    IrreversibleOptionLcbV5,
    /// H204: H160's common call/pass return frontier, restricted to calls with
    /// material positive common return and a two-standard-error-scale win-rate
    /// gain at 96 rollouts. Deal-in and rank-loss projections must remain
    /// effectively non-worse, and an independent 48-rollout sample must agree.
    /// Unsupported calls retain the exact frozen product evaluation.
    ParetoSharedConsensusV6,
    /// H205: H204 with an executable product-equivalence fallback. If either
    /// return sample rejects the candidate call, the complete response is
    /// recomputed with CallSequenceMode::Off, including the legacy immediate
    /// discard, yaku treatment, uncertainty, and transition regularization.
    /// This fixes H204's leak where an unsupported call could still inherit
    /// the experimental post-call discard shortlist.
    ParetoProductSafeConsensusV7,
    /// H206: H205 plus a minimum realizable hand-value check for calls that
    /// have no current yaku. A speculative route must retain at least 1,500
    /// conditional win points in both independent samples. Calls with an
    /// already legal yaku are unaffected. This prevents a large modeled speed
    /// gain from opening a virtually valueless hand that depends on acquiring
    /// a future yaku.
    ParetoProductSafeValueFloorV8,
    /// H207: H205 restricted to calls with a yaku already guaranteed by the
    /// current public hand (value-honor Pon or an existing open-yaku route).
    /// Forecasted future tanyao/flush/honor acquisition is diagnostic only and
    /// cannot authorize opening. Dual-sample return and downside consensus
    /// still applies after this deterministic legality/value boundary.
    ParetoConcreteYakuConsensusV9,
    /// H214 repairs a disagreement between two Level 5 evaluators without
    /// importing H204's broader post-call search. The exact frozen-product
    /// call+discard afterstate must already show positive common return,
    /// material speed gain, concrete yaku, and non-worse deal-in/rank-loss in
    /// two independent samples. Only then are the contradictory negative
    /// legacy transition prior and fixed structural-call uncertainty removed.
    /// The post-call discard, terminal model, style, and every downside term
    /// otherwise remain the product calculation.
    JointAfterstateConflictV10,
    /// H229 treats a call as the same kind of progress transition as a useful
    /// draw. A closed-hand chi/pon may override the staged role heuristic only
    /// when two independent legal-win projections agree that it materially
    /// raises win probability and expected winning points without worsening
    /// deal-in or placement-loss risk. This is deliberately a one-sided,
    /// product-safe experiment: every unsupported response is recomputed by
    /// the frozen Level 5 policy.
    AgariValueConsensusV11,
    /// H230 keeps H229's legal win/value/risk decision exactly, but uses a
    /// cheap public-state/after-call prefilter and reuses the already-computed
    /// frozen-product call when the evidence gate rejects the candidate.
    AgariValueFastV12,
    /// H106 research mode, retaining the explicitly named tactical terms.
    TacticsV1,
}

fn call_sequence_mode() -> CallSequenceMode {
    match configuration_value(CALL_SEQUENCE_ENV).as_deref() {
        Some("post-call-v1") => CallSequenceMode::PostCallV1,
        Some("post-call-v2") => CallSequenceMode::PostCallV2,
        Some("post-call-v3") => CallSequenceMode::PostCallV3,
        Some("post-discard-v1") => CallSequenceMode::PostDiscardV1,
        Some("yaku-route-v1") => CallSequenceMode::YakuRouteV1,
        Some("yaku-route-v2") => CallSequenceMode::YakuRouteV2,
        Some("exact-tenpai-yaku-v1") => CallSequenceMode::ExactTenpaiYakuV1,
        Some("exact-tenpai-confidence-v1") => CallSequenceMode::ExactTenpaiConfidenceV1,
        Some("counterfactual-frontier-v1") => CallSequenceMode::CounterfactualFrontierV1,
        Some("conservative-frontier-v2") => CallSequenceMode::ConservativeFrontierV2,
        Some("closed-hand-trust-region-v3") => CallSequenceMode::ClosedHandTrustRegionV3,
        Some("split-sample-consensus-v4") => CallSequenceMode::SplitSampleConsensusV4,
        Some("irreversible-option-lcb-v5") => CallSequenceMode::IrreversibleOptionLcbV5,
        Some("pareto-shared-consensus-v6") => CallSequenceMode::ParetoSharedConsensusV6,
        Some("pareto-product-safe-consensus-v7") => CallSequenceMode::ParetoProductSafeConsensusV7,
        Some("pareto-product-safe-value-floor-v8") => {
            CallSequenceMode::ParetoProductSafeValueFloorV8
        }
        Some("pareto-concrete-yaku-consensus-v9") => {
            CallSequenceMode::ParetoConcreteYakuConsensusV9
        }
        Some("joint-afterstate-conflict-v10") => CallSequenceMode::JointAfterstateConflictV10,
        Some("agari-value-consensus-v11") => CallSequenceMode::AgariValueConsensusV11,
        Some("agari-value-fast-v12") => CallSequenceMode::AgariValueFastV12,
        Some("tactics-v1") => CallSequenceMode::TacticsV1,
        None | Some(_) => CallSequenceMode::Off,
    }
}

fn call_sequence_enabled(mode: CallSequenceMode) -> bool {
    matches!(
        mode,
        CallSequenceMode::PostCallV1
            | CallSequenceMode::PostCallV2
            | CallSequenceMode::PostCallV3
            | CallSequenceMode::CounterfactualFrontierV1
            | CallSequenceMode::ConservativeFrontierV2
            | CallSequenceMode::ClosedHandTrustRegionV3
            | CallSequenceMode::SplitSampleConsensusV4
            | CallSequenceMode::IrreversibleOptionLcbV5
            | CallSequenceMode::ParetoSharedConsensusV6
            | CallSequenceMode::ParetoProductSafeConsensusV7
            | CallSequenceMode::ParetoProductSafeValueFloorV8
            | CallSequenceMode::ParetoConcreteYakuConsensusV9
            | CallSequenceMode::AgariValueConsensusV11
            | CallSequenceMode::AgariValueFastV12
            | CallSequenceMode::TacticsV1
    )
}

fn agari_value_call_mode(mode: CallSequenceMode) -> bool {
    matches!(
        mode,
        CallSequenceMode::AgariValueConsensusV11 | CallSequenceMode::AgariValueFastV12
    )
}

fn agari_value_candidate_rollouts(mode: CallSequenceMode, product_rollouts: usize) -> usize {
    if mode == CallSequenceMode::AgariValueFastV12 {
        product_rollouts.min(48)
    } else {
        product_rollouts
    }
}

fn conservative_frontier_available(
    mode: CallSequenceMode,
    observation: &Observation,
    action: &Action,
) -> bool {
    if !matches!(
        mode,
        CallSequenceMode::ConservativeFrontierV2
            | CallSequenceMode::ClosedHandTrustRegionV3
            | CallSequenceMode::SplitSampleConsensusV4
            | CallSequenceMode::IrreversibleOptionLcbV5
    ) || call_yaku_path_penalty(observation, action) < 1_000.0
    {
        return false;
    }
    !matches!(
        mode,
        CallSequenceMode::ClosedHandTrustRegionV3
            | CallSequenceMode::SplitSampleConsensusV4
            | CallSequenceMode::IrreversibleOptionLcbV5
    ) || observation.melds[usize::from(observation.player_id)]
        .iter()
        .all(|meld| !meld.opened)
}

fn skill_level() -> usize {
    configuration_value("RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_LEVEL")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(5)
        .clamp(1, 5)
}

fn rollout_plan(decision: &CpuDecisionContext) -> RolloutPlan {
    let requested = full_completion_rollout_count(decision);
    let product_confirmation =
        if configuration_value(CONFIRMATION_BUDGET_OVERRIDE_ENV).as_deref() == Some("1") {
            requested
        } else if configuration_value(POLICY_ENV).is_none()
            && decision.capabilities.explainable_unified_policy
        {
            requested.min(
                decision
                    .capabilities
                    .explainable_unified_confirmation_rollouts
                    .max(1),
            )
        } else {
            requested
        };
    let confirmation = match skill_level() {
        1 => product_confirmation.min(16),
        2 => product_confirmation.min(24),
        3 => product_confirmation.min(48),
        4 => product_confirmation.min(96),
        _ => product_confirmation,
    };
    RolloutPlan {
        screen: if policy_mode().adaptive() {
            confirmation.min(32)
        } else {
            confirmation
        },
        confirmation,
    }
}

pub(super) fn choose_action(
    observation: &Observation,
    actions: &[Action],
    decision: &CpuDecisionContext,
) -> Option<Action> {
    let neutral = neutral_persona();
    if let Some(action) = actions
        .iter()
        .find(|action| action.action_type == ActionType::Tsumo)
    {
        if should_accept_win(observation, action, neutral, decision) {
            return Some(action.clone());
        }
        // A declined all-last tsumo still needs an ordinary discard choice.
    }
    if let Some(action) = actions
        .iter()
        .find(|action| action.action_type == ActionType::Ron)
    {
        return if should_accept_win(observation, action, neutral, decision) {
            Some(action.clone())
        } else {
            actions
                .iter()
                .find(|candidate| candidate.action_type == ActionType::Pass)
                .cloned()
        };
    }
    if actions.len() == 1 {
        // Most opponent discards expose only `Pass`, and a post-riichi discard
        // can also be forced. Running a terminal forecast cannot change a
        // one-action decision, so skip it without changing behavior.
        return actions.first().cloned();
    }

    if decision.capabilities.level == CpuStrengthLevel::Level7
        && let Some(action) = level7::last_discard(observation, decision, actions)
    {
        return Some(action);
    }

    let draw_decision = actions
        .iter()
        .any(|action| action.action_type == ActionType::Discard);
    let riichi_available = actions
        .iter()
        .any(|action| action.action_type == ActionType::Riichi);
    let scope_allows = match configuration_value(SCOPE_ENV).as_deref() {
        Some("draw") => draw_decision,
        Some("response") => !draw_decision,
        Some("riichi") => draw_decision && riichi_available,
        _ => true,
    };
    if !scope_allows {
        // Development data-collection scope: preserve the frozen product
        // action until the requested action family is first encountered.
        return None;
    }

    let style = StyleProfile::configured_for_observation(observation, decision);

    let mut evaluations = if actions
        .iter()
        .any(|action| action.action_type == ActionType::Discard)
    {
        evaluate_draw_actions(observation, actions, decision, neutral, style)
    } else {
        evaluate_response_actions(observation, actions, decision, neutral, style)
    };
    apply_terminal_support_guard(&mut evaluations, repair_mode_enabled(decision));
    if repair_mode_enabled(decision)
        && configuration_value(UKEIRE_PRIORITY_ENV).as_deref() == Some("max-live-v1")
        && !has_immediate_threat(observation)
        && observation.melds[usize::from(observation.player_id)].is_empty()
        && !observation.riichi_declared[usize::from(observation.player_id)]
    {
        apply_ukeire_priority(observation, decision, neutral, &mut evaluations);
    }
    let selected = select_candidate(&evaluations, style)?;
    let selected = public_belief_minimax_regret_override(
        observation,
        actions,
        decision,
        neutral,
        style,
        &evaluations,
        selected,
    );
    let selected =
        goal_distribution_override(observation, decision, neutral, &evaluations, selected);
    let selected =
        immediate_tenpai_push_override(observation, decision, neutral, &evaluations, selected);
    let selected =
        retreat_preserving_push_override(observation, decision, neutral, &evaluations, selected);
    let selected = discard_competing_risk_override(
        observation,
        decision,
        neutral,
        style,
        &evaluations,
        selected,
    );
    let selected = discard_rollout_consensus_override(
        observation,
        decision,
        neutral,
        style,
        &evaluations,
        selected,
    );
    let selected = quiescence_fallback_override(
        observation,
        actions,
        decision,
        neutral,
        style,
        &evaluations,
        selected,
    );
    let selected = factorized_hand_return_override(observation, decision, &evaluations, selected);
    let selected = early_option_pruning_override(
        observation,
        actions,
        decision,
        neutral,
        &evaluations,
        selected,
    );
    let selected = early_central_terminal_domain_override(
        observation,
        decision,
        neutral,
        &evaluations,
        selected,
    );
    let selected = distant_threat_option_override(observation, actions, &evaluations, selected);
    let selected =
        public_leaf_safe_resolver_override(observation, decision, &evaluations, selected);
    let selected = population_consensus_override(observation, decision, &evaluations, selected);
    let selected =
        population_minimax_regret_override(observation, decision, &evaluations, selected);

    let selected =
        value_honor_call_decision_point_override(observation, decision, &evaluations, selected);
    let selected =
        first_riichi_response_fold_override(observation, decision, neutral, &evaluations, selected);
    let selected =
        support_aware_far_hand_frontier_override(observation, decision, &evaluations, selected);
    let selected = early_public_dominance_override(observation, decision, &evaluations, selected);
    let selected =
        threat_terminal_dominance_override(observation, decision, neutral, &evaluations, selected);
    let selected = if decision.capabilities.level == CpuStrengthLevel::Level7 {
        level7::select(observation, decision, &evaluations, selected)
    } else {
        selected
    };

    Some(evaluations[selected].action.clone())
}

/// Validation-only correction for a narrow form of double scoring.  The
/// unified terminal distribution already prices winning, dealing in and the
/// resulting placement, but H095 also adds the legacy local discard score as
/// a transition anchor.  Under a declared threat that anchor can reverse a
/// very large, same-tenpai terminal advantage.  Do not weaken the anchor for
/// every draw: replace the final discard only when a fully confirmed public-
/// state projection dominates on win probability, deal-in probability and
/// public live waits at the same ready-hand distance.
fn threat_terminal_dominance_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(THREAT_TERMINAL_DOMINANCE_ENV).as_deref() != Some("tenpai-v1")
        || !observation
            .riichi_declared
            .iter()
            .enumerate()
            .any(|(player, declared)| player != usize::from(observation.player_id) && *declared)
    {
        return selected;
    }
    let Some(baseline) = evaluations.get(selected) else {
        return selected;
    };
    if baseline.action.action_type != ActionType::Discard || baseline.rollouts < 96 {
        return selected;
    }
    let Some(baseline_projection) = baseline.projection else {
        return selected;
    };
    let baseline_local = evaluate_discard(observation, &baseline.action, neutral, decision);
    if baseline_local.shanten != 0 {
        return selected;
    }

    let replacement = evaluations
        .iter()
        .enumerate()
        .filter(|(index, candidate)| {
            *index != selected
                && candidate.eligible_for_selection
                && candidate.action.action_type == ActionType::Discard
                && candidate.rollouts >= 96
        })
        .filter_map(|(index, candidate)| {
            let projection = candidate.projection?;
            let local = evaluate_discard(observation, &candidate.action, neutral, decision);
            let supported = local.shanten == baseline_local.shanten
                && local.ukeire >= baseline_local.ukeire.saturating_add(2)
                && candidate.base_match_utility >= baseline.base_match_utility + 1_500.0
                && projection.win() >= baseline_projection.win() + 0.15
                && projection.deal_in + 0.015 <= baseline_projection.deal_in
                && projection.deal_in_rank_loss <= baseline_projection.deal_in_rank_loss + 1.0e-9;
            supported.then_some((index, candidate.base_match_utility))
        })
        .max_by(|left, right| {
            left.1
                .total_cmp(&right.1)
                .then_with(|| right.0.cmp(&left.0))
        })
        .map(|(index, _)| index)
        .unwrap_or(selected);

    replacement
}

#[derive(Clone, Copy, Debug)]
struct SupportAwareFarHandCandidate {
    index: usize,
    shanten: i32,
    hand_value: f64,
    danger: f64,
    ukeire: EffectiveTileProfile,
}

/// H228's fast four/five-shanten override uses only deterministic public-state
/// evidence beyond the existing product action. The product baseline may have
/// been selected with terminal rollout; this resolver performs no additional
/// rollout comparison. Clean ukeire is comparable only at the same shanten; a
/// tile type already in our river remains a real draw but is audit-only
/// reacquisition.
fn support_aware_far_hand_frontier_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(FAR_HAND_FRONTIER_ENV).as_deref() != Some("support-aware-ukeire-v1")
        || observation.drawn_tile.is_none()
        || has_immediate_threat(observation)
    {
        return selected;
    }
    let player = usize::from(observation.player_id);
    let turn = observation.discards[player].len() + 1;
    if turn > 6
        || observation.riichi_declared[player]
        || observation.melds[player].iter().any(|meld| meld.opened)
    {
        return selected;
    }
    let Some(baseline_evaluation) = evaluations.get(selected) else {
        return selected;
    };
    if baseline_evaluation.action.action_type != ActionType::Discard {
        return selected;
    }
    let Some(baseline) =
        support_aware_far_hand_candidate(observation, decision, selected, baseline_evaluation)
    else {
        return selected;
    };

    let mut all_candidates = vec![baseline];
    all_candidates.extend(
        evaluations
            .iter()
            .enumerate()
            .filter(|(index, evaluation)| {
                *index != selected && evaluation.action.action_type == ActionType::Discard
            })
            .filter_map(|(index, evaluation)| {
                support_aware_far_hand_candidate(observation, decision, index, evaluation)
            }),
    );
    let candidates = all_candidates
        .iter()
        .copied()
        .filter(|candidate| candidate.index != selected)
        .filter(|candidate| support_aware_far_hand_dominates(baseline, *candidate))
        .collect::<Vec<_>>();

    let replacement = support_aware_far_hand_unique_champion(&candidates);
    if configuration_value(FAR_HAND_FRONTIER_AUDIT_ENV).as_deref() == Some("1") {
        let comparisons = all_candidates
            .iter()
            .map(|candidate| {
                let evaluation = &evaluations[candidate.index];
                serde_json::json!({
                    "action": evaluation.action.to_mjai(),
                    "shanten": candidate.shanten,
                    "structuralUkeire": candidate.ukeire.structural_copies,
                    "structuralTypes": candidate.ukeire.structural_types,
                    "cleanUkeire": candidate.ukeire.clean_copies,
                    "cleanTypes": candidate.ukeire.clean_types,
                    "reacquisitionUkeire": candidate.ukeire.reacquisition_copies,
                    "reacquisitionTypes": candidate.ukeire.reacquisition_types,
                    "handValue": candidate.hand_value,
                    "discardDanger": candidate.danger,
                    "dominatesBaseline": candidate.index != selected
                        && support_aware_far_hand_dominates(baseline, *candidate),
                })
            })
            .collect::<Vec<_>>();
        eprintln!(
            "ORBIT_FAR_HAND_FRONTIER {}",
            serde_json::json!({
                "schemaVersion": 2,
                "model": "support-aware-ukeire-v1",
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": turn,
                "baselineAction": baseline_evaluation.action.to_mjai(),
                "selectedAction": replacement.map(|candidate| evaluations[candidate.index].action.to_mjai()),
                "applied": replacement.is_some(),
                "baselineDominators": candidates.len(),
                "ambiguousNonDominatedFallback": candidates.len() > 1 && replacement.is_none(),
                "terminalRolloutUsedForSelection": baseline_evaluation.rollouts > 0,
                "baselineActionSource": "existing-product-policy",
                "baselineRollouts": baseline_evaluation.rollouts,
                "terminalRolloutUsedForOverrideComparison": false,
                "twoDrawProjectionUsedForSelection": false,
                "rolloutSelectionPolicy": "existing-product-policy-baseline",
                "requestedFullCompletionRollouts": configuration_value(
                    "RIICHI_ORBIT_BENCHMARK_FULL_COMPLETION_ROLLOUTS"
                ),
                "effectiveSelectionRollouts": full_completion_rollout_count(decision),
                "rawUkeireCrossShantenComparison": false,
                "primaryProgressSupport": "clean-only",
                "reacquisitionRole": "diagnostic-only",
                "paretoAxes": ["shanten", "hand-value", "discard-danger", "same-shanten-clean-ukeire"],
                "candidates": comparisons,
                "reason": "現行製品方策がrolloutで選び得たbaselineを起点にし、追加の二手先展開や終局rolloutを行わず、公開情報の向聴・手牌価値・危険度・同向聴clean受入れだけをfast public Pareto比較",
            })
        );
    }
    replacement.map_or(selected, |candidate| candidate.index)
}

fn support_aware_far_hand_candidate(
    observation: &Observation,
    decision: &CpuDecisionContext,
    index: usize,
    evaluation: &ActionEvaluation,
) -> Option<SupportAwareFarHandCandidate> {
    let tile = evaluation.action.tile?;
    let player = usize::from(observation.player_id);
    let mut hand = observation.hands[player].clone();
    remove_tile(&mut hand, tile);
    let shanten = calculate_shanten(&hand);
    if !(4..=5).contains(&shanten) {
        return None;
    }
    let ukeire = effective_tile_profile_with_visible_and_own_discards(
        &hand,
        shanten,
        &decision.public.visible_counts,
        &observation.discards[player],
        Some(tile),
    );
    let progress_shanten = public_progress_shanten(
        shanten,
        ukeire.structural_copies,
        observation.tiles_remaining,
    );
    Some(SupportAwareFarHandCandidate {
        index,
        shanten,
        hand_value: decision_value_score(observation, &hand, progress_shanten, decision),
        danger: discard_danger(observation, tile / 4, decision),
        ukeire,
    })
}

fn support_aware_far_hand_dominates(
    baseline: SupportAwareFarHandCandidate,
    candidate: SupportAwareFarHandCandidate,
) -> bool {
    const EPSILON: f64 = 1.0e-9;
    if candidate.shanten > baseline.shanten
        || candidate.hand_value + EPSILON < baseline.hand_value
        || candidate.danger > baseline.danger + EPSILON
    {
        return false;
    }
    // Acceptance counts are comparable only when both root afterstates are at
    // the same shanten. Reacquisition remains structurally valid, but it is
    // audit-only and cannot establish either non-loss or strict progress on
    // the root Pareto frontier.
    if candidate.shanten == baseline.shanten
        && candidate.ukeire.clean_copies < baseline.ukeire.clean_copies
    {
        return false;
    }
    candidate.shanten < baseline.shanten
        || candidate.hand_value > baseline.hand_value + EPSILON
        || candidate.danger + EPSILON < baseline.danger
        || (candidate.shanten == baseline.shanten
            && candidate.ukeire.clean_copies > baseline.ukeire.clean_copies)
}

/// A structural override is allowed only when one candidate Pareto-dominates
/// every other baseline dominator. Picking a lexicographic winner from several
/// incomparable candidates would turn tiny model differences into an action
/// change, which is precisely the instability this resolver is meant to avoid.
fn support_aware_far_hand_unique_champion(
    candidates: &[SupportAwareFarHandCandidate],
) -> Option<SupportAwareFarHandCandidate> {
    let mut champions = candidates.iter().copied().filter(|candidate| {
        candidates.iter().all(|other| {
            other.index == candidate.index || support_aware_far_hand_dominates(*other, *candidate)
        })
    });
    let champion = champions.next()?;
    champions.next().is_none().then_some(champion)
}

/// H239 corrects only a mechanically dominated early discard. It does not
/// assume that honors should always be discarded first and it does not use a
/// Mortal action. The existing product baseline may have been selected with
/// terminal rollout, but this override adds no second rollout comparison. The
/// replacement is a singleton non-value honor, while the frozen product
/// selected a singleton numbered tile already present before the draw. Both
/// afterstates must have the same shanten, and the honor exit must add at least
/// two clean improving tile types / eight physical copies without losing hand
/// value or safety.
///
/// Requiring an established (non-tsumogiri) numbered tile incorporates the
/// H227 causal audit: a newly drawn connector is not retroactively treated as
/// a long-lived plan.  Rich kokushi routes, value honors and honor dora remain
/// outside the override.
fn early_public_dominance_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(EARLY_PUBLIC_DOMINANCE_ENV).as_deref()
        != Some("singleton-honor-clean-ukeire-v1")
        || observation.drawn_tile.is_none()
        || has_immediate_threat(observation)
    {
        return selected;
    }
    let player = usize::from(observation.player_id);
    let turn = observation.discards[player].len() + 1;
    if turn > 4
        || observation.riichi_declared[player]
        || observation.melds[player].iter().any(|meld| meld.opened)
    {
        return selected;
    }
    let Some(baseline_evaluation) = evaluations.get(selected) else {
        return selected;
    };
    let Some(baseline_tile) = baseline_evaluation.action.tile else {
        return selected;
    };
    let baseline_type = baseline_tile / 4;
    if baseline_evaluation.action.action_type != ActionType::Discard
        || baseline_type >= 27
        || observation.drawn_tile == Some(baseline_tile)
    {
        return selected;
    }

    let mut counts = [0u8; 34];
    for &tile in &observation.hands[player] {
        counts[usize::try_from(tile / 4).unwrap_or_default()] =
            counts[usize::try_from(tile / 4).unwrap_or_default()].saturating_add(1);
    }
    if counts[usize::from(baseline_type)] != 1 || early_has_rich_kokushi_route(&counts) {
        return selected;
    }
    let Some(baseline) =
        support_aware_far_hand_candidate(observation, decision, selected, baseline_evaluation)
    else {
        return selected;
    };

    let candidates = evaluations
        .iter()
        .enumerate()
        .filter(|(index, evaluation)| {
            *index != selected && evaluation.action.action_type == ActionType::Discard
        })
        .filter_map(|(index, evaluation)| {
            let tile = evaluation.action.tile?;
            let tile_type = tile / 4;
            (tile_type >= 27
                && counts[usize::from(tile_type)] == 1
                && !is_value_honor_for(observation, player, tile_type)
                && !is_dora_type(observation, tile_type))
            .then_some((index, evaluation, tile_type))
        })
        .filter_map(|(index, evaluation, tile_type)| {
            let candidate =
                support_aware_far_hand_candidate(observation, decision, index, evaluation)?;
            early_public_dominance_is_supported(baseline, candidate)
                .then_some((candidate, tile_type))
        })
        .max_by(|left, right| {
            left.0
                .ukeire
                .clean_copies
                .cmp(&right.0.ukeire.clean_copies)
                .then_with(|| left.0.ukeire.clean_types.cmp(&right.0.ukeire.clean_types))
                .then_with(|| left.0.hand_value.total_cmp(&right.0.hand_value))
                .then_with(|| right.0.danger.total_cmp(&left.0.danger))
                .then_with(|| right.1.cmp(&left.1))
        });
    let Some((replacement, replacement_type)) = candidates else {
        return selected;
    };

    if configuration_value(EARLY_PUBLIC_DOMINANCE_AUDIT_ENV).as_deref() == Some("1") {
        eprintln!(
            "ORBIT_EARLY_PUBLIC_DOMINANCE {}",
            serde_json::json!({
                "schemaVersion": 2,
                "model": "singleton-honor-clean-ukeire-v1",
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": turn,
                "baselineAction": baseline_evaluation.action.to_mjai(),
                "selectedAction": evaluations[replacement.index].action.to_mjai(),
                "baselineShanten": baseline.shanten,
                "selectedShanten": replacement.shanten,
                "baselineCleanUkeire": baseline.ukeire.clean_copies,
                "selectedCleanUkeire": replacement.ukeire.clean_copies,
                "baselineCleanTypes": baseline.ukeire.clean_types,
                "selectedCleanTypes": replacement.ukeire.clean_types,
                "baselineHandValue": baseline.hand_value,
                "selectedHandValue": replacement.hand_value,
                "baselineDanger": baseline.danger,
                "selectedDanger": replacement.danger,
                "selectedHonorType": replacement_type,
                "minimumCleanCopyGain": 8,
                "minimumCleanTypeGain": 2,
                "terminalRolloutUsedForSelection": baseline_evaluation.rollouts > 0,
                "baselineActionSource": "existing-product-policy",
                "baselineRollouts": baseline_evaluation.rollouts,
                "terminalRolloutUsedForOverrideComparison": false,
                "mortalRuntimeInput": false,
                "reason": "現行製品方策がrolloutで選び得たbaselineに対し、序盤の同向聴で孤立非役牌の字牌を外す方が実在する改善牌を2種8枚以上増やし、打点と安全性も落とさないため、追加rolloutなしで置換",
            })
        );
    }
    replacement.index
}

fn early_public_dominance_is_supported(
    baseline: SupportAwareFarHandCandidate,
    candidate: SupportAwareFarHandCandidate,
) -> bool {
    const EPSILON: f64 = 1.0e-9;
    candidate.shanten == baseline.shanten
        && candidate.ukeire.clean_copies >= baseline.ukeire.clean_copies.saturating_add(8)
        && candidate.ukeire.clean_types >= baseline.ukeire.clean_types.saturating_add(2)
        && candidate.hand_value + EPSILON >= baseline.hand_value
        && candidate.danger <= baseline.danger + EPSILON
}

/// H213 repairs an asymmetric model-domain error without turning every honor
/// into an automatic first discard.  Mortal-gap analysis repeatedly found the
/// same public class: in an early quiet hand, the product kept a singleton
/// non-value honor and discarded a suited tile, even when removing the honor
/// preserved or improved exact shanten.  H197 exposed all structurally strong
/// actions and consequently over-pruned value honors and other real options.
///
/// This resolver is narrower and distributional.  It admits only a singleton
/// non-value, non-dora honor, confirms that discard with the same rollout
/// budget as the product choice, then requires comparable win/deal-in/rank-loss
/// distributions.  A lower-shanten afterstate may replace an unsupported
/// product projection; a same-shanten replacement must also preserve local
/// utility and ukeire.  Mortal actions and Q values are not runtime inputs.
fn early_option_pruning_override(
    observation: &Observation,
    actions: &[Action],
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(EARLY_OPTION_PRUNING_ENV).as_deref()
        != Some("nonvalue-honor-distribution-v1")
        || has_immediate_threat(observation)
    {
        return selected;
    }
    let player = usize::from(observation.player_id);
    if observation.discards[player].len() > 3
        || observation.melds[player].iter().any(|meld| meld.opened)
    {
        return selected;
    }
    let Some(baseline) = evaluations.get(selected) else {
        return selected;
    };
    let Some(baseline_tile) = baseline.action.tile else {
        return selected;
    };
    if baseline.action.action_type != ActionType::Discard || baseline_tile / 4 >= 27 {
        return selected;
    }
    let baseline_local = evaluate_discard(observation, &baseline.action, neutral, decision);
    if baseline_local.shanten < 3 {
        return selected;
    }
    let requested = full_completion_rollout_count(decision).max(32);
    let baseline_projection = if baseline.rollouts >= requested {
        baseline.projection
    } else {
        Some(full_completion_after_discard_with_commitment(
            observation,
            &baseline.action,
            decision,
            true,
            requested,
            InitialTenpaiCommitment::Automatic,
        ))
    };

    let mut honor_counts = [0u8; 34];
    for &tile in &observation.hands[player] {
        honor_counts[usize::try_from(tile / 4).unwrap_or_default()] =
            honor_counts[usize::try_from(tile / 4).unwrap_or_default()].saturating_add(1);
    }
    let candidates = actions
        .iter()
        .filter(|action| action.action_type == ActionType::Discard)
        .filter_map(|action| {
            let tile = action.tile?;
            let tile_type = tile / 4;
            (tile_type >= 27
                && honor_counts[usize::from(tile_type)] == 1
                && !is_value_honor_for(observation, player, tile_type)
                && !is_dora_type(observation, tile_type))
            .then_some(action)
        })
        .map(|action| {
            let local = evaluate_discard(observation, action, neutral, decision);
            let projection = full_completion_after_discard_with_commitment(
                observation,
                action,
                decision,
                true,
                requested,
                InitialTenpaiCommitment::Automatic,
            );
            let base_match_utility =
                unified_match_utility(observation, action, decision, projection, false);
            (action, local, projection, base_match_utility)
        })
        .filter(|(_, local, projection, utility)| {
            early_option_pruning_candidate_is_supported(
                baseline_local,
                *local,
                baseline_projection,
                *projection,
                baseline.base_match_utility,
                *utility,
            )
        })
        .max_by(|left, right| {
            right
                .1
                .shanten
                .cmp(&left.1.shanten)
                .then_with(|| left.3.total_cmp(&right.3))
                .then_with(|| left.1.utility.total_cmp(&right.1.utility))
                .then_with(|| right.0.tile.cmp(&left.0.tile))
        });
    let Some((action, local, projection, base_match_utility)) = candidates else {
        return selected;
    };
    let replacement = evaluations
        .iter()
        .position(|evaluation| evaluation.action == *action)
        .unwrap_or(selected);
    if replacement == selected {
        return selected;
    }
    if configuration_value(EARLY_OPTION_PRUNING_AUDIT_ENV).as_deref() == Some("1") {
        eprintln!(
            "ORBIT_EARLY_OPTION_PRUNING {}",
            serde_json::json!({
                "schemaVersion": 1,
                "model": "nonvalue-honor-distribution-v1",
                "teacher": "abstract Mortal-gap hypothesis; runtime uses no Mortal action or Q",
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[player].len(),
                "baselineAction": baseline.action.to_mjai(),
                "selectedAction": action.to_mjai(),
                "baselineShanten": baseline_local.shanten,
                "selectedShanten": local.shanten,
                "baselineUkeire": baseline_local.ukeire,
                "selectedUkeire": local.ukeire,
                "baselineLocalUtility": baseline_local.utility,
                "selectedLocalUtility": local.utility,
                "baselineProjectionValid": baseline_projection.is_some_and(terminal_distribution_is_valid),
                "baselineTerminal": baseline_projection.map(terminal_risk_audit),
                "selectedTerminal": terminal_risk_audit(projection),
                "baselineMatchUtility": baseline.base_match_utility,
                "selectedMatchUtility": base_match_utility,
                "rollouts": requested,
                "reason": "序盤の孤立非役牌を、形・和了・放銃・順位下落の同一分布で再確認して不要な選択肢を整理",
            })
        );
    }
    replacement
}

fn early_option_pruning_candidate_is_supported(
    baseline_local: DiscardEvaluation,
    candidate_local: DiscardEvaluation,
    baseline_projection: Option<FullCompletionProjection>,
    candidate_projection: FullCompletionProjection,
    baseline_match_utility: f64,
    candidate_match_utility: f64,
) -> bool {
    if candidate_local.shanten > baseline_local.shanten
        || !terminal_distribution_is_valid(candidate_projection)
    {
        return false;
    }
    let structural_improvement = candidate_local.shanten < baseline_local.shanten;
    let same_shape_supported = candidate_local.utility + 2.0 >= baseline_local.utility
        && candidate_local.ukeire >= baseline_local.ukeire;
    if !structural_improvement && !same_shape_supported {
        return false;
    }
    let Some(baseline_projection) =
        baseline_projection.filter(|value| terminal_distribution_is_valid(*value))
    else {
        return structural_improvement;
    };
    candidate_projection.win() + 0.015 >= baseline_projection.win()
        && candidate_projection.deal_in <= baseline_projection.deal_in + 0.004
        && candidate_projection.deal_in_rank_loss <= baseline_projection.deal_in_rank_loss + 0.004
        && candidate_match_utility + 350.0 >= baseline_match_utility
}

/// Issue #98: an early 4/5/6 discard is not intrinsically wrong, but an
/// out-of-domain all-zero terminal result is not evidence that it is right.
/// The product keeps its broad rollout domain capped at four shanten for
/// latency. When the selected central discard falls just outside that domain,
/// this narrow resolver evaluates that one action to five shanten and compares
/// it with legal singleton non-value honors on two common-random terminal
/// samples. Selection is based on hand-end return: win probability and score
/// distribution, deal-in, other wins, exhaustive draws and placement. Exact
/// shanten remains an audited state label and is not an acceptance condition.
fn early_central_terminal_domain_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    let mode = early_central_terminal_domain_mode();
    if !matches!(
        mode.as_deref(),
        Some(
            "invalid-mass-v1"
                | "terminal-return-v2"
                | "terminal-return-v3"
                | "terminal-return-v4"
                | "terminal-return-v5"
                | "terminal-return-v6"
                | "terminal-return-shape-v7"
                | "terminal-return-shape-terminal-v8"
                | "terminal-return-role-frontier-v9"
                | "terminal-return-plan-closure-v10"
        )
    ) || has_immediate_threat(observation)
    {
        return selected;
    }
    let player = usize::from(observation.player_id);
    if mode.as_deref() == Some("terminal-return-plan-closure-v10")
        && observation.discards[player].len() == 4
    {
        let Some(baseline) = evaluations.get(selected) else {
            return selected;
        };
        return early_one_turn_plan_closure_override(
            observation,
            decision,
            neutral,
            evaluations,
            selected,
            baseline,
        );
    }
    if observation.discards[player].len() > 3
        || observation.melds[player].iter().any(|meld| meld.opened)
    {
        return selected;
    }
    let Some(baseline) = evaluations.get(selected) else {
        return selected;
    };
    let Some(baseline_tile) = baseline.action.tile else {
        return selected;
    };
    let baseline_type = baseline_tile / 4;
    if baseline.action.action_type != ActionType::Discard
        || baseline_type >= 27
        || !matches!(baseline_type % 9, 3..=5)
        || baseline
            .projection
            .is_some_and(terminal_distribution_is_valid)
    {
        return selected;
    }
    if matches!(
        mode.as_deref(),
        Some(
            "terminal-return-v2"
                | "terminal-return-v3"
                | "terminal-return-v4"
                | "terminal-return-v5"
                | "terminal-return-v6"
                | "terminal-return-shape-v7"
                | "terminal-return-shape-terminal-v8"
                | "terminal-return-role-frontier-v9"
                | "terminal-return-plan-closure-v10"
        )
    ) {
        return early_central_terminal_return_override(
            observation,
            decision,
            neutral,
            evaluations,
            selected,
            baseline,
            mode.as_deref().unwrap_or_default(),
        );
    }

    // Historical H217 diagnostic retained for exact replay. Unlike the v2
    // product repair above, this branch uses lower shanten and local utility.
    let baseline_local = evaluate_discard(observation, &baseline.action, neutral, decision);
    let mut counts = [0u8; 34];
    for &tile in &observation.hands[player] {
        counts[usize::try_from(tile / 4).unwrap_or_default()] =
            counts[usize::try_from(tile / 4).unwrap_or_default()].saturating_add(1);
    }
    let candidate = evaluations
        .iter()
        .enumerate()
        .filter(|(_, evaluation)| evaluation.action.action_type == ActionType::Discard)
        .filter_map(|(index, evaluation)| {
            let tile = evaluation.action.tile?;
            let tile_type = tile / 4;
            (tile_type >= 27
                && counts[usize::from(tile_type)] == 1
                && !is_value_honor_for(observation, player, tile_type)
                && !is_dora_type(observation, tile_type))
            .then_some((index, evaluation, tile_type))
        })
        .filter_map(|(index, evaluation, tile_type)| {
            let projection = evaluation
                .projection
                .filter(|projection| terminal_distribution_is_valid(*projection))?;
            let local = evaluate_discard(observation, &evaluation.action, neutral, decision);
            early_central_domain_candidate_is_supported(
                baseline_local,
                local,
                baseline.projection,
                Some(projection),
            )
            .then_some((index, evaluation, tile_type, local, projection))
        })
        .max_by(|left, right| {
            right
                .3
                .shanten
                .cmp(&left.3.shanten)
                .then_with(|| left.3.utility.total_cmp(&right.3.utility))
                .then_with(|| left.1.total_utility.total_cmp(&right.1.total_utility))
                .then_with(|| right.2.cmp(&left.2))
        });
    let Some((replacement, evaluation, _, local, projection)) = candidate else {
        return selected;
    };
    if replacement == selected {
        return selected;
    }
    if configuration_value(EARLY_CENTRAL_DOMAIN_AUDIT_ENV).as_deref() == Some("1") {
        eprintln!(
            "ORBIT_EARLY_CENTRAL_DOMAIN {}",
            serde_json::json!({
                "schemaVersion": 1,
                "model": "invalid-mass-v1",
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[player].len() + 1,
                "baselineAction": baseline.action.to_mjai(),
                "selectedAction": evaluation.action.to_mjai(),
                "baselineShanten": baseline_local.shanten,
                "selectedShanten": local.shanten,
                "baselineLocalUtility": baseline_local.utility,
                "selectedLocalUtility": local.utility,
                "baselineTerminalDistributionValid": false,
                "selectedTerminal": terminal_risk_audit(projection),
                "reason": "序盤中央牌切りの終局分布が計算範囲外のときだけ、シャンテンと局所効率を改善する計算可能な孤立非役牌へ置換",
            })
        );
    }
    replacement
}

fn early_central_terminal_domain_mode() -> Option<String> {
    // Product invariant: never resolve the known all-zero domain hole with a
    // shanten-only rule. Local benchmarks can still turn the candidate off to
    // preserve a byte-for-byte frozen Level 5 control arm.
    Some("terminal-return-v6".to_owned())
}

#[derive(Clone, Copy, Debug)]
struct EarlyTerminalReturnEvidence {
    projections: [FullCompletionProjection; 2],
    match_utilities: [f64; 2],
    rollouts_per_half: usize,
}

const H227_MINIMUM_SPLIT_RETURN_GAIN: f64 = 150.0;
const H227_MINIMUM_SPLIT_WIN_PROBABILITY_GAIN: f64 = 0.01;

impl EarlyTerminalReturnEvidence {
    fn mean_match_utility(self) -> f64 {
        (self.match_utilities[0] + self.match_utilities[1]) * 0.5
    }

    fn mean_win_probability(self) -> f64 {
        (self.projections[0].win() + self.projections[1].win()) * 0.5
    }

    fn mean_expected_win_points(self) -> f64 {
        (self.projections[0].expected_win_value + self.projections[1].expected_win_value) * 50.0
    }

    fn mean_deal_in_probability(self) -> f64 {
        (self.projections[0].deal_in + self.projections[1].deal_in) * 0.5
    }

    fn mean_deal_in_rank_loss_probability(self) -> f64 {
        (self.projections[0].deal_in_rank_loss + self.projections[1].deal_in_rank_loss) * 0.5
    }

    fn minimum_split_expected_win_points(self) -> f64 {
        self.projections
            .into_iter()
            .map(|projection| projection.expected_win_value * 100.0)
            .fold(f64::INFINITY, f64::min)
    }

    fn mean_conditional_win_points(self) -> f64 {
        let win = self.projections[0].win() + self.projections[1].win();
        if win <= 1.0e-12 {
            0.0
        } else {
            (self.projections[0].expected_win_value + self.projections[1].expected_win_value)
                * 100.0
                / win
        }
    }
}

fn maximum_disjoint_completed_sequences_in_suit(mut counts: [u8; 9]) -> u8 {
    fn search(counts: &mut [u8; 9], start: usize) -> u8 {
        if start > 6 {
            return 0;
        }
        let maximum_take = counts[start].min(counts[start + 1]).min(counts[start + 2]);
        let mut best = search(counts, start + 1);
        for take in 1..=maximum_take {
            counts[start] -= 1;
            counts[start + 1] -= 1;
            counts[start + 2] -= 1;
            best = best.max(take + search(counts, start + 1));
        }
        counts[start] += maximum_take;
        counts[start + 1] += maximum_take;
        counts[start + 2] += maximum_take;
        best
    }

    search(&mut counts, 0)
}

fn tile_belongs_to_completed_sequence(counts: &[u8; 34], tile_type: u8) -> bool {
    if tile_type >= 27 {
        return false;
    }
    let suit_base = usize::from(tile_type / 9) * 9;
    let rank = usize::from(tile_type % 9);
    (0..=6).any(|start| {
        start <= rank
            && rank <= start + 2
            && (start..=start + 2).all(|offset| counts[suit_base + offset] > 0)
    })
}

/// Returns the named early shape that would be destroyed by discarding the
/// only copy of `tile_type`. This is intentionally narrower than generic
/// shanten or ukeire: a redundant connector in 1234567 is not treated as a
/// lost completed sequence, and 12/89 edge shapes are not called two-sided.
fn early_singleton_shape_preservation_role(
    counts: &[u8; 34],
    tile_type: u8,
) -> Option<&'static str> {
    if tile_type >= 27 || counts[usize::from(tile_type)] != 1 {
        return None;
    }
    let suit_base = usize::from(tile_type / 9) * 9;
    let rank = usize::from(tile_type % 9);
    let suit_counts = std::array::from_fn(|offset| counts[suit_base + offset]);
    let before = maximum_disjoint_completed_sequences_in_suit(suit_counts);
    let mut after_counts = suit_counts;
    after_counts[rank] -= 1;
    let after = maximum_disjoint_completed_sequences_in_suit(after_counts);
    if after < before {
        return Some("completed-sequence");
    }
    if tile_belongs_to_completed_sequence(counts, tile_type) {
        return None;
    }
    let has_left_two_sided = (2..=7).contains(&rank) && counts[suit_base + rank - 1] > 0;
    let has_right_two_sided = (1..=6).contains(&rank) && counts[suit_base + rank + 1] > 0;
    (has_left_two_sided || has_right_two_sided).then_some("two-sided-taatsu")
}

/// Names a terminal that has no duplicate and no adjacent tile within two
/// ranks. Such a tile cannot currently be a pair, edge wait, closed wait, or
/// completed sequence. V8 may compare it with the non-value honor exits used
/// by v7, while all connected terminals remain ordinary Level 5 candidates.
fn early_isolated_singleton_terminal(counts: &[u8; 34], tile_type: u8) -> bool {
    if !early_isolated_singleton_numbered_tile(counts, tile_type) {
        return false;
    }
    matches!(tile_type % 9, 0 | 8)
}

/// A numbered tile with no duplicate and no tile within two ranks in its
/// suit. Unlike shanten alone, this names the concrete reason the tile can be
/// removed without breaking a pair, sequence, edge wait, closed wait, or
/// two-sided taatsu. H226 adds these shape-neutral numbered exits so the
/// resolver does not compare only terminals and honors while omitting an
/// equally disconnected simple tile.
fn early_isolated_singleton_numbered_tile(counts: &[u8; 34], tile_type: u8) -> bool {
    if tile_type >= 27 || counts[usize::from(tile_type)] != 1 {
        return false;
    }
    let suit_base = usize::from(tile_type / 9) * 9;
    let rank = usize::from(tile_type % 9);
    (0..9).all(|other_rank| {
        other_rank == rank || other_rank.abs_diff(rank) > 2 || counts[suit_base + other_rank] == 0
    })
}

fn early_has_rich_kokushi_route(counts: &[u8; 34]) -> bool {
    const TERMINAL_HONOR_TYPES: [usize; 13] = [0, 8, 9, 17, 18, 26, 27, 28, 29, 30, 31, 32, 33];
    TERMINAL_HONOR_TYPES
        .into_iter()
        .filter(|&tile_type| counts[tile_type] > 0)
        .count()
        >= 9
}

fn early_allows_isolated_terminal_replacement(
    mode: &str,
    use_shape_preservation_rule: bool,
    counts: &[u8; 34],
    tile_type: u8,
) -> bool {
    matches!(
        mode,
        "terminal-return-shape-terminal-v8"
            | "terminal-return-role-frontier-v9"
            | "terminal-return-plan-closure-v10"
    ) && use_shape_preservation_rule
        && !early_has_rich_kokushi_route(counts)
        && early_isolated_singleton_terminal(counts, tile_type)
}

fn early_allows_isolated_simple_replacement(
    mode: &str,
    use_shape_preservation_rule: bool,
    counts: &[u8; 34],
    tile_type: u8,
) -> bool {
    matches!(
        mode,
        "terminal-return-role-frontier-v9" | "terminal-return-plan-closure-v10"
    ) && use_shape_preservation_rule
        && !early_has_rich_kokushi_route(counts)
        && !matches!(tile_type % 9, 0 | 8)
        && early_isolated_singleton_numbered_tile(counts, tile_type)
}

fn early_terminal_return_evidence_with_rollouts(
    observation: &Observation,
    decision: &CpuDecisionContext,
    action: &Action,
    requested: usize,
) -> Option<EarlyTerminalReturnEvidence> {
    let rollouts_per_half = (requested / 2).max(16);
    let projections = [0, rollouts_per_half].map(|sample_offset| {
        full_completion_after_discard_with_commitment_and_sample_offset_and_max_initial_shanten(
            observation,
            action,
            decision,
            true,
            rollouts_per_half,
            InitialTenpaiCommitment::Automatic,
            sample_offset,
            5,
        )
    });
    early_terminal_return_evidence_from_projections(
        observation,
        decision,
        action,
        projections,
        rollouts_per_half,
    )
}

fn early_terminal_return_evidence_from_projections(
    observation: &Observation,
    decision: &CpuDecisionContext,
    action: &Action,
    projections: [FullCompletionProjection; 2],
    rollouts_per_half: usize,
) -> Option<EarlyTerminalReturnEvidence> {
    projections
        .into_iter()
        .all(terminal_distribution_is_valid)
        .then(|| EarlyTerminalReturnEvidence {
            projections,
            match_utilities: projections.map(|projection| {
                unified_match_utility(observation, action, decision, projection, false)
            }),
            rollouts_per_half,
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EarlyNamedShape {
    role: &'static str,
    first_tile_type: u8,
    len: u8,
}

impl EarlyNamedShape {
    fn tile_types(self) -> Vec<u8> {
        (0..self.len)
            .map(|offset| self.first_tile_type + offset)
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EarlyOneTurnPlan {
    previous_exit_type: u8,
    previous_exit_tier: u8,
    drawn_exit_type: u8,
    drawn_exit_tier: u8,
    retained_shape: EarlyNamedShape,
}

/// H227 is deliberately asymmetric: H226 may protect a route that was already
/// in the hand, but it must not reinterpret a newly drawn 4/5/6 as an
/// established plan. A physical tile id is used rather than only the tile
/// type so a non-drawn copy remains distinguishable from tsumogiri.
fn early_h227_root_shape_preservation_allowed(
    mode: &str,
    baseline_tile: u8,
    drawn_tile: Option<u8>,
) -> bool {
    mode != "terminal-return-plan-closure-v10" || drawn_tile != Some(baseline_tile)
}

fn early_h227_plan_context_is_eligible(
    turn: usize,
    closed_hand: bool,
    no_intervening_own_call: bool,
    immediate_threat: bool,
    riichi_declared: bool,
    previous_discard_tsumogiri: Option<bool>,
    own_event_sequence_is_exact: bool,
) -> bool {
    turn == 5
        && closed_hand
        && no_intervening_own_call
        && !immediate_threat
        && !riichi_declared
        && previous_discard_tsumogiri == Some(false)
        && own_event_sequence_is_exact
}

fn early_h227_observation_is_current_own_draw(observation: &Observation, player: usize) -> bool {
    let Some(event) = observation.last_public_event() else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(event) else {
        return false;
    };
    value.get("actor").and_then(serde_json::Value::as_u64) == Some(player as u64)
        && value.get("type").and_then(serde_json::Value::as_str) == Some("tsumo")
}

fn early_h227_exit_tier(
    counts: &[u8; 34],
    tile_type: u8,
    is_red: bool,
    is_dora: bool,
    is_value_honor: bool,
) -> Option<u8> {
    if is_red || is_dora || is_value_honor || counts.get(usize::from(tile_type)).copied() != Some(1)
    {
        return None;
    }
    if tile_type >= 27 {
        return Some(0);
    }
    early_isolated_singleton_numbered_tile(counts, tile_type)
        .then(|| early_shape_exit_tier(tile_type))
}

fn early_named_shapes_destroyed_by_discard(
    counts: &[u8; 34],
    tile_type: u8,
) -> Vec<EarlyNamedShape> {
    let Some(role) = early_singleton_shape_preservation_role(counts, tile_type) else {
        return Vec::new();
    };
    let suit_base = tile_type / 9 * 9;
    let rank = tile_type % 9;
    if role == "completed-sequence" {
        return (0u8..=6)
            .filter(|&start| start <= rank && rank <= start + 2)
            .filter(|&start| {
                (0..3).all(|offset| counts[usize::from(suit_base + start + offset)] > 0)
            })
            .map(|start| EarlyNamedShape {
                role,
                first_tile_type: suit_base + start,
                len: 3,
            })
            .collect();
    }
    (1u8..=6)
        .filter(|&start| start <= rank && rank <= start + 1)
        .filter(|&start| {
            counts[usize::from(suit_base + start)] > 0
                && counts[usize::from(suit_base + start + 1)] > 0
        })
        .map(|start| EarlyNamedShape {
            role,
            first_tile_type: suit_base + start,
            len: 2,
        })
        .collect()
}

fn early_named_shape_exists(counts: &[u8; 34], shape: EarlyNamedShape) -> bool {
    (0..shape.len).all(|offset| counts[usize::from(shape.first_tile_type + offset)] > 0)
}

#[allow(clippy::too_many_arguments)]
fn early_h227_reconstruct_plan(
    previous_reconstructed_counts: &[u8; 34],
    current_before_draw_counts: &[u8; 34],
    current_counts: &[u8; 34],
    previous_exit_type: u8,
    previous_exit_is_red: bool,
    previous_exit_is_dora: bool,
    previous_exit_is_value_honor: bool,
    drawn_exit_type: u8,
    drawn_exit_is_red: bool,
    drawn_exit_is_dora: bool,
    drawn_exit_is_value_honor: bool,
    baseline_type: u8,
) -> Option<EarlyOneTurnPlan> {
    let previous_exit_tier = early_h227_exit_tier(
        previous_reconstructed_counts,
        previous_exit_type,
        previous_exit_is_red,
        previous_exit_is_dora,
        previous_exit_is_value_honor,
    )?;
    let drawn_exit_tier = early_h227_exit_tier(
        current_counts,
        drawn_exit_type,
        drawn_exit_is_red,
        drawn_exit_is_dora,
        drawn_exit_is_value_honor,
    )?;
    if drawn_exit_tier > previous_exit_tier {
        return None;
    }
    let retained_shape = early_named_shapes_destroyed_by_discard(current_counts, baseline_type)
        .into_iter()
        .find(|&shape| {
            early_named_shape_exists(previous_reconstructed_counts, shape)
                && early_named_shape_exists(current_before_draw_counts, shape)
        })?;
    Some(EarlyOneTurnPlan {
        previous_exit_type,
        previous_exit_tier,
        drawn_exit_type,
        drawn_exit_tier,
        retained_shape,
    })
}

/// H227 mechanism B: close the one-turn plan only when every public identity
/// can be reconstructed exactly. This does not remember mutable policy state.
/// It recognizes that the prior tedashi removed an isolated exit while
/// retaining a named shape, and permits only the current draw to be discarded
/// when H222 would immediately break that exact same shape.
fn early_one_turn_plan_closure_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
    selected: usize,
    baseline: &ActionEvaluation,
) -> usize {
    const MODE: &str = "terminal-return-plan-closure-v10";
    let player = usize::from(observation.player_id);
    let turn = observation.discards[player].len() + 1;
    let previous_discard_tsumogiri = (observation.tsumogiri_flags[player].len()
        == observation.discards[player].len())
    .then(|| observation.tsumogiri_flags[player].last().copied())
    .flatten();
    if !early_h227_plan_context_is_eligible(
        turn,
        observation.melds[player].iter().all(|meld| !meld.opened),
        observation.melds[player].is_empty(),
        has_immediate_threat(observation),
        observation.riichi_declared[player],
        previous_discard_tsumogiri,
        early_h227_observation_is_current_own_draw(observation, player),
    ) {
        return selected;
    }
    if baseline.action.action_type != ActionType::Discard
        || baseline
            .projection
            .is_some_and(terminal_distribution_is_valid)
    {
        return selected;
    }
    let Some(baseline_tile) = baseline.action.tile else {
        return selected;
    };
    let Some(drawn_tile) = observation.drawn_tile else {
        return selected;
    };
    if baseline_tile == drawn_tile {
        return selected;
    }
    let Some(previous_discard) = observation.discards[player].last().copied() else {
        return selected;
    };
    let Ok(previous_discard_tile) = u8::try_from(previous_discard) else {
        return selected;
    };

    let mut current_before_draw = observation.hands[player].clone();
    let Some(drawn_position) = current_before_draw
        .iter()
        .position(|&tile| tile == u32::from(drawn_tile))
    else {
        return selected;
    };
    current_before_draw.remove(drawn_position);
    let mut previous_reconstructed = current_before_draw.clone();
    previous_reconstructed.push(previous_discard);
    if current_before_draw.len() != 13 || previous_reconstructed.len() != 14 {
        return selected;
    }
    let counts_for = |hand: &[u32]| {
        let mut counts = [0u8; 34];
        for &tile in hand {
            let tile_type = usize::try_from(tile / 4).unwrap_or(34);
            if tile_type >= counts.len() {
                return None;
            }
            counts[tile_type] = counts[tile_type].saturating_add(1);
        }
        Some(counts)
    };
    let Some(current_counts) = counts_for(&observation.hands[player]) else {
        return selected;
    };
    let Some(current_before_draw_counts) = counts_for(&current_before_draw) else {
        return selected;
    };
    let Some(previous_reconstructed_counts) = counts_for(&previous_reconstructed) else {
        return selected;
    };
    let previous_exit_type = previous_discard_tile / 4;
    let drawn_exit_type = drawn_tile / 4;
    let baseline_type = baseline_tile / 4;
    let Some(plan) = early_h227_reconstruct_plan(
        &previous_reconstructed_counts,
        &current_before_draw_counts,
        &current_counts,
        previous_exit_type,
        early_shape_candidate_is_red(previous_discard_tile),
        is_dora_type(observation, previous_exit_type),
        is_value_honor_for(observation, player, previous_exit_type),
        drawn_exit_type,
        early_shape_candidate_is_red(drawn_tile),
        is_dora_type(observation, drawn_exit_type),
        is_value_honor_for(observation, player, drawn_exit_type),
        baseline_type,
    ) else {
        return selected;
    };
    let Some((candidate_index, candidate)) =
        evaluations.iter().enumerate().find(|(_, evaluation)| {
            evaluation.action.action_type == ActionType::Discard
                && evaluation.action.tile == Some(drawn_tile)
                && evaluation
                    .projection
                    .is_some_and(terminal_distribution_is_valid)
        })
    else {
        return selected;
    };
    let baseline_local = evaluate_discard(observation, &baseline.action, neutral, decision);
    let candidate_local = evaluate_discard(observation, &candidate.action, neutral, decision);
    let shanten_nonworse = candidate_local.shanten <= baseline_local.shanten;

    let terminal_actions = [&baseline.action, &candidate.action];
    let rollouts_per_half = 80;
    let terminal_tasks = terminal_actions
        .iter()
        .flat_map(|action| {
            [0, rollouts_per_half]
                .into_iter()
                .map(move |sample_offset| (*action, sample_offset))
        })
        .collect::<Vec<_>>();
    let terminal_projections = parallel_map_with_decision(
        &terminal_tasks,
        decision,
        |worker_decision, (action, sample_offset)| {
            full_completion_after_discard_with_commitment_and_sample_offset_and_max_initial_shanten(
                observation,
                action,
                worker_decision,
                true,
                rollouts_per_half,
                InitialTenpaiCommitment::Automatic,
                *sample_offset,
                5,
            )
        },
    );
    let mut evidence = terminal_actions
        .iter()
        .zip(terminal_projections.chunks_exact(2))
        .map(|(action, projections)| {
            early_terminal_return_evidence_from_projections(
                observation,
                decision,
                action,
                [projections[0], projections[1]],
                rollouts_per_half,
            )
        });
    let Some(Some(baseline_evidence)) = evidence.next() else {
        return selected;
    };
    let Some(Some(candidate_evidence)) = evidence.next() else {
        return selected;
    };
    let minimum_return_gain = configured_number(
        EARLY_CENTRAL_DOMAIN_MIN_RETURN_GAIN_ENV,
        150.0,
        0.0,
        2_000.0,
    );
    // The root resolver needs an absolute expected-win-point floor before it
    // starts a new honor-discard plan.  Closure is different: it may compare
    // only the current draw after the previous turn already paid that entry
    // cost. Reapplying the honor floor here double-counts materiality and can
    // force the policy to destroy the exact shape it just preserved. The
    // two independent return gains, +1 point of win probability, split risk,
    // and non-worse shanten gates below remain mandatory.
    let minimum_expected_win_point_gain = 0.0;
    let return_and_risk_supported = early_h227_shape_preservation_candidate_is_supported(
        baseline_evidence,
        candidate_evidence,
        minimum_return_gain,
        minimum_expected_win_point_gain,
    );
    let supported = shanten_nonworse && return_and_risk_supported;
    if configuration_value(EARLY_CENTRAL_DOMAIN_AUDIT_ENV).as_deref() == Some("1") {
        let split_return_gains = std::array::from_fn::<_, 2, _>(|sample| {
            candidate_evidence.match_utilities[sample] - baseline_evidence.match_utilities[sample]
        });
        let split_win_probability_gains = std::array::from_fn::<_, 2, _>(|sample| {
            candidate_evidence.projections[sample].win()
                - baseline_evidence.projections[sample].win()
        });
        let split_deal_in_probability_increases = std::array::from_fn::<_, 2, _>(|sample| {
            candidate_evidence.projections[sample].deal_in
                - baseline_evidence.projections[sample].deal_in
        });
        let split_rank_loss_probability_increases = std::array::from_fn::<_, 2, _>(|sample| {
            candidate_evidence.projections[sample].deal_in_rank_loss
                - baseline_evidence.projections[sample].deal_in_rank_loss
        });
        eprintln!(
            "ORBIT_EARLY_CENTRAL_DOMAIN {}",
            serde_json::json!({
                "schemaVersion": 5,
                "model": MODE,
                "mechanism": "one-turn-plan-closure",
                "compoundCandidate": ["root-established-route", "one-turn-plan-closure"],
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": turn,
                "baselineAction": baseline.action.to_mjai(),
                "selectedAction": supported.then(|| candidate.action.to_mjai()),
                "applied": supported,
                "previousExitType": plan.previous_exit_type,
                "previousExitRole": early_shape_replacement_role(plan.previous_exit_type),
                "previousExitTier": plan.previous_exit_tier,
                "drawnExitType": plan.drawn_exit_type,
                "drawnExitRole": early_shape_replacement_role(plan.drawn_exit_type),
                "drawnExitTier": plan.drawn_exit_tier,
                "retainedShape": {
                    "role": plan.retained_shape.role,
                    "tileTypes": plan.retained_shape.tile_types(),
                },
                "candidateOnlyCurrentDraw": true,
                "tierFallthroughAllowed": false,
                "baselineShantenAuditOnly": baseline_local.shanten,
                "candidateShantenAuditOnly": candidate_local.shanten,
                "shantenNonworse": shanten_nonworse,
                "baselineTerminalHalves": baseline_evidence.projections.map(terminal_risk_audit),
                "candidateTerminalHalves": candidate_evidence.projections.map(terminal_risk_audit),
                "baselineMeanWinProbability": baseline_evidence.mean_win_probability(),
                "candidateMeanWinProbability": candidate_evidence.mean_win_probability(),
                "baselineMeanExpectedWinPoints": baseline_evidence.mean_expected_win_points(),
                "candidateMeanExpectedWinPoints": candidate_evidence.mean_expected_win_points(),
                "minimumExpectedWinPointGain": minimum_expected_win_point_gain,
                "baselineMeanMatchUtility": baseline_evidence.mean_match_utility(),
                "candidateMeanMatchUtility": candidate_evidence.mean_match_utility(),
                "splitReturnGains": split_return_gains,
                "splitWinProbabilityGains": split_win_probability_gains,
                "splitDealInProbabilityIncreases": split_deal_in_probability_increases,
                "splitRankLossProbabilityIncreases": split_rank_loss_probability_increases,
                "sampleRanges": [
                    [0, rollouts_per_half],
                    [rollouts_per_half, rollouts_per_half * 2],
                ],
                "sampleRangeConvention": "start-inclusive-end-exclusive",
                "minimumSplitReturnGain": H227_MINIMUM_SPLIT_RETURN_GAIN,
                "minimumSplitWinProbabilityGain": H227_MINIMUM_SPLIT_WIN_PROBABILITY_GAIN,
                "maximumSplitRiskIncrease": 0.0,
                "minimumMeanReturnGain": minimum_return_gain,
                "returnAndRiskSupported": return_and_risk_supported,
                "rolloutsPerHalf": rollouts_per_half,
                "reason": if supported {
                    "前巡に孤立牌を外して残した同一の完成順子または両面ターツを現行方策が次巡に壊すため、より不可逆性の低い現ツモ切りだけを160回二標本returnで比較して継続"
                } else if !shanten_nonworse {
                    "現ツモ切りが現行打牌よりシャンテンで悪化するため計画継続を棄却"
                } else {
                    "現ツモ切りが二標本return・和了増分・放銃非悪化の全条件を満たさないため計画継続を棄却"
                },
            })
        );
    }
    if supported { candidate_index } else { selected }
}

fn early_central_terminal_return_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
    selected: usize,
    baseline: &ActionEvaluation,
    mode: &str,
) -> usize {
    let player = usize::from(observation.player_id);
    let mut counts = [0u8; 34];
    for &tile in &observation.hands[player] {
        counts[usize::try_from(tile / 4).unwrap_or_default()] =
            counts[usize::try_from(tile / 4).unwrap_or_default()].saturating_add(1);
    }
    let shape_preservation_role = matches!(
        mode,
        "terminal-return-shape-v7"
            | "terminal-return-shape-terminal-v8"
            | "terminal-return-role-frontier-v9"
            | "terminal-return-plan-closure-v10"
    )
    .then(|| {
        baseline.action.tile.and_then(|tile| {
            (!is_red_five(u32::from(tile))
                && !is_dora_type(observation, tile / 4)
                && early_h227_root_shape_preservation_allowed(mode, tile, observation.drawn_tile))
            .then(|| early_singleton_shape_preservation_role(&counts, tile / 4))
            .flatten()
        })
    })
    .flatten();
    // H224 is an overlay on the frozen H222/Level 5 repair, not a replacement
    // for it. Outside the named non-dora singleton shapes, retain the v6
    // product thresholds byte-for-byte. This also keeps red fives, dora, edge
    // shapes, and redundant connectors on the already validated product path.
    let use_shape_preservation_rule = shape_preservation_role.is_some();
    // Check the cheap, public candidate boundary before paying for the
    // otherwise out-of-domain baseline rollout. Most early five-shanten
    // central discards have no eligible honor alternative, so this ordering
    // keeps the product repair dormant and inexpensive in those hands.
    let structural_candidates = evaluations
        .iter()
        .enumerate()
        .filter(|(_, evaluation)| evaluation.action.action_type == ActionType::Discard)
        .filter_map(|(index, evaluation)| {
            let tile = evaluation.action.tile?;
            let tile_type = tile / 4;
            let is_non_value_honor =
                tile_type >= 27 && !is_value_honor_for(observation, player, tile_type);
            let is_isolated_terminal = early_allows_isolated_terminal_replacement(
                mode,
                use_shape_preservation_rule,
                &counts,
                tile_type,
            );
            let is_isolated_simple = early_allows_isolated_simple_replacement(
                mode,
                use_shape_preservation_rule,
                &counts,
                tile_type,
            );
            (counts[usize::from(tile_type)] == 1
                && (is_non_value_honor || is_isolated_terminal || is_isolated_simple)
                && !early_shape_candidate_is_red(tile)
                && !is_dora_type(observation, tile_type))
            .then_some((index, evaluation, tile_type))
        })
        .collect::<Vec<_>>();
    let lowest_present_tier = early_shape_lowest_present_tier(
        mode,
        use_shape_preservation_rule,
        structural_candidates
            .iter()
            .map(|(_, _, tile_type)| *tile_type),
    );
    let structural_candidate_counts_by_tier = std::array::from_fn::<_, 3, _>(|tier| {
        structural_candidates
            .iter()
            .filter(|(_, _, tile_type)| early_shape_exit_tier(*tile_type) == tier as u8)
            .count()
    });
    // H226 never compares rollout values across roles that have different
    // calibration error. If a lower-loss exit is present, only that role tier
    // may compete. Should its projection or evidence be unusable, we abstain
    // to H222 instead of falling through to a more irreversible discard.
    let mut eligible_candidates = structural_candidates
        .into_iter()
        .filter(|(_, _, tile_type)| {
            lowest_present_tier.map_or(true, |tier| early_shape_exit_tier(*tile_type) == tier)
        })
        .filter(|(_, evaluation, _)| {
            // The replacement must remain inside the ordinary product domain
            // so its standard explanation also has a valid distribution.
            evaluation
                .projection
                .is_some_and(terminal_distribution_is_valid)
        })
        .collect::<Vec<_>>();
    if eligible_candidates.is_empty() {
        return selected;
    }
    let configured_rollouts = full_completion_rollout_count(decision).max(32);
    if configured_rollouts >= 160 && eligible_candidates.len() > 1 && !use_shape_preservation_rule {
        // Product Level 5 has already evaluated every in-domain honor at the
        // full 160-sample budget. Use that terminal distribution to shortlist
        // one honor only when its unconditional expected win points have a
        // material lead; close candidates still receive the stricter
        // split-sample comparison. If a shortlist fails either half we retain
        // the original action and never fall through to a shanten-ranked one.
        eligible_candidates.sort_by(|left, right| {
            let left_projection = left
                .1
                .projection
                .expect("eligible early-central candidate has a projection");
            let right_projection = right
                .1
                .projection
                .expect("eligible early-central candidate has a projection");
            let left_utility = unified_match_utility(
                observation,
                &left.1.action,
                decision,
                left_projection,
                false,
            );
            let right_utility = unified_match_utility(
                observation,
                &right.1.action,
                decision,
                right_projection,
                false,
            );
            right_projection
                .expected_win_value
                .total_cmp(&left_projection.expected_win_value)
                .then_with(|| right_utility.total_cmp(&left_utility))
                .then_with(|| left.2.cmp(&right.2))
        });
        let expected_win_point_advantage = (eligible_candidates[0]
            .1
            .projection
            .expect("eligible early-central candidate has a projection")
            .expected_win_value
            - eligible_candidates[1]
                .1
                .projection
                .expect("eligible early-central candidate has a projection")
                .expected_win_value)
            * 100.0;
        if expected_win_point_advantage >= 25.0 {
            eligible_candidates.truncate(1);
        }
    }
    let evaluation_rollouts = if matches!(
        mode,
        "terminal-return-v6"
            | "terminal-return-shape-v7"
            | "terminal-return-shape-terminal-v8"
            | "terminal-return-role-frontier-v9"
            | "terminal-return-plan-closure-v10"
    ) {
        configured_rollouts.max(160)
    } else {
        configured_rollouts
    };
    // The baseline and each honor alternative are independent common-random
    // terminal evaluations. Run those actions through the same bounded worker
    // pool as the ordinary H095 projection stage. This changes no samples or
    // scores; it only removes the serial wait that made the rare repair take
    // roughly three times as long as the original decision.
    let terminal_actions = std::iter::once(&baseline.action)
        .chain(
            eligible_candidates
                .iter()
                .map(|(_, evaluation, _)| &evaluation.action),
        )
        .collect::<Vec<_>>();
    let rollouts_per_half = (evaluation_rollouts / 2).max(16);
    let terminal_tasks = terminal_actions
        .iter()
        .flat_map(|action| {
            [0, rollouts_per_half]
                .into_iter()
                .map(move |sample_offset| (*action, sample_offset))
        })
        .collect::<Vec<_>>();
    let terminal_projections = parallel_map_with_decision(
        &terminal_tasks,
        decision,
        |worker_decision, (action, sample_offset)| {
            full_completion_after_discard_with_commitment_and_sample_offset_and_max_initial_shanten(
                observation,
                action,
                worker_decision,
                true,
                rollouts_per_half,
                InitialTenpaiCommitment::Automatic,
                *sample_offset,
                5,
            )
        },
    );
    let mut terminal_evidence = terminal_actions
        .iter()
        .zip(terminal_projections.chunks_exact(2))
        .map(|(action, projections)| {
            early_terminal_return_evidence_from_projections(
                observation,
                decision,
                action,
                [projections[0], projections[1]],
                rollouts_per_half,
            )
        });
    let Some(Some(baseline_evidence)) = terminal_evidence.next() else {
        return selected;
    };
    let minimum_return_gain = configured_number(
        EARLY_CENTRAL_DOMAIN_MIN_RETURN_GAIN_ENV,
        150.0,
        0.0,
        2_000.0,
    );
    // V2 proved that a positive terminal-return estimate alone was too
    // permissive on the candidate-independent eight-wall screen. V3 added a
    // hard floor to each independent half, but a candidate close to that one
    // boundary could reverse under an otherwise equivalent replay. V4 keeps a
    // material floor in both halves and separately requires the mean of
    // probability multiplied by the actual win-score distribution. V5 keeps
    // the inexpensive 96-rollout screen, but re-evaluates only its rare
    // proposals at the 160-rollout product budget before changing the action.
    // V6 avoids computing the rare proposal twice: after the ordinary cheap
    // root evaluation identifies the domain hole, this resolver goes directly
    // to the product budget. This rejects cheap high-probability routes and
    // prevents a screen-only action from being mistaken for the product
    // decision. V7 keeps the v6 product budget but replaces those absolute
    // win-value floors only for a named load-bearing completed sequence or
    // two-sided taatsu. It still requires positive return in both halves, a
    // material relative win gain, and non-worse deal-in risk. Shanten remains
    // audit-only.
    let require_material_win_ev = matches!(
        mode,
        "terminal-return-v3" | "terminal-return-v4" | "terminal-return-v5" | "terminal-return-v6"
    ) || (matches!(
        mode,
        "terminal-return-shape-v7"
            | "terminal-return-shape-terminal-v8"
            | "terminal-return-role-frontier-v9"
            | "terminal-return-plan-closure-v10"
    ) && !use_shape_preservation_rule);
    let minimum_split_win_ev = if require_material_win_ev {
        configured_number(
            EARLY_CENTRAL_DOMAIN_MIN_SPLIT_WIN_EV_ENV,
            if matches!(
                mode,
                "terminal-return-v4"
                    | "terminal-return-v5"
                    | "terminal-return-v6"
                    | "terminal-return-shape-v7"
                    | "terminal-return-shape-terminal-v8"
                    | "terminal-return-role-frontier-v9"
                    | "terminal-return-plan-closure-v10"
            ) {
                150.0
            } else {
                200.0
            },
            0.0,
            2_000.0,
        )
    } else {
        0.0
    };
    let minimum_mean_win_ev = if matches!(
        mode,
        "terminal-return-v4" | "terminal-return-v5" | "terminal-return-v6"
    ) || (matches!(
        mode,
        "terminal-return-shape-v7"
            | "terminal-return-shape-terminal-v8"
            | "terminal-return-role-frontier-v9"
            | "terminal-return-plan-closure-v10"
    ) && !use_shape_preservation_rule)
    {
        configured_number(
            EARLY_CENTRAL_DOMAIN_MIN_MEAN_WIN_EV_ENV,
            250.0,
            0.0,
            2_000.0,
        )
    } else {
        0.0
    };
    let primary_candidate_rows = eligible_candidates
        .into_iter()
        .zip(terminal_evidence)
        .filter_map(|((index, evaluation, tile_type), evidence)| {
            Some((index, evaluation, tile_type, evidence?))
        })
        .collect::<Vec<_>>();
    let needs_product_budget_confirmation =
        mode == "terminal-return-v5" && baseline_evidence.rollouts_per_half * 2 < 160;
    let evidence_is_supported = |tile_type, baseline_evidence, candidate_evidence| {
        if use_shape_preservation_rule {
            let minimum_expected_win_point_gain =
                early_shape_minimum_expected_win_point_gain(mode, tile_type);
            if mode == "terminal-return-plan-closure-v10" {
                early_h227_shape_preservation_candidate_is_supported(
                    baseline_evidence,
                    candidate_evidence,
                    minimum_return_gain,
                    minimum_expected_win_point_gain,
                )
            } else if minimum_expected_win_point_gain == 100.0 {
                early_terminal_shape_preservation_candidate_is_supported(
                    baseline_evidence,
                    candidate_evidence,
                    minimum_return_gain,
                )
            } else {
                early_terminal_shape_preservation_candidate_is_supported_with_expected_win_gain(
                    baseline_evidence,
                    candidate_evidence,
                    minimum_return_gain,
                    minimum_expected_win_point_gain,
                )
            }
        } else {
            early_terminal_return_candidate_is_supported(
                baseline_evidence,
                candidate_evidence,
                minimum_return_gain,
                minimum_split_win_ev,
                minimum_mean_win_ev,
            )
        }
    };
    let has_primary_proposal = primary_candidate_rows
        .iter()
        .any(|(_, _, tile_type, evidence)| {
            evidence_is_supported(*tile_type, baseline_evidence, *evidence)
        });
    let baseline_confirmation = (needs_product_budget_confirmation && has_primary_proposal)
        .then(|| {
            early_terminal_return_evidence_with_rollouts(
                observation,
                decision,
                &baseline.action,
                160,
            )
        })
        .flatten();
    let candidate_rows = primary_candidate_rows
        .into_iter()
        .map(|(index, evaluation, tile_type, primary)| {
            let primary_supported = evidence_is_supported(tile_type, baseline_evidence, primary);
            let confirmation = (primary_supported && baseline_confirmation.is_some())
                .then(|| {
                    early_terminal_return_evidence_with_rollouts(
                        observation,
                        decision,
                        &evaluation.action,
                        160,
                    )
                })
                .flatten();
            (index, evaluation, tile_type, primary, confirmation)
        })
        .collect::<Vec<_>>();
    let candidate_is_supported =
        |tile_type: u8,
         primary: EarlyTerminalReturnEvidence,
         confirmation: Option<EarlyTerminalReturnEvidence>| {
            let primary_supported = evidence_is_supported(tile_type, baseline_evidence, primary);
            primary_supported
                && (!needs_product_budget_confirmation
                    || baseline_confirmation.zip(confirmation).is_some_and(
                        |(confirmed_baseline, confirmed_candidate)| {
                            evidence_is_supported(
                                tile_type,
                                confirmed_baseline,
                                confirmed_candidate,
                            )
                        },
                    ))
        };
    let effective_baseline = baseline_confirmation.unwrap_or(baseline_evidence);
    let candidate = candidate_rows
        .iter()
        .filter(|(_, _, tile_type, primary, confirmation)| {
            candidate_is_supported(*tile_type, *primary, *confirmation)
        })
        .max_by(|left, right| {
            let left_evidence = left.4.unwrap_or(left.3);
            let right_evidence = right.4.unwrap_or(right.3);
            let left_gains = std::array::from_fn::<_, 2, _>(|sample| {
                left_evidence.match_utilities[sample] - effective_baseline.match_utilities[sample]
            });
            let right_gains = std::array::from_fn::<_, 2, _>(|sample| {
                right_evidence.match_utilities[sample] - effective_baseline.match_utilities[sample]
            });
            left_gains
                .into_iter()
                .fold(f64::INFINITY, f64::min)
                .total_cmp(&right_gains.into_iter().fold(f64::INFINITY, f64::min))
                .then_with(|| {
                    left_evidence
                        .mean_match_utility()
                        .total_cmp(&right_evidence.mean_match_utility())
                })
                .then_with(|| {
                    left_evidence
                        .mean_expected_win_points()
                        .total_cmp(&right_evidence.mean_expected_win_points())
                })
                .then_with(|| right.2.cmp(&left.2))
        });
    if configuration_value(EARLY_CENTRAL_DOMAIN_AUDIT_ENV).as_deref() == Some("1") {
        let baseline_local = evaluate_discard(observation, &baseline.action, neutral, decision);
        let comparisons = candidate_rows
            .iter()
            .map(|(_, evaluation, tile_type, primary, confirmation)| {
                let local = evaluate_discard(observation, &evaluation.action, neutral, decision);
                let evidence = confirmation.unwrap_or(*primary);
                let return_gains = std::array::from_fn::<_, 2, _>(|sample| {
                    evidence.match_utilities[sample] - effective_baseline.match_utilities[sample]
                });
                let split_win_probability_gains = std::array::from_fn::<_, 2, _>(|sample| {
                    evidence.projections[sample].win()
                        - effective_baseline.projections[sample].win()
                });
                let split_deal_in_probability_increases =
                    std::array::from_fn::<_, 2, _>(|sample| {
                        evidence.projections[sample].deal_in
                            - effective_baseline.projections[sample].deal_in
                    });
                let split_rank_loss_probability_increases =
                    std::array::from_fn::<_, 2, _>(|sample| {
                        evidence.projections[sample].deal_in_rank_loss
                            - effective_baseline.projections[sample].deal_in_rank_loss
                    });
                serde_json::json!({
                    "action": evaluation.action.to_mjai(),
                    "replacementRole": early_shape_replacement_role(*tile_type),
                    "replacementTier": early_shape_exit_tier(*tile_type),
                    "minimumExpectedWinPointGain": early_shape_minimum_expected_win_point_gain(mode, *tile_type),
                    "shantenAuditOnly": local.shanten,
                    "terminalHalves": evidence.projections.map(terminal_risk_audit),
                    "screenTerminalHalves": confirmation.map(|_| primary.projections.map(terminal_risk_audit)),
                    "meanWinProbability": evidence.mean_win_probability(),
                    "meanDealInProbability": evidence.mean_deal_in_probability(),
                    "meanDealInRankLossProbability": evidence.mean_deal_in_rank_loss_probability(),
                    "meanConditionalWinPoints": evidence.mean_conditional_win_points(),
                    "meanExpectedWinPoints": evidence.mean_expected_win_points(),
                    "minimumSplitExpectedWinPoints": evidence.minimum_split_expected_win_points(),
                    "meanMatchUtility": evidence.mean_match_utility(),
                    "splitReturnGains": return_gains,
                    "splitWinProbabilityGains": (mode == "terminal-return-plan-closure-v10").then_some(split_win_probability_gains),
                    "splitDealInProbabilityIncreases": (mode == "terminal-return-plan-closure-v10").then_some(split_deal_in_probability_increases),
                    "splitRankLossProbabilityIncreases": (mode == "terminal-return-plan-closure-v10").then_some(split_rank_loss_probability_increases),
                    "sampleRanges": (mode == "terminal-return-plan-closure-v10").then_some([
                        [0, evidence.rollouts_per_half],
                        [evidence.rollouts_per_half, evidence.rollouts_per_half * 2],
                    ]),
                    "screenSupported": evidence_is_supported(*tile_type, baseline_evidence, *primary),
                    "productBudgetConfirmed": confirmation.is_some(),
                    "supported": candidate_is_supported(*tile_type, *primary, *confirmation),
                })
            })
            .collect::<Vec<_>>();
        eprintln!(
            "ORBIT_EARLY_CENTRAL_DOMAIN {}",
            serde_json::json!({
                "schemaVersion": if mode == "terminal-return-plan-closure-v10" { 4 } else { 3 },
                "model": mode,
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[player].len() + 1,
                "baselineAction": baseline.action.to_mjai(),
                "selectedAction": candidate.map(|(_, evaluation, _, _, _)| evaluation.action.to_mjai()),
                "applied": candidate.is_some(),
                "baselineShantenAuditOnly": baseline_local.shanten,
                "baselineTerminalHalves": effective_baseline.projections.map(terminal_risk_audit),
                "baselineScreenTerminalHalves": baseline_confirmation.map(|_| baseline_evidence.projections.map(terminal_risk_audit)),
                "baselineMeanWinProbability": effective_baseline.mean_win_probability(),
                "baselineMeanDealInProbability": effective_baseline.mean_deal_in_probability(),
                "baselineMeanDealInRankLossProbability": effective_baseline.mean_deal_in_rank_loss_probability(),
                "baselineMeanConditionalWinPoints": effective_baseline.mean_conditional_win_points(),
                "baselineMeanExpectedWinPoints": effective_baseline.mean_expected_win_points(),
                "baselineMeanMatchUtility": effective_baseline.mean_match_utility(),
                "candidateComparisons": comparisons,
                "structuralCandidateCountsByTier": structural_candidate_counts_by_tier,
                "activeTierValidCandidateCount": candidate_rows.len(),
                "minimumMeanReturnGain": minimum_return_gain,
                "minimumSplitExpectedWinPoints": minimum_split_win_ev,
                "minimumMeanExpectedWinPoints": minimum_mean_win_ev,
                "shapePreservationRole": shape_preservation_role,
                "lowestPresentReplacementTier": lowest_present_tier,
                "mechanism": if mode == "terminal-return-plan-closure-v10" { "root-established-route" } else { "root-shape-preservation" },
                "compoundCandidate": (mode == "terminal-return-plan-closure-v10").then_some(["root-established-route", "one-turn-plan-closure"]),
                "rootBaselineIsCurrentDraw": (mode == "terminal-return-plan-closure-v10").then_some(baseline.action.tile == observation.drawn_tile),
                "rootEstablishedRouteGuardPassed": (mode == "terminal-return-plan-closure-v10").then_some(early_h227_root_shape_preservation_allowed(mode, baseline.action.tile.unwrap_or(255), observation.drawn_tile)),
                "tierFallthroughAllowed": !(matches!(mode, "terminal-return-role-frontier-v9" | "terminal-return-plan-closure-v10") && use_shape_preservation_rule),
                "shapeMinimumWinProbabilityGain": use_shape_preservation_rule.then_some(0.01),
                "shapeMinimumSplitReturnGain": (mode == "terminal-return-plan-closure-v10" && use_shape_preservation_rule).then_some(H227_MINIMUM_SPLIT_RETURN_GAIN),
                "shapeMinimumSplitWinProbabilityGain": (mode == "terminal-return-plan-closure-v10" && use_shape_preservation_rule).then_some(H227_MINIMUM_SPLIT_WIN_PROBABILITY_GAIN),
                "shapeMinimumMeanExpectedWinPointGain": use_shape_preservation_rule.then_some(100.0),
                "shapeNeutralNumberedMinimumMeanExpectedWinPointGain": (use_shape_preservation_rule && matches!(mode, "terminal-return-role-frontier-v9" | "terminal-return-plan-closure-v10")).then_some(0.0),
                "shapeMaximumSplitRiskIncrease": use_shape_preservation_rule.then_some(if mode == "terminal-return-plan-closure-v10" { 0.0 } else { 0.001 }),
                "sampleRanges": (mode == "terminal-return-plan-closure-v10").then_some([
                    [0, effective_baseline.rollouts_per_half],
                    [effective_baseline.rollouts_per_half, effective_baseline.rollouts_per_half * 2],
                ]),
                "sampleRangeConvention": (mode == "terminal-return-plan-closure-v10").then_some("start-inclusive-end-exclusive"),
                "screenRolloutsPerHalf": baseline_evidence.rollouts_per_half,
                "rolloutsPerHalf": effective_baseline.rollouts_per_half,
                "adaptiveProductBudgetConfirmation": needs_product_budget_confirmation && has_primary_proposal,
                "configuredRollouts": configured_rollouts,
                "directProductBudgetEscalation": matches!(mode, "terminal-return-v6" | "terminal-return-shape-v7" | "terminal-return-shape-terminal-v8" | "terminal-return-role-frontier-v9" | "terminal-return-plan-closure-v10") && configured_rollouts < 160,
                "reason": if use_shape_preservation_rule && mode == "terminal-return-plan-closure-v10" {
                    "現ツモ牌ではない中央牌が既存の完成順子または両面ターツを壊す場合だけ、形を壊さない最小損失層を二標本return・相対和了増分・放銃非悪化で比較"
                } else if use_shape_preservation_rule && mode == "terminal-return-role-frontier-v9" {
                    "序盤に完成順子または両面ターツを壊す中央牌切りだけを対象に、形を壊さない候補を役割別に列挙し、最小損失層だけを二標本の半荘return・相対和了増分・放銃非悪化で比較"
                } else if use_shape_preservation_rule && mode == "terminal-return-shape-terminal-v8" {
                    "序盤に完成順子または両面ターツを壊す中央牌切りだけを対象に、二標本の半荘return、相対和了増分、実得点増分、放銃非悪化が一致した孤立非役牌または孤立端牌へ置換"
                } else if use_shape_preservation_rule {
                    "序盤に完成順子または両面ターツを壊す中央牌切りだけを対象に、二標本の半荘return、相対和了増分、実得点増分、放銃非悪化が一致した孤立非役牌へ置換"
                } else if matches!(mode, "terminal-return-shape-v7" | "terminal-return-shape-terminal-v8" | "terminal-return-role-frontier-v9" | "terminal-return-plan-closure-v10") {
                    "H222の160回・二標本・絶対和了価値ゲートを維持し、形状例外を適用しない"
                } else if mode == "terminal-return-v6" {
                    "無効な終局値を使わず、稀な対象局面だけ直接160回へ昇格し、和了確率・実得点分布・放銃・他家和了・流局・順位を二標本終局returnで比較"
                } else {
                    "無効な終局値を使わず、和了確率・和了点分布・放銃・他家和了・流局・順位を二標本終局returnで比較し、96回screenの候補だけ160回で確認"
                },
            })
        );
    }
    let Some((replacement, _, _, _, _)) = candidate.copied() else {
        return selected;
    };
    if replacement == selected {
        return selected;
    }
    replacement
}

fn early_terminal_return_candidate_is_supported(
    baseline: EarlyTerminalReturnEvidence,
    candidate: EarlyTerminalReturnEvidence,
    minimum_mean_gain: f64,
    minimum_split_win_ev: f64,
    minimum_mean_win_ev: f64,
) -> bool {
    let gains = std::array::from_fn::<_, 2, _>(|sample| {
        candidate.match_utilities[sample] - baseline.match_utilities[sample]
    });
    gains
        .into_iter()
        .all(|gain| gain.is_finite() && gain >= 0.0)
        && candidate.mean_match_utility() - baseline.mean_match_utility() + 1.0e-9
            >= minimum_mean_gain
        && candidate.minimum_split_expected_win_points() + 1.0e-9 >= minimum_split_win_ev
        && candidate.mean_expected_win_points() + 1.0e-9 >= minimum_mean_win_ev
}

fn early_terminal_shape_preservation_candidate_is_supported(
    baseline: EarlyTerminalReturnEvidence,
    candidate: EarlyTerminalReturnEvidence,
    minimum_mean_gain: f64,
) -> bool {
    early_terminal_shape_preservation_candidate_is_supported_with_expected_win_gain(
        baseline,
        candidate,
        minimum_mean_gain,
        100.0,
    )
}

fn early_shape_replacement_role(tile_type: u8) -> &'static str {
    if tile_type >= 27 {
        "non-value-honor"
    } else if matches!(tile_type % 9, 0 | 8) {
        "isolated-terminal"
    } else {
        "isolated-simple"
    }
}

fn early_shape_exit_tier(tile_type: u8) -> u8 {
    if tile_type >= 27 {
        0
    } else if matches!(tile_type % 9, 0 | 8) {
        1
    } else {
        2
    }
}

fn early_shape_lowest_present_tier(
    mode: &str,
    use_shape_preservation_rule: bool,
    tile_types: impl Iterator<Item = u8>,
) -> Option<u8> {
    (matches!(
        mode,
        "terminal-return-role-frontier-v9" | "terminal-return-plan-closure-v10"
    ) && use_shape_preservation_rule)
        .then(|| tile_types.map(early_shape_exit_tier).min())
        .flatten()
}

fn early_shape_candidate_is_red(tile: u8) -> bool {
    is_red_five(u32::from(tile))
}

fn early_shape_minimum_expected_win_point_gain(mode: &str, tile_type: u8) -> f64 {
    // H224's honor-only path keeps its already validated +100 point materiality
    // floor. H226 treats a completely disconnected numbered tile as a latent
    // sequence option, so a non-worse expected-win value is sufficient once
    // both independent return halves, win probability, and risk agree. This
    // removes the 98.77-vs-100 discontinuity without loosening the honor path.
    if matches!(
        mode,
        "terminal-return-role-frontier-v9" | "terminal-return-plan-closure-v10"
    ) && tile_type < 27
    {
        0.0
    } else {
        100.0
    }
}

fn early_terminal_shape_preservation_candidate_is_supported_with_expected_win_gain(
    baseline: EarlyTerminalReturnEvidence,
    candidate: EarlyTerminalReturnEvidence,
    minimum_mean_gain: f64,
    minimum_mean_expected_win_point_gain: f64,
) -> bool {
    const MINIMUM_WIN_PROBABILITY_GAIN: f64 = 0.01;
    const MAXIMUM_SPLIT_RISK_INCREASE: f64 = 0.001;

    early_terminal_return_candidate_is_supported(baseline, candidate, minimum_mean_gain, 0.0, 0.0)
        && candidate.mean_win_probability() + 1.0e-9
            >= baseline.mean_win_probability() + MINIMUM_WIN_PROBABILITY_GAIN
        && candidate.mean_expected_win_points() + 1.0e-9
            >= baseline.mean_expected_win_points() + minimum_mean_expected_win_point_gain
        && candidate
            .projections
            .into_iter()
            .zip(baseline.projections)
            .all(|(candidate_projection, baseline_projection)| {
                candidate_projection.deal_in
                    <= baseline_projection.deal_in + MAXIMUM_SPLIT_RISK_INCREASE
                    && candidate_projection.deal_in_rank_loss
                        <= baseline_projection.deal_in_rank_loss + MAXIMUM_SPLIT_RISK_INCREASE
            })
}

/// H227 accepts a shape-preserving deviation only when every disjoint half is
/// independently material.  Earlier shape candidates intentionally retain
/// their validated mean-gain/tolerated-risk gate; this stricter rule belongs
/// only to the compound H227 root/closure policy.
fn early_h227_shape_preservation_candidate_is_supported(
    baseline: EarlyTerminalReturnEvidence,
    candidate: EarlyTerminalReturnEvidence,
    minimum_mean_gain: f64,
    minimum_mean_expected_win_point_gain: f64,
) -> bool {
    const NUMERICAL_TOLERANCE: f64 = 1.0e-9;

    early_terminal_return_candidate_is_supported(baseline, candidate, minimum_mean_gain, 0.0, 0.0)
        && candidate.mean_expected_win_points() + NUMERICAL_TOLERANCE
            >= baseline.mean_expected_win_points() + minimum_mean_expected_win_point_gain
        && (0..2).all(|sample| {
            candidate.match_utilities[sample] - baseline.match_utilities[sample]
                + NUMERICAL_TOLERANCE
                >= H227_MINIMUM_SPLIT_RETURN_GAIN
                && candidate.projections[sample].win() + NUMERICAL_TOLERANCE
                    >= baseline.projections[sample].win() + H227_MINIMUM_SPLIT_WIN_PROBABILITY_GAIN
                && candidate.projections[sample].deal_in
                    <= baseline.projections[sample].deal_in + NUMERICAL_TOLERANCE
                && candidate.projections[sample].deal_in_rank_loss
                    <= baseline.projections[sample].deal_in_rank_loss + NUMERICAL_TOLERANCE
        })
}

fn early_central_domain_candidate_is_supported(
    baseline_local: DiscardEvaluation,
    candidate_local: DiscardEvaluation,
    baseline_projection: Option<FullCompletionProjection>,
    candidate_projection: Option<FullCompletionProjection>,
) -> bool {
    !baseline_projection.is_some_and(terminal_distribution_is_valid)
        && candidate_projection.is_some_and(terminal_distribution_is_valid)
        && candidate_local.shanten < baseline_local.shanten
        && candidate_local.utility >= baseline_local.utility + 10.0
}

/// Issue #98: on a player's first discard after an opponent riichi, a
/// distant/weak hand must not treat a suji or dora push as the default
/// continuation while an actually legal common genbutsu is available. The
/// ordinary terminal model resumes Orbit's attacking continuation after
/// either discard, so it cannot represent the separate plan "fold from here
/// and keep choosing safe tiles". A call can cancel ippatsu before this first
/// discard, therefore the scope is reconstructed from public events rather
/// than inferred from the surviving ippatsu flag.
///
/// This validation-only resolver is deliberately not a blanket betaori rule.
/// Tenpai, a supported one-shanten hand, a valuable live route, and a late
/// placement requirement all retain the push. It intervenes only when the
/// selected route has little estimated chance to win and a tile that is
/// genbutsu against every live ippatsu target is materially safer in the
/// aggregate threat model. This keeps an open-hand threat from being ignored
/// merely because the candidate is safe against the riichi player.
fn first_riichi_response_fold_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(FIRST_RIICHI_RESPONSE_FOLD_ENV).as_deref()
        != Some("safe-first-evidence-v1")
    {
        return selected;
    }
    let player = usize::from(observation.player_id);
    if observation.riichi_declared[player] {
        return selected;
    }
    let riichi_targets = (0..4)
        .filter(|&target| target != player && observation.riichi_declared[target])
        .collect::<Vec<_>>();
    if riichi_targets.is_empty() || !is_first_discard_after_latest_opponent_riichi(observation) {
        return selected;
    }
    let Some(blueprint) = evaluations.get(selected) else {
        return selected;
    };
    let Some(blueprint_tile) = blueprint.action.tile else {
        return selected;
    };
    if blueprint.action.action_type != ActionType::Discard {
        return selected;
    }
    let blueprint_projection = blueprint
        .projection
        .filter(|projection| terminal_distribution_is_valid(*projection));
    let blueprint_local = evaluate_discard(observation, &blueprint.action, neutral, decision);
    let strategy = strategic_policy(&decision.public.match_context);
    if first_riichi_response_push_is_supported(
        blueprint_local.shanten,
        blueprint_projection,
        strategy,
    ) {
        return selected;
    }

    let blueprint_risk = discard_risk_cost(observation, blueprint_tile, decision);
    let safe = evaluations
        .iter()
        .enumerate()
        .filter(|(_, evaluation)| evaluation.action.action_type == ActionType::Discard)
        .filter_map(|(index, evaluation)| {
            let tile = evaluation.action.tile?;
            let tile_type = tile / 4;
            let common_genbutsu = riichi_targets.iter().all(|&target| {
                super::genbutsu_types_against(observation, target)[usize::from(tile_type)]
            });
            if !common_genbutsu {
                return None;
            }
            let local = evaluate_discard(observation, &evaluation.action, neutral, decision);
            let risk = discard_risk_cost(observation, tile, decision);
            Some((index, risk, local, evaluation))
        })
        .min_by(|left, right| {
            left.1
                .total_cmp(&right.1)
                .then_with(|| left.2.shanten.cmp(&right.2.shanten))
                .then_with(|| right.2.ukeire.cmp(&left.2.ukeire))
                .then_with(|| {
                    right
                        .3
                        .base_match_utility
                        .total_cmp(&left.3.base_match_utility)
                })
                .then_with(|| right.2.utility.total_cmp(&left.2.utility))
        });
    let Some((replacement, safe_risk, safe_local, safe_evaluation)) = safe else {
        return selected;
    };
    if replacement == selected || blueprint_risk < safe_risk + 10.0 {
        return selected;
    }
    if configuration_value(FIRST_RIICHI_RESPONSE_FOLD_AUDIT_ENV).as_deref() == Some("1") {
        eprintln!(
            "ORBIT_FIRST_RIICHI_RESPONSE_FOLD {}",
            serde_json::json!({
                "schemaVersion": 1,
                "model": "safe-first-evidence-v1",
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[player].len() + 1,
                "riichiTargets": riichi_targets,
                "baselineAction": blueprint.action.to_mjai(),
                "selectedAction": safe_evaluation.action.to_mjai(),
                "baselineShanten": blueprint_local.shanten,
                "selectedShanten": safe_local.shanten,
                "baselineTerminalDistributionValid": blueprint_projection.is_some(),
                "baselineWinProbability": blueprint_projection.map(FullCompletionProjection::win),
                "baselineConditionalPoints": blueprint_projection
                    .map(|projection| projection.conditional_win_value * 100.0),
                "baselineImmediateRisk": blueprint_risk,
                "selectedImmediateRisk": safe_risk,
                "reason": "リーチ後初打・勝ち筋薄・全リーチ者に現物かつ総合危険度を10以上低減",
            })
        );
    }
    replacement
}

fn is_first_discard_after_latest_opponent_riichi(observation: &Observation) -> bool {
    let player = u64::from(observation.player_id);
    let mut pending = false;
    for raw in observation.new_events() {
        let Ok(event) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        let kind = event.get("type").and_then(serde_json::Value::as_str);
        let actor = event.get("actor").and_then(serde_json::Value::as_u64);
        match kind {
            Some("start_kyoku") => pending = false,
            Some("reach_accepted") if actor.is_some_and(|value| value != player) => {
                pending = true;
            }
            Some("dahai") if actor == Some(player) && pending => pending = false,
            _ => {}
        }
    }
    pending
}

fn first_riichi_response_push_is_supported(
    shanten: i32,
    projection: Option<FullCompletionProjection>,
    strategy: StrategicPolicy,
) -> bool {
    if shanten <= 0 {
        return true;
    }
    let Some(projection) = projection else {
        // An out-of-domain terminal distribution is not positive evidence for
        // pushing. This is the concrete Issue #98 failure at shanten five:
        // the neutral/default projection otherwise outranks a modeled fold.
        return false;
    };
    let placement_requires_push = strategy.phase_strength >= 0.75
        && matches!(
            strategy.objective,
            StrategicObjective::BuildRequiredValue | StrategicObjective::RecoverRawScore
        )
        && projection.win() >= 0.03;
    projection.win() >= 0.08
        || (projection.win() >= 0.04 && projection.conditional_win_value * 100.0 >= 5_200.0)
        || placement_requires_push
}

/// H193 imports decision-point-guided safe policy improvement and nested
/// resolving from other imperfect-information games. The frozen Level 5/H192
/// blueprint remains authoritative everywhere except one dense, explainable
/// public class: a pass against a value-honor pon that already has a legal
/// post-call discard and a normalized terminal forecast. The deviation must be
/// supported on the primary rollout sample and a disjoint secondary sample.
/// Mortal actions and Q values are not available to this runtime resolver.
fn value_honor_call_decision_point_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    let (maximum_policy_regret, maximum_total_regret, policy_version) =
        match configuration_value(VALUE_HONOR_CALL_RESOLVER_ENV).as_deref() {
            Some("decision-point-v1") => (800.0, 400.0, "decision-point-v1"),
            // The shared primary return and the disjoint secondary sample
            // already price the open-call continuation. V2 keeps a bounded
            // trust region without letting the blueprint's generic structural
            // call allowance act as a second all-or-nothing veto.
            Some("decision-point-v2") => (2_500.0, 2_500.0, "decision-point-v2"),
            _ => return selected,
        };
    let Some(blueprint) = evaluations.get(selected) else {
        return selected;
    };
    let Some(blueprint_projection) = blueprint.projection else {
        return selected;
    };
    if blueprint.action.action_type != ActionType::Pass
        || has_immediate_threat(observation)
        || observation.tiles_remaining < 24
        || (blueprint_projection.terminal_total() - 1.0).abs() > 1.0e-6
    {
        return selected;
    }

    let player = usize::from(observation.player_id);
    // H193 is intentionally a single-deviation resolver.  Once the hand is
    // already open, another call would compound an earlier irreversible
    // choice and no longer belongs to the audited "closed value-honor" class.
    if observation.melds[player].iter().any(|meld| meld.opened) {
        return selected;
    }
    let audit_enabled =
        configuration_value(VALUE_HONOR_CALL_RESOLVER_AUDIT_ENV).as_deref() == Some("1");
    let mut candidates = Vec::new();
    for (index, candidate) in evaluations.iter().enumerate() {
        let Some(projection) = candidate.projection else {
            continue;
        };
        let Some(called_type) = candidate.action.tile.map(|tile| tile / 4) else {
            continue;
        };
        if candidate.action.action_type != ActionType::Pon
            || !candidate.eligible_for_selection
            || candidate.macro_discard.is_none()
            || called_type < 27
            || !is_value_honor_for(observation, player, called_type)
            || call_yaku_path_penalty(observation, &candidate.action) > 1.0e-9
            || (projection.terminal_total() - 1.0).abs() > 1.0e-6
        {
            continue;
        }
        let win_gain = projection.win() - blueprint_projection.win();
        let deal_in_increase = projection.deal_in - blueprint_projection.deal_in;
        let rank_loss_increase =
            projection.deal_in_rank_loss - blueprint_projection.deal_in_rank_loss;
        let policy_regret = blueprint.policy_utility - candidate.policy_utility;
        let total_regret = blueprint.total_utility - candidate.total_utility;
        let supported = value_honor_call_primary_supported(
            candidate.base_match_utility,
            win_gain,
            deal_in_increase,
            rank_loss_increase,
            policy_regret,
            total_regret,
            candidate.rollouts,
            maximum_policy_regret,
            maximum_total_regret,
        );
        if audit_enabled {
            eprintln!(
                "ORBIT_VALUE_HONOR_CALL_PRIMARY {}",
                serde_json::json!({
                    "schemaVersion": 1,
                    "decisionPointClass": "closed-value-honor-pon-no-immediate-threat-v1",
                    "policyVersion": policy_version,
                    "seat": observation.player_id,
                    "turn": observation.discards[player].len(),
                    "tilesRemaining": observation.tiles_remaining,
                    "action": candidate.action.to_mjai(),
                    "postCallDiscard": candidate.macro_discard.map(tid_to_mjai),
                    "baseMatchGain": candidate.base_match_utility,
                    "winGain": win_gain,
                    "dealInIncrease": deal_in_increase,
                    "rankLossIncrease": rank_loss_increase,
                    "policyRegretPoints": policy_regret,
                    "totalRegretPoints": total_regret,
                    "rollouts": candidate.rollouts,
                    "passesBaseMatchGain": candidate.base_match_utility >= 250.0,
                    "passesWinGain": win_gain >= 0.10,
                    "passesDealIn": deal_in_increase <= 0.005,
                    "passesRankLoss": rank_loss_increase <= 0.005,
                    "passesPolicyRegret": policy_regret <= maximum_policy_regret,
                    "passesTotalRegret": total_regret <= maximum_total_regret,
                    "maximumPolicyRegretPoints": maximum_policy_regret,
                    "maximumTotalRegretPoints": maximum_total_regret,
                    "passesRollouts": candidate.rollouts >= 96,
                    "primarySupported": supported,
                })
            );
        }
        if supported {
            candidates.push(index);
        }
    }
    candidates.sort_by(|left, right| {
        evaluations[*right]
            .base_match_utility
            .total_cmp(&evaluations[*left].base_match_utility)
    });

    for candidate_index in candidates {
        let candidate = &evaluations[candidate_index];
        let Some(projected) = observation_after_open_call(observation, &candidate.action) else {
            continue;
        };
        let Some(discard_tile) = candidate.macro_discard else {
            continue;
        };
        let discard = Action::new(
            ActionType::Discard,
            Some(discard_tile),
            Vec::new(),
            Some(observation.player_id),
        );
        const SECONDARY_ROLLOUTS: usize = 48;
        let sample_offset = candidate.rollouts.max(SECONDARY_ROLLOUTS);
        let split_call = full_completion_after_discard_with_commitment_and_sample_offset(
            &projected,
            &discard,
            decision,
            true,
            SECONDARY_ROLLOUTS,
            InitialTenpaiCommitment::Automatic,
            sample_offset,
        );
        let split_pass = full_completion_after_pass_with_sample_offset(
            observation,
            decision,
            SECONDARY_ROLLOUTS,
            sample_offset,
        );
        let split_base_gain =
            unified_match_utility(&projected, &discard, decision, split_call, false)
                - unified_match_utility(observation, &discard, decision, split_pass, false);
        let split_win_gain = split_call.win() - split_pass.win();
        let split_deal_in_increase = split_call.deal_in - split_pass.deal_in;
        let split_rank_loss_increase = split_call.deal_in_rank_loss - split_pass.deal_in_rank_loss;
        let split_supported = value_honor_call_secondary_supported(
            split_base_gain,
            split_win_gain,
            split_deal_in_increase,
            split_rank_loss_increase,
        );

        if audit_enabled {
            let projection = candidate
                .projection
                .expect("value-honor decision point has a terminal projection");
            eprintln!(
                "ORBIT_VALUE_HONOR_CALL_DECISION_POINT {}",
                serde_json::json!({
                    "schemaVersion": 1,
                    "decisionPointClass": "closed-value-honor-pon-no-immediate-threat-v1",
                    "policyVersion": policy_version,
                    "seat": observation.player_id,
                    "turn": observation.discards[player].len(),
                    "tilesRemaining": observation.tiles_remaining,
                    "blueprintAction": blueprint.action.to_mjai(),
                    "resolvedAction": candidate.action.to_mjai(),
                    "postCallDiscard": tid_to_mjai(discard_tile),
                    "primaryBaseMatchGain": candidate.base_match_utility,
                    "primaryWinGain": projection.win() - blueprint_projection.win(),
                    "primaryDealInIncrease": projection.deal_in - blueprint_projection.deal_in,
                    "primaryRankLossIncrease": projection.deal_in_rank_loss - blueprint_projection.deal_in_rank_loss,
                    "primaryPolicyRegretPoints": blueprint.policy_utility - candidate.policy_utility,
                    "primaryTotalRegretPoints": blueprint.total_utility - candidate.total_utility,
                    "primaryRollouts": candidate.rollouts,
                    "secondaryBaseMatchGain": split_base_gain,
                    "secondaryWinGain": split_win_gain,
                    "secondaryDealInIncrease": split_deal_in_increase,
                    "secondaryRankLossIncrease": split_rank_loss_increase,
                    "secondaryRollouts": SECONDARY_ROLLOUTS,
                    "secondarySampleOffset": sample_offset,
                    "selected": split_supported,
                    "reason": if split_supported {
                        "value-honor-option-supported-by-primary-and-disjoint-secondary-return"
                    } else {
                        "secondary-return-did-not-confirm-value-honor-option"
                    },
                })
            );
        }
        if split_supported {
            return candidate_index;
        }
    }
    selected
}

fn value_honor_call_primary_supported(
    base_match_gain: f64,
    win_gain: f64,
    deal_in_increase: f64,
    rank_loss_increase: f64,
    policy_regret: f64,
    total_regret: f64,
    rollouts: usize,
    maximum_policy_regret: f64,
    maximum_total_regret: f64,
) -> bool {
    rollouts >= 96
        && base_match_gain >= 250.0
        && win_gain >= 0.10
        && deal_in_increase <= 0.005
        && rank_loss_increase <= 0.005
        && policy_regret <= maximum_policy_regret
        && total_regret <= maximum_total_regret
}

fn value_honor_call_secondary_supported(
    base_match_gain: f64,
    win_gain: f64,
    deal_in_increase: f64,
    rank_loss_increase: f64,
) -> bool {
    base_match_gain >= 100.0
        && win_gain >= 0.08
        && deal_in_increase <= 0.005
        && rank_loss_increase <= 0.005
}

/// H176 imports population-based robust action selection from multiplayer game
/// AI. Four explainable experts rescore the *same* already-computed forecast.
/// A proposal may replace the frozen product action only when at least two
/// experts independently select the same reversible discard and the common
/// terminal model reports bounded regret with no material risk increase.
fn population_consensus_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    let configured = configuration_value(STYLE_ENV);
    let (
        minimum_votes,
        maximum_deal_in_increase,
        maximum_rank_loss_increase,
        immediate_threat_option,
        dual_horizon_guard,
        retreat_aware_guard,
    ) = match configured.as_deref() {
        Some("population-consensus-v1") => (2, 0.005, 0.0025, false, false, false),
        Some("population-consensus-v2") => (3, 1.0e-9, 1.0e-9, false, false, false),
        // H178 keeps H176's useful two-expert coverage but removes the
        // modeled-risk allowance that failed the matched Mortal-table
        // deal-in guardrail.  This separates proposal diversity from
        // safety: two named goals may nominate a discard, while both
        // terminal deal-in axes must be Pareto non-worse than Level 5.
        Some("population-consensus-v3") => (2, 1.0e-9, 1.0e-9, false, false, false),
        // H179 turns the Pareto-safe population into a temporally bounded
        // defensive option.  The product expert controls ordinary play;
        // the population is entered only after a public immediate threat
        // and automatically terminates when that threat disappears.
        Some("population-consensus-v4") => (2, 1.0e-9, 1.0e-9, true, false, false),
        // H180 keeps H176's broad long-horizon proposal and its small
        // terminal risk budget, but requires an independent short-horizon
        // Pareto check over exact shanten, local utility and immediate
        // tile danger.  This is an explainable two-timescale agreement,
        // not a second belief estimate or another rollout.
        Some("population-consensus-v5") => (2, 0.005, 0.0025, false, true, false),
        // H181 adds a genuinely multi-turn defensive requirement to
        // H180. Matching the current tile danger did not prevent the
        // candidate from consuming its last safe route and dealing in on
        // a later turn. The replacement must now retain at least the
        // baseline safety reserve and an absolute explainable floor: 25
        // under an immediate public threat, 15 otherwise.
        Some("population-consensus-v6") => (2, 0.005, 0.0025, false, true, true),
        _ => return selected,
    };
    if immediate_threat_option && !has_immediate_threat(observation) {
        return selected;
    }
    let Some(baseline) = evaluations.get(selected) else {
        return selected;
    };
    if baseline.action.action_type != ActionType::Discard {
        return selected;
    }

    let experts = StyleProfile::population(decision);
    let mut votes = vec![Vec::<&'static str>::new(); evaluations.len()];
    for expert in experts {
        let mut rescored = evaluations.to_vec();
        for evaluation in &mut rescored {
            let Some(projection) = evaluation.projection else {
                continue;
            };
            evaluation.terms = style_terms(expert, evaluation.action.action_type, projection);
            evaluation.style_adjustment = evaluation
                .terms
                .total()
                .clamp(-expert.ev_budget(), expert.ev_budget());
            evaluation.total_utility = evaluation.policy_utility + evaluation.style_adjustment;
        }
        if let Some(index) = select_candidate(&rescored, expert) {
            votes[index].push(expert.id);
        }
    }

    let candidate = votes
        .iter()
        .enumerate()
        .filter(|(index, expert_votes)| {
            *index != selected
                && expert_votes.len() >= minimum_votes
                && population_consensus_replacement_is_supported(
                    baseline,
                    &evaluations[*index],
                    maximum_deal_in_increase,
                    maximum_rank_loss_increase,
                )
                && (!dual_horizon_guard
                    || population_dual_horizon_is_supported(
                        observation,
                        decision,
                        baseline,
                        &evaluations[*index],
                        retreat_aware_guard,
                    ))
        })
        .max_by(|(left_index, left_votes), (right_index, right_votes)| {
            left_votes.len().cmp(&right_votes.len()).then_with(|| {
                evaluations[*left_index]
                    .policy_utility
                    .total_cmp(&evaluations[*right_index].policy_utility)
            })
        })
        .map(|(index, _)| index)
        .unwrap_or(selected);

    if candidate != selected
        && configuration_value(POPULATION_CONSENSUS_AUDIT_ENV).as_deref() == Some("1")
    {
        let selected_evaluation = &evaluations[candidate];
        let (deal_in_delta, rank_loss_delta) = baseline
            .projection
            .zip(selected_evaluation.projection)
            .map(|(base, replacement)| {
                (
                    replacement.deal_in - base.deal_in,
                    replacement.deal_in_rank_loss - base.deal_in_rank_loss,
                )
            })
            .unwrap_or((f64::INFINITY, f64::INFINITY));
        eprintln!(
            "ORBIT_POPULATION_CONSENSUS {}",
            serde_json::json!({
                "schemaVersion": 1,
                "fired": candidate != selected,
                "seat": observation.player_id,
                "turn": observation.discards[usize::from(observation.player_id)].len(),
                "baselineAction": baseline.action.to_mjai(),
                "selectedAction": selected_evaluation.action.to_mjai(),
                "minimumVotes": minimum_votes,
                "immediateThreatOption": immediate_threat_option,
                "dualHorizonGuard": dual_horizon_guard,
                "retreatAwareGuard": retreat_aware_guard,
                "expertVotes": votes[candidate],
                "allVotes": votes.iter().enumerate().filter(|(_, names)| !names.is_empty()).map(|(index, names)| {
                    serde_json::json!({"action": evaluations[index].action.to_mjai(), "experts": names})
                }).collect::<Vec<_>>(),
                "modelRegretPoints": baseline.policy_utility - selected_evaluation.policy_utility,
                "dealInProbabilityDelta": deal_in_delta,
                "dealInRankLossProbabilityDelta": rank_loss_delta,
                "reason": if candidate != selected {
                    "named-expert-consensus-inside-product-return-and-risk-trust-region"
                } else {
                    "population-abstained"
                },
            })
        );
    }
    candidate
}

fn population_dual_horizon_is_supported(
    observation: &Observation,
    decision: &CpuDecisionContext,
    baseline: &ActionEvaluation,
    candidate: &ActionEvaluation,
    retreat_aware_guard: bool,
) -> bool {
    if baseline.action.action_type != ActionType::Discard
        || candidate.action.action_type != ActionType::Discard
    {
        return false;
    }
    let neutral = neutral_persona();
    let baseline_local = evaluate_discard(observation, &baseline.action, neutral, decision);
    let candidate_local = evaluate_discard(observation, &candidate.action, neutral, decision);
    let local_pareto_safe = candidate_local.shanten <= baseline_local.shanten
        && candidate_local.utility + 1.0e-9 >= baseline_local.utility
        && candidate_local.danger <= baseline_local.danger + 1.0e-9;
    if !local_pareto_safe || !retreat_aware_guard {
        return local_pareto_safe;
    }
    let minimum_reserve = if has_immediate_threat(observation) {
        25.0
    } else {
        15.0
    };
    population_retreat_reserve_is_supported(
        baseline_local.safety_reserve,
        candidate_local.safety_reserve,
        minimum_reserve,
    )
}

fn population_retreat_reserve_is_supported(
    baseline_reserve: f64,
    candidate_reserve: f64,
    minimum_reserve: f64,
) -> bool {
    candidate_reserve + 1.0e-9 >= baseline_reserve && candidate_reserve + 1.0e-9 >= minimum_reserve
}

#[derive(Clone, Copy, Debug)]
struct PopulationRegretSummary {
    worst: f64,
    mean: f64,
}

/// H182 replaces population voting with a regret-robust policy inspired by
/// CFR and DeepNash. Each named expert supplies an independently explainable
/// utility ordering over the same shared forecast. For every discard we ask
/// how much utility each expert would regret relative to its own best legal
/// discard, then minimize the worst regret instead of counting votes.
///
/// The current Level 5 action remains the blueprint. A replacement must make
/// the worst expert at least 100 points-equivalent less dissatisfied, remain
/// inside the product return trust region, and be Pareto non-worse on both
/// modeled deal-in axes. No Mortal action or hidden hand is an input.
fn population_minimax_regret_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(STYLE_ENV).as_deref() != Some("population-minimax-regret-v1") {
        return selected;
    }
    let Some(baseline) = evaluations.get(selected) else {
        return selected;
    };
    if baseline.action.action_type != ActionType::Discard {
        return selected;
    }

    let experts = StyleProfile::population(decision);
    let mut expert_scores = Vec::with_capacity(experts.len());
    for expert in experts {
        let scores = evaluations
            .iter()
            .map(|evaluation| {
                let Some(projection) = evaluation.projection else {
                    return f64::NEG_INFINITY;
                };
                let terms = style_terms(expert, evaluation.action.action_type, projection);
                let adjustment = terms.total().clamp(-expert.ev_budget(), expert.ev_budget());
                evaluation.policy_utility + adjustment
            })
            .collect::<Vec<_>>();
        let best = evaluations
            .iter()
            .zip(&scores)
            .filter(|(evaluation, score)| {
                evaluation.action.action_type == ActionType::Discard
                    && evaluation.eligible_for_selection
                    && score.is_finite()
            })
            .map(|(_, score)| *score)
            .max_by(f64::total_cmp);
        let Some(best) = best else {
            return selected;
        };
        expert_scores.push((expert.id, best, scores));
    }

    let summary = |index: usize| -> Option<PopulationRegretSummary> {
        let regrets = expert_scores
            .iter()
            .map(|(_, best, scores)| scores.get(index).map(|score| (*best - *score).max(0.0)))
            .collect::<Option<Vec<_>>>()?;
        regrets
            .iter()
            .all(|value| value.is_finite())
            .then(|| PopulationRegretSummary {
                worst: regrets
                    .iter()
                    .copied()
                    .max_by(f64::total_cmp)
                    .unwrap_or(0.0),
                mean: regrets.iter().sum::<f64>() / regrets.len() as f64,
            })
    };
    let Some(baseline_regret) = summary(selected) else {
        return selected;
    };

    let candidate = evaluations
        .iter()
        .enumerate()
        .filter(|(index, evaluation)| {
            *index != selected
                && population_consensus_replacement_is_supported(
                    baseline, evaluation, 1.0e-9, 1.0e-9,
                )
        })
        .filter_map(|(index, _)| {
            let regret = summary(index)?;
            population_minimax_regret_is_improvement(baseline_regret.worst, regret.worst, 100.0)
                .then_some((index, regret))
        })
        .min_by(|(left_index, left), (right_index, right)| {
            left.worst
                .total_cmp(&right.worst)
                .then_with(|| left.mean.total_cmp(&right.mean))
                .then_with(|| {
                    evaluations[*right_index]
                        .policy_utility
                        .total_cmp(&evaluations[*left_index].policy_utility)
                })
        })
        .map(|(index, _)| index)
        .unwrap_or(selected);

    if candidate != selected
        && configuration_value(POPULATION_CONSENSUS_AUDIT_ENV).as_deref() == Some("1")
    {
        let selected_regret = summary(candidate).expect("selected candidate has finite regrets");
        eprintln!(
            "ORBIT_POPULATION_MINIMAX_REGRET {}",
            serde_json::json!({
                "schemaVersion": 1,
                "seat": observation.player_id,
                "turn": observation.discards[usize::from(observation.player_id)].len(),
                "baselineAction": baseline.action.to_mjai(),
                "selectedAction": evaluations[candidate].action.to_mjai(),
                "expertIds": expert_scores.iter().map(|(id, _, _)| *id).collect::<Vec<_>>(),
                "baselineWorstRegret": baseline_regret.worst,
                "selectedWorstRegret": selected_regret.worst,
                "baselineMeanRegret": baseline_regret.mean,
                "selectedMeanRegret": selected_regret.mean,
                "reason": "minimizes-worst-named-expert-regret-inside-product-return-and-risk-trust-region",
            })
        );
    }
    candidate
}

fn population_minimax_regret_is_improvement(
    baseline_worst_regret: f64,
    candidate_worst_regret: f64,
    minimum_improvement: f64,
) -> bool {
    baseline_worst_regret.is_finite()
        && candidate_worst_regret.is_finite()
        && baseline_worst_regret - candidate_worst_regret + 1.0e-9 >= minimum_improvement
}

/// H212 replaces the failed terminal-only public-leaf override with an
/// action-conditioned, two-horizon evaluator.  The frozen Level 5 action is
/// still the explicit prior.  An alternative discard must first have a
/// material predicted current-hand return gain from five named, suit-invariant
/// concepts.  The gain is then debited continuously for product-policy regret,
/// extra deal-in probability, and extra deal-in-caused placement loss.
///
/// This is deliberately validation-only.  The shipping build has neither the
/// environment switch nor the concept extractor needed to activate it.
fn factorized_hand_return_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    {
        let _ = (observation, decision, evaluations);
        selected
    }
}

/// H183 turns the H148 public match-state value into a safe root resolver.
/// The learned leaf is kept in shadow mode, so the ordinary Level 5 search
/// and its proposal remain byte-for-byte unchanged. The resolver considers
/// only reversible discards whose shared terminal rollout is Pareto non-worse
/// on deal-in and deal-in-caused rank loss, then requires a material public
/// afterstate gain. This is the explainable counterpart of a blueprint plus
/// local value resolver used in imperfect-information game AI.
fn public_leaf_safe_resolver_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    let (dual_horizon_guard, dominance_guard, ukeire_guard) =
        match configuration_value(PUBLIC_LEAF_RESOLVER_ENV).as_deref() {
            Some("safe-discard-v1") => (false, false, false),
            // H184 adds an independent tactical model to H183's strategic public
            // afterstate resolver.  A replacement must preserve exact shanten,
            // local hand utility and immediate tile danger before the learned
            // match-value model is allowed to break the product-policy tie.
            Some("safe-discard-dual-horizon-v2") => (true, false, false),
            // H195 treats the frozen product policy as an explicit trust-region
            // prior.  A noisy public leaf may only overrule it when the modeled
            // benefit is both material and at least twice the product-policy
            // regret.  This is a scale-aware, explainable dominance test rather
            // than another action-specific threshold.
            Some("safe-discard-dominance-v3") => (false, true, false),
            // H210 closes H195's observed horizon mismatch.  The strategic
            // public-state gain must still dominate the frozen policy regret,
            // but it may no longer buy that gain by worsening immediate hand
            // utility or tile danger.  Both explainable horizons must agree.
            Some("safe-discard-dominance-dual-horizon-v4") => (true, true, false),
            // H211 keeps H195's strategic/local tradeoff only when it does
            // not reduce immediate effective-tile access.  This rejects the
            // observed 17 -> 13 ukeire horizon-mismatch while preserving the
            // historical high-margin cases whose ukeire all increased.
            Some("safe-discard-dominance-ukeire-v5") => (false, true, true),
            _ => return selected,
        };
    let Some(baseline) = evaluations.get(selected) else {
        return selected;
    };
    let Some(baseline_projection) = baseline.projection else {
        return selected;
    };
    if baseline.action.action_type != ActionType::Discard {
        return selected;
    }
    let Some(baseline_leaf) = full_completion_public_leaf_utility(
        observation,
        &baseline.action,
        decision,
        baseline_projection,
        false,
    ) else {
        return selected;
    };

    let candidate = evaluations
        .iter()
        .enumerate()
        .filter(|(index, evaluation)| {
            *index != selected
                && public_leaf_safe_resolver_is_supported(
                    evaluation.action.action_type,
                    evaluation.eligible_for_selection,
                    baseline.policy_utility,
                    evaluation.policy_utility,
                    baseline_projection.deal_in,
                    evaluation
                        .projection
                        .map(|projection| projection.deal_in)
                        .unwrap_or(f64::INFINITY),
                    baseline_projection.deal_in_rank_loss,
                    evaluation
                        .projection
                        .map(|projection| projection.deal_in_rank_loss)
                        .unwrap_or(f64::INFINITY),
                )
                && (!dual_horizon_guard
                    || population_dual_horizon_is_supported(
                        observation,
                        decision,
                        baseline,
                        evaluation,
                        false,
                    ))
                && (!ukeire_guard
                    || public_leaf_ukeire_guard_is_supported(
                        observation,
                        decision,
                        baseline,
                        evaluation,
                    ))
        })
        .filter_map(|(index, evaluation)| {
            let projection = evaluation.projection?;
            let leaf = full_completion_public_leaf_utility(
                observation,
                &evaluation.action,
                decision,
                projection,
                false,
            )?;
            let gain = leaf - baseline_leaf;
            let model_regret = baseline.policy_utility - evaluation.policy_utility;
            (gain >= 500.0
                && (!dominance_guard || public_leaf_dominance_is_supported(gain, model_regret)))
            .then_some((index, leaf))
        })
        .max_by(|(left_index, left_leaf), (right_index, right_leaf)| {
            left_leaf.total_cmp(right_leaf).then_with(|| {
                evaluations[*left_index]
                    .policy_utility
                    .total_cmp(&evaluations[*right_index].policy_utility)
            })
        })
        .map(|(index, _)| index)
        .unwrap_or(selected);

    if candidate != selected
        && configuration_value(PUBLIC_LEAF_RESOLVER_AUDIT_ENV).as_deref() == Some("1")
    {
        let replacement = &evaluations[candidate];
        let replacement_projection = replacement
            .projection
            .expect("safe public-leaf candidate has a terminal projection");
        let replacement_leaf = full_completion_public_leaf_utility(
            observation,
            &replacement.action,
            decision,
            replacement_projection,
            false,
        )
        .expect("safe public-leaf candidate has a learned leaf value");
        let neutral = neutral_persona();
        let baseline_local = evaluate_discard(observation, &baseline.action, neutral, decision);
        let replacement_local =
            evaluate_discard(observation, &replacement.action, neutral, decision);
        eprintln!(
            "ORBIT_PUBLIC_LEAF_SAFE_RESOLVER {}",
            serde_json::json!({
                "schemaVersion": 1,
                "seat": observation.player_id,
                "turn": observation.discards[usize::from(observation.player_id)].len(),
                "baselineAction": baseline.action.to_mjai(),
                "selectedAction": replacement.action.to_mjai(),
                "baselinePublicLeafUtility": baseline_leaf,
                "selectedPublicLeafUtility": replacement_leaf,
                "publicLeafGain": replacement_leaf - baseline_leaf,
                "baselineDealInProbability": baseline_projection.deal_in,
                "selectedDealInProbability": replacement_projection.deal_in,
                "baselineDealInRankLossProbability": baseline_projection.deal_in_rank_loss,
                "selectedDealInRankLossProbability": replacement_projection.deal_in_rank_loss,
                "modelRegretPoints": baseline.policy_utility - replacement.policy_utility,
                "baselineLocalShanten": baseline_local.shanten,
                "selectedLocalShanten": replacement_local.shanten,
                "baselineLocalUkeire": baseline_local.ukeire,
                "selectedLocalUkeire": replacement_local.ukeire,
                "baselineLocalUtility": baseline_local.utility,
                "selectedLocalUtility": replacement_local.utility,
                "baselineLocalDanger": baseline_local.danger,
                "selectedLocalDanger": replacement_local.danger,
                "baselineSafetyReserve": baseline_local.safety_reserve,
                "selectedSafetyReserve": replacement_local.safety_reserve,
                "dualHorizonGuard": dual_horizon_guard,
                "ukeireGuard": ukeire_guard,
                "dominanceGuard": dominance_guard,
                "reason": if dominance_guard && dual_horizon_guard {
                    "public-afterstate-dominance-with-local-utility-danger-pareto-agreement"
                } else if dominance_guard && ukeire_guard {
                    "public-afterstate-dominance-with-non-worse-immediate-ukeire"
                } else if dominance_guard {
                    "public-afterstate-gain-at-least-1000-and-twice-product-policy-regret"
                } else if dual_horizon_guard {
                    "public-afterstate-gain-with-independent-shanten-utility-danger-agreement"
                } else {
                    "public-afterstate-value-gain-inside-product-return-and-terminal-risk-trust-region"
                },
            })
        );
    }
    candidate
}

fn public_leaf_dominance_is_supported(public_leaf_gain: f64, model_regret: f64) -> bool {
    public_leaf_gain.is_finite()
        && model_regret.is_finite()
        && public_leaf_gain + 1.0e-9 >= 1_000.0
        && public_leaf_gain + 1.0e-9 >= 2.0 * model_regret.max(0.0)
}

fn public_leaf_ukeire_guard_is_supported(
    observation: &Observation,
    decision: &CpuDecisionContext,
    baseline: &ActionEvaluation,
    candidate: &ActionEvaluation,
) -> bool {
    let neutral = neutral_persona();
    let baseline_local = evaluate_discard(observation, &baseline.action, neutral, decision);
    let candidate_local = evaluate_discard(observation, &candidate.action, neutral, decision);
    public_leaf_ukeire_is_non_worse(baseline_local.ukeire, candidate_local.ukeire)
}

fn public_leaf_ukeire_is_non_worse(baseline_ukeire: i32, candidate_ukeire: i32) -> bool {
    candidate_ukeire >= baseline_ukeire
}

#[allow(clippy::too_many_arguments)]
fn public_leaf_safe_resolver_is_supported(
    candidate_type: ActionType,
    eligible: bool,
    baseline_utility: f64,
    candidate_utility: f64,
    baseline_deal_in: f64,
    candidate_deal_in: f64,
    baseline_rank_loss: f64,
    candidate_rank_loss: f64,
) -> bool {
    population_consensus_guard_is_supported(
        candidate_type,
        eligible,
        baseline_utility,
        candidate_utility,
        baseline_deal_in,
        candidate_deal_in,
        baseline_rank_loss,
        candidate_rank_loss,
        1.0e-9,
        1.0e-9,
    )
}

fn population_consensus_replacement_is_supported(
    baseline: &ActionEvaluation,
    candidate: &ActionEvaluation,
    maximum_deal_in_increase: f64,
    maximum_rank_loss_increase: f64,
) -> bool {
    baseline
        .projection
        .zip(candidate.projection)
        .is_some_and(|(base, replacement)| {
            population_consensus_guard_is_supported(
                candidate.action.action_type,
                candidate.eligible_for_selection,
                baseline.policy_utility,
                candidate.policy_utility,
                base.deal_in,
                replacement.deal_in,
                base.deal_in_rank_loss,
                replacement.deal_in_rank_loss,
                maximum_deal_in_increase,
                maximum_rank_loss_increase,
            )
        })
}

#[allow(clippy::too_many_arguments)]
fn population_consensus_guard_is_supported(
    candidate_type: ActionType,
    eligible: bool,
    baseline_utility: f64,
    candidate_utility: f64,
    baseline_deal_in: f64,
    candidate_deal_in: f64,
    baseline_rank_loss: f64,
    candidate_rank_loss: f64,
    maximum_deal_in_increase: f64,
    maximum_rank_loss_increase: f64,
) -> bool {
    candidate_type == ActionType::Discard
        && eligible
        && candidate_utility.is_finite()
        && baseline_utility - candidate_utility <= 800.0
        && candidate_deal_in <= baseline_deal_in + maximum_deal_in_increase
        && candidate_rank_loss <= baseline_rank_loss + maximum_rank_loss_increase
}

#[derive(Clone, Copy, Debug)]
struct PublicBeliefRegretScore {
    current_index: usize,
    public_index: usize,
    posterior_utility: f64,
    public_only_utility: f64,
    posterior_regret: f64,
    public_only_regret: f64,
}

impl PublicBeliefRegretScore {
    fn worst_regret(self) -> f64 {
        self.posterior_regret.max(self.public_only_regret)
    }

    fn mean_regret(self) -> f64 {
        (self.posterior_regret + self.public_only_regret) * 0.5
    }
}

#[derive(Clone, Copy, Debug)]
struct GoalDistributionScore {
    index: usize,
    expected_return: f64,
    success_probability: f64,
    deal_in_probability: f64,
    catastrophe_probability: f64,
}

#[derive(Clone, Copy, Debug)]
struct GoalDistributionSplitScore {
    index: usize,
    success_probability: [f64; 2],
    deal_in_probability: [f64; 2],
    catastrophe_probability: [f64; 2],
}

#[derive(Clone, Copy, Debug)]
struct GoalDistributionConsensus {
    baseline: GoalDistributionSplitScore,
    candidate: GoalDistributionSplitScore,
    probability_gain: [f64; 2],
    minimum_half_gain: f64,
    rollouts_per_half: [usize; 2],
    supported: bool,
}

#[derive(Clone, Copy, Debug)]
struct GoalDistributionAfterstateEvidence {
    baseline_utility: f64,
    candidate_utility: f64,
    gain: f64,
    minimum_gain: f64,
    supported: bool,
}

/// H138 imports a chance-constrained, distributional objective from planning
/// systems that must satisfy a mission before optimizing average reward.  The
/// existing terminal forecast already exposes mutually-exclusive outcomes;
/// this comparator therefore keeps expected half-match return as a hard
/// guardrail, then compares the probability of the match-level goal directly.
/// It does not add a second hand read, reveal the wall, or imitate Mortal.
///
/// The objective is deliberately selected before looking at the candidates:
/// protect-placement minimizes rank-loss probability, while rank-up/value
/// objectives maximize the probability of the required result.  Balanced
/// positions retain the ordinary expected-return policy.
fn goal_distribution_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    let mode = configuration_value(GOAL_DISTRIBUTION_ENV);
    if !matches!(
        mode.as_deref(),
        Some(
            "chance-constrained-v1"
                | "chance-constrained-pareto-v2"
                | "chance-constrained-pareto-consensus-v3"
                | "chance-constrained-afterstate-v4"
        )
    ) {
        return selected;
    }
    let pareto_risk_guard = matches!(
        mode.as_deref(),
        Some(
            "chance-constrained-pareto-v2"
                | "chance-constrained-pareto-consensus-v3"
                | "chance-constrained-afterstate-v4"
        )
    );
    let consensus_required = mode.as_deref() == Some("chance-constrained-pareto-consensus-v3");
    let afterstate_required = mode.as_deref() == Some("chance-constrained-afterstate-v4");
    let Some(baseline_evaluation) = evaluations.get(selected) else {
        return selected;
    };
    let action_scope = configuration_value(GOAL_DISTRIBUTION_ACTION_SCOPE_ENV);
    if action_scope.as_deref() == Some("discard-only")
        && baseline_evaluation.action.action_type != ActionType::Discard
    {
        return selected;
    }
    let strategy = strategic_policy(&match_context(observation));
    if matches!(strategy.objective, StrategicObjective::Balanced) || strategy.phase_strength < 0.20
    {
        return selected;
    }
    if let Some(scope) = configuration_value(GOAL_DISTRIBUTION_OBJECTIVE_SCOPE_ENV)
        && scope != strategy.objective.label()
    {
        return selected;
    }
    let maximum_expected_regret =
        configured_number(GOAL_DISTRIBUTION_MAX_REGRET_ENV, 700.0, 0.0, 5_000.0);
    let minimum_probability_gain =
        configured_number(GOAL_DISTRIBUTION_MIN_PROBABILITY_GAIN_ENV, 0.04, 0.0, 0.50);
    let maximum_risk_increase =
        configured_number(GOAL_DISTRIBUTION_MAX_RISK_INCREASE_ENV, 0.001, 0.0, 0.10);
    let scores = evaluations
        .iter()
        .enumerate()
        .filter_map(|(index, evaluation)| {
            let projection = evaluation.projection?;
            (evaluation.eligible_for_selection
                && evaluation.total_utility.is_finite()
                && evaluation.rollouts == baseline_evaluation.rollouts
                && goal_distribution_action_scope_allows(
                    action_scope.as_deref(),
                    evaluation.action.action_type,
                )
                && terminal_distribution_is_valid(projection))
            .then(|| {
                let (success_probability, catastrophe_probability) =
                    goal_distribution_probabilities(projection, strategy);
                GoalDistributionScore {
                    index,
                    expected_return: evaluation.total_utility,
                    success_probability,
                    deal_in_probability: projection.deal_in,
                    catastrophe_probability,
                }
            })
        })
        .collect::<Vec<_>>();
    let Some(baseline) = scores.iter().find(|score| score.index == selected).copied() else {
        return selected;
    };
    let expected_floor = baseline.expected_return - maximum_expected_regret;
    let within_constraints = |score: &GoalDistributionScore| {
        score.expected_return + 1.0e-9 >= expected_floor
            && (!pareto_risk_guard
                || goal_distribution_risk_is_pareto_safe(
                    score.deal_in_probability,
                    score.catastrophe_probability,
                    baseline.deal_in_probability,
                    baseline.catastrophe_probability,
                    maximum_risk_increase,
                ))
    };
    let best = match strategy.objective {
        StrategicObjective::ProtectPlacement => scores
            .iter()
            .copied()
            .filter(within_constraints)
            .min_by(|left, right| {
                left.catastrophe_probability
                    .total_cmp(&right.catastrophe_probability)
                    .then_with(|| {
                        right
                            .success_probability
                            .total_cmp(&left.success_probability)
                    })
                    .then_with(|| right.expected_return.total_cmp(&left.expected_return))
                    .then_with(|| left.index.cmp(&right.index))
            }),
        StrategicObjective::FastRankUp
        | StrategicObjective::BuildRequiredValue
        | StrategicObjective::RecoverRawScore => scores
            .iter()
            .copied()
            .filter(within_constraints)
            .max_by(|left, right| {
                left.success_probability
                    .total_cmp(&right.success_probability)
                    .then_with(|| {
                        right
                            .catastrophe_probability
                            .total_cmp(&left.catastrophe_probability)
                    })
                    .then_with(|| left.expected_return.total_cmp(&right.expected_return))
                    .then_with(|| right.index.cmp(&left.index))
            }),
        StrategicObjective::Balanced => None,
    };
    let Some(best) = best else {
        return selected;
    };
    let expected_regret = (baseline.expected_return - best.expected_return).max(0.0);
    let (probability_gain, protects_placement) = match strategy.objective {
        StrategicObjective::ProtectPlacement => (
            baseline.catastrophe_probability - best.catastrophe_probability,
            true,
        ),
        _ => (
            best.success_probability - baseline.success_probability,
            false,
        ),
    };
    let changes_action = evaluations[best.index].action != baseline_evaluation.action
        || evaluations[best.index].macro_discard != baseline_evaluation.macro_discard;
    let base_supported = goal_distribution_replacement_is_supported(
        changes_action,
        probability_gain,
        expected_regret,
        minimum_probability_gain,
        maximum_expected_regret,
    );
    let consensus = (consensus_required && base_supported)
        .then(|| {
            goal_distribution_split_consensus(
                observation,
                decision,
                neutral,
                evaluations,
                selected,
                best.index,
                strategy,
            )
        })
        .flatten();
    let consensus_supported =
        !consensus_required || consensus.is_some_and(|evidence| evidence.supported);
    let afterstate = (afterstate_required && base_supported)
        .then(|| {
            goal_distribution_afterstate_evidence(
                observation,
                decision,
                baseline_evaluation,
                &evaluations[best.index],
            )
        })
        .flatten();
    let afterstate_supported =
        !afterstate_required || afterstate.is_some_and(|evidence| evidence.supported);
    let applied = base_supported && consensus_supported && afterstate_supported;
    if changes_action && configuration_value(GOAL_DISTRIBUTION_AUDIT_ENV).as_deref() == Some("1") {
        eprintln!(
            "ORBIT_GOAL_DISTRIBUTION {}",
            serde_json::json!({
                "schemaVersion": 1,
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[usize::from(observation.player_id)].len(),
                "objective": strategy.objective.label(),
                "phaseStrength": strategy.phase_strength,
                "baselineAction": baseline_evaluation.action.to_mjai(),
                "baselineMacroDiscard": baseline_evaluation.macro_discard.map(tid_to_mjai),
                "selectedAction": evaluations[best.index].action.to_mjai(),
                "selectedMacroDiscard": evaluations[best.index].macro_discard.map(tid_to_mjai),
                "baselineExpectedReturn": baseline.expected_return,
                "selectedExpectedReturn": best.expected_return,
                "baselineRollouts": baseline_evaluation.rollouts,
                "selectedRollouts": evaluations[best.index].rollouts,
                "expectedReturnRegret": expected_regret,
                "maximumExpectedReturnRegret": maximum_expected_regret,
                "baselineSuccessProbability": baseline.success_probability,
                "selectedSuccessProbability": best.success_probability,
                "baselineDealInProbability": baseline.deal_in_probability,
                "selectedDealInProbability": best.deal_in_probability,
                "baselineCatastropheProbability": baseline.catastrophe_probability,
                "selectedCatastropheProbability": best.catastrophe_probability,
                "probabilityGain": probability_gain,
                "minimumProbabilityGain": minimum_probability_gain,
                "paretoRiskGuard": pareto_risk_guard,
                "maximumRiskIncrease": maximum_risk_increase,
                "protectsPlacement": protects_placement,
                "splitConsensusRequired": consensus_required,
                "splitConsensusSupported": consensus_supported,
                "splitConsensusRolloutsPerHalf": consensus.map(|evidence| evidence.rollouts_per_half),
                "splitConsensusMinimumHalfGain": consensus.map(|evidence| evidence.minimum_half_gain),
                "splitConsensusProbabilityGains": consensus.map(|evidence| evidence.probability_gain),
                "splitBaselineSuccessProbabilities": consensus.map(|evidence| evidence.baseline.success_probability),
                "splitSelectedSuccessProbabilities": consensus.map(|evidence| evidence.candidate.success_probability),
                "splitBaselineDealInProbabilities": consensus.map(|evidence| evidence.baseline.deal_in_probability),
                "splitSelectedDealInProbabilities": consensus.map(|evidence| evidence.candidate.deal_in_probability),
                "splitBaselineCatastropheProbabilities": consensus.map(|evidence| evidence.baseline.catastrophe_probability),
                "splitSelectedCatastropheProbabilities": consensus.map(|evidence| evidence.candidate.catastrophe_probability),
                "afterstateRequired": afterstate_required,
                "afterstateSupported": afterstate_supported,
                "baselineAfterstateUtility": afterstate.map(|evidence| evidence.baseline_utility),
                "selectedAfterstateUtility": afterstate.map(|evidence| evidence.candidate_utility),
                "afterstateUtilityGain": afterstate.map(|evidence| evidence.gain),
                "minimumAfterstateUtilityGain": afterstate.map(|evidence| evidence.minimum_gain),
                "baselineTerminal": baseline_evaluation.projection.map(terminal_risk_audit),
                "selectedTerminal": evaluations[best.index].projection.map(terminal_risk_audit),
                "applied": applied,
                "scope": "all-normalized-terminal-actions",
                "actionScope": action_scope.as_deref().unwrap_or("all"),
                "reason": if afterstate_required {
                    "局目標の改善候補を、公開点数afterstateから推定した半荘終局価値で再確認"
                } else if consensus_required {
                    "平均returnの許容損失を制約し、独立二群で局面目標の改善方向が一致した場合だけ変更"
                } else {
                    "平均returnの許容損失を制約し、局面目標の達成確率を直接比較"
                },
            })
        );
    }
    if applied { best.index } else { selected }
}

fn goal_distribution_action_scope_allows(scope: Option<&str>, action_type: ActionType) -> bool {
    scope != Some("discard-only") || action_type == ActionType::Discard
}

/// H170 uses the wall-validated public-state leaf as a rejection gate, never
/// as an unconditional score blend. The frozen Level 5 action remains the
/// proposal baseline; only an H138 goal candidate reaches this comparison.
/// The leaf sees public scores, round, dealer, honba and kyotaku, and no Mortal
/// policy/Q value or hidden tile.
fn goal_distribution_afterstate_evidence(
    observation: &Observation,
    decision: &CpuDecisionContext,
    baseline: &ActionEvaluation,
    candidate: &ActionEvaluation,
) -> Option<GoalDistributionAfterstateEvidence> {
    let baseline_utility =
        goal_distribution_afterstate_utility(observation, decision, baseline, candidate)?;
    let candidate_utility =
        goal_distribution_afterstate_utility(observation, decision, candidate, baseline)?;
    let gain = candidate_utility - baseline_utility;
    let minimum_gain = configured_number(
        GOAL_DISTRIBUTION_AFTERSTATE_MIN_GAIN_ENV,
        0.0,
        -2_000.0,
        5_000.0,
    );
    Some(GoalDistributionAfterstateEvidence {
        baseline_utility,
        candidate_utility,
        gain,
        minimum_gain,
        supported: goal_distribution_afterstate_is_supported(gain, minimum_gain),
    })
}

fn goal_distribution_afterstate_utility(
    observation: &Observation,
    decision: &CpuDecisionContext,
    evaluation: &ActionEvaluation,
    paired: &ActionEvaluation,
) -> Option<f64> {
    let projection = evaluation.projection?;
    match evaluation.action.action_type {
        ActionType::Discard => full_completion_public_leaf_utility(
            observation,
            &evaluation.action,
            decision,
            projection,
            false,
        ),
        ActionType::Riichi => {
            let discard = Action::new(
                ActionType::Discard,
                Some(evaluation.macro_discard?),
                Vec::new(),
                Some(observation.player_id),
            );
            full_completion_public_leaf_utility(observation, &discard, decision, projection, true)
        }
        ActionType::Pass => {
            // Pass has no immediate discard. Use the paired call's planned
            // discard only as the later deal-in value proxy, matching the
            // existing call/pass evaluator so this nuisance term cancels.
            let reference_tile = paired
                .macro_discard
                .or(paired.action.tile)
                .or_else(|| {
                    observation.discards[usize::from(observation.player_id)]
                        .last()
                        .and_then(|tile| u8::try_from(*tile).ok())
                })
                .unwrap_or(0);
            let reference = Action::new(
                ActionType::Discard,
                Some(reference_tile),
                Vec::new(),
                Some(observation.player_id),
            );
            full_completion_public_leaf_utility(
                observation,
                &reference,
                decision,
                projection,
                false,
            )
        }
        ActionType::Chi | ActionType::Pon => {
            let projected = observation_after_open_call(observation, &evaluation.action)?;
            let discard = Action::new(
                ActionType::Discard,
                Some(evaluation.macro_discard?),
                Vec::new(),
                Some(observation.player_id),
            );
            full_completion_public_leaf_utility(&projected, &discard, decision, projection, false)
        }
        _ => None,
    }
}

fn goal_distribution_afterstate_is_supported(gain: f64, minimum_gain: f64) -> bool {
    gain.is_finite() && gain + 1.0e-9 >= minimum_gain
}

/// H169 re-checks only the baseline and the H138-selected action with two
/// disjoint low-discrepancy sample ranges.  This is a root best-arm
/// identification gate: the aggregate 160-sample estimate may nominate an
/// action, but both 80-sample groups must agree on the direction of the named
/// match objective.  The gate consumes neither Mortal policy/Q values nor the
/// realized evaluation wall.
fn goal_distribution_split_consensus(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
    baseline_index: usize,
    candidate_index: usize,
    strategy: StrategicPolicy,
) -> Option<GoalDistributionConsensus> {
    let baseline_evaluation = evaluations.get(baseline_index)?;
    let candidate_evaluation = evaluations.get(candidate_index)?;
    let total_rollouts = baseline_evaluation
        .rollouts
        .min(candidate_evaluation.rollouts)
        .max(32);
    let rollouts_per_half = [total_rollouts / 2, total_rollouts - total_rollouts / 2];
    let indices = [baseline_index, candidate_index];
    let scores = parallel_map_with_decision(&indices, decision, |worker_decision, index| {
        let evaluation = &evaluations[*index];
        let first = goal_distribution_split_projection(
            observation,
            worker_decision,
            neutral,
            evaluation,
            rollouts_per_half[0],
            0,
        );
        let second = goal_distribution_split_projection(
            observation,
            worker_decision,
            neutral,
            evaluation,
            rollouts_per_half[1],
            rollouts_per_half[0],
        );
        first.zip(second).map(|(first, second)| {
            let (first_success, first_catastrophe) =
                goal_distribution_probabilities(first, strategy);
            let (second_success, second_catastrophe) =
                goal_distribution_probabilities(second, strategy);
            GoalDistributionSplitScore {
                index: *index,
                success_probability: [first_success, second_success],
                deal_in_probability: [first.deal_in, second.deal_in],
                catastrophe_probability: [first_catastrophe, second_catastrophe],
            }
        })
    })
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    let baseline = scores
        .iter()
        .find(|score| score.index == baseline_index)
        .copied()?;
    let candidate = scores
        .iter()
        .find(|score| score.index == candidate_index)
        .copied()?;
    let probability_gain = match strategy.objective {
        StrategicObjective::ProtectPlacement => [
            baseline.catastrophe_probability[0] - candidate.catastrophe_probability[0],
            baseline.catastrophe_probability[1] - candidate.catastrophe_probability[1],
        ],
        _ => [
            candidate.success_probability[0] - baseline.success_probability[0],
            candidate.success_probability[1] - baseline.success_probability[1],
        ],
    };
    let minimum_half_gain =
        configured_number(GOAL_DISTRIBUTION_CONSENSUS_MIN_GAIN_ENV, 0.0, 0.0, 0.25);
    let supported = goal_distribution_split_consensus_is_supported(
        baseline_index != candidate_index,
        probability_gain,
        minimum_half_gain,
    );
    Some(GoalDistributionConsensus {
        baseline,
        candidate,
        probability_gain,
        minimum_half_gain,
        rollouts_per_half,
        supported,
    })
}

fn goal_distribution_split_projection(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluation: &ActionEvaluation,
    rollouts: usize,
    sample_offset: usize,
) -> Option<FullCompletionProjection> {
    let projection = match evaluation.action.action_type {
        ActionType::Discard => {
            let local = evaluate_discard(observation, &evaluation.action, neutral, decision);
            let commitment = if is_immediate_post_riichi_discard(observation) && local.shanten == 0
            {
                InitialTenpaiCommitment::Riichi
            } else if local.shanten == 0 {
                InitialTenpaiCommitment::Dama
            } else {
                InitialTenpaiCommitment::Automatic
            };
            full_completion_after_discard_with_commitment_and_sample_offset(
                observation,
                &evaluation.action,
                decision,
                true,
                rollouts,
                commitment,
                sample_offset,
            )
        }
        ActionType::Riichi => {
            let discard = Action::new(
                ActionType::Discard,
                Some(evaluation.macro_discard?),
                Vec::new(),
                Some(observation.player_id),
            );
            full_completion_after_discard_with_commitment_and_sample_offset(
                observation,
                &discard,
                decision,
                false,
                rollouts,
                InitialTenpaiCommitment::Riichi,
                sample_offset,
            )
        }
        ActionType::Pass => full_completion_after_pass_with_sample_offset(
            observation,
            decision,
            rollouts,
            sample_offset,
        ),
        ActionType::Chi | ActionType::Pon => {
            let projected = observation_after_open_call(observation, &evaluation.action)?;
            let discard = Action::new(
                ActionType::Discard,
                Some(evaluation.macro_discard?),
                Vec::new(),
                Some(observation.player_id),
            );
            full_completion_after_discard_with_commitment_and_sample_offset(
                &projected,
                &discard,
                decision,
                true,
                rollouts,
                InitialTenpaiCommitment::Automatic,
                sample_offset,
            )
        }
        _ => return None,
    };
    terminal_distribution_is_valid(projection).then_some(projection)
}

fn goal_distribution_split_consensus_is_supported(
    changes_action: bool,
    probability_gain: [f64; 2],
    minimum_half_gain: f64,
) -> bool {
    changes_action
        && probability_gain
            .into_iter()
            .all(|gain| gain.is_finite() && gain + 1.0e-9 >= minimum_half_gain)
}

fn goal_distribution_risk_is_pareto_safe(
    candidate_deal_in: f64,
    candidate_catastrophe: f64,
    baseline_deal_in: f64,
    baseline_catastrophe: f64,
    maximum_increase: f64,
) -> bool {
    candidate_deal_in.is_finite()
        && candidate_catastrophe.is_finite()
        && candidate_deal_in <= baseline_deal_in + maximum_increase + 1.0e-9
        && candidate_catastrophe <= baseline_catastrophe + maximum_increase + 1.0e-9
}

fn goal_distribution_probabilities(
    projection: FullCompletionProjection,
    strategy: StrategicPolicy,
) -> (f64, f64) {
    let success = match strategy.objective {
        StrategicObjective::Balanced => projection.win(),
        StrategicObjective::ProtectPlacement => {
            (1.0 - projection.deal_in_rank_loss).clamp(0.0, 1.0)
        }
        StrategicObjective::FastRankUp => projection.placement_gain_by_win,
        StrategicObjective::BuildRequiredValue => match strategy.direct_ron_points {
            Some(required) if required > 12_000 => projection.win_haneman_or_more,
            Some(required) if required > 7_700 => projection.win_mangan_or_more,
            Some(required) if required > 3_900 => projection.win_mangan_or_more,
            Some(_) => projection.win_3900_or_more,
            None => projection.win_mangan_or_more,
        },
        StrategicObjective::RecoverRawScore => {
            projection.win_mangan_or_more + projection.win_haneman_or_more * 0.50
        }
    }
    .clamp(0.0, 1.0);
    (success, projection.deal_in_rank_loss.clamp(0.0, 1.0))
}

fn goal_distribution_replacement_is_supported(
    changes_action: bool,
    probability_gain: f64,
    expected_regret: f64,
    minimum_probability_gain: f64,
    maximum_expected_regret: f64,
) -> bool {
    changes_action
        && probability_gain.is_finite()
        && expected_regret.is_finite()
        && probability_gain + 1.0e-9 >= minimum_probability_gain
        && expected_regret <= maximum_expected_regret + 1.0e-9
}

/// H137 is a one-decision public-belief re-solve inspired by imperfect-
/// information game search.  The current structured hand read and an
/// exchangeable-hidden-state baseline evaluate the same legal action set.
/// Selection minimizes maximum regret across those two support points, then
/// mean regret.  The four-player game is not treated as two-player zero-sum,
/// so this is deliberately described as a robust root approximation rather
/// than CFR or a Nash-equilibrium solver.
///
/// Unlike the H134/H135 risk edits, this comparator owns the final action
/// boundary and may compare discard, riichi/dama, call, and pass whenever both
/// belief branches expose the same normalized terminal action. Lower-
/// confidence transition estimates (kan/abortive draw/kita) are excluded until
/// they share that terminal vocabulary.
fn public_belief_minimax_regret_override(
    observation: &Observation,
    actions: &[Action],
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    style: StyleProfile,
    current_evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(PUBLIC_BELIEF_REGRET_ENV).as_deref() != Some("two-support-minimax-v1") {
        return selected;
    }
    let Some(selected_evaluation) = current_evaluations.get(selected) else {
        return selected;
    };
    if selected_evaluation.projection.is_none() {
        return selected;
    }

    let public_decision = decision.fork_for_public_only_belief(observation);
    let draw_decision = actions
        .iter()
        .any(|action| action.action_type == ActionType::Discard);
    let public_evaluations = if draw_decision {
        evaluate_draw_actions(observation, actions, &public_decision, neutral, style)
    } else {
        evaluate_response_actions(observation, actions, &public_decision, neutral, style)
    };
    let mut matched = current_evaluations
        .iter()
        .enumerate()
        .filter(|(_, evaluation)| {
            evaluation.eligible_for_selection
                && evaluation
                    .projection
                    .is_some_and(terminal_distribution_is_valid)
                && evaluation.total_utility.is_finite()
        })
        .filter_map(|(current_index, current)| {
            public_evaluations
                .iter()
                .enumerate()
                .find(|(_, public)| {
                    public.eligible_for_selection
                        && public
                            .projection
                            .is_some_and(terminal_distribution_is_valid)
                        && public.total_utility.is_finite()
                        && public.action == current.action
                        && public.macro_discard == current.macro_discard
                })
                .map(|(public_index, public)| {
                    (
                        current_index,
                        public_index,
                        current.total_utility,
                        public.total_utility,
                    )
                })
        })
        .collect::<Vec<_>>();
    if matched.len() < 2 || !matched.iter().any(|(index, ..)| *index == selected) {
        return selected;
    }
    let best_posterior = matched
        .iter()
        .map(|(_, _, utility, _)| *utility)
        .max_by(f64::total_cmp)
        .unwrap_or(f64::NEG_INFINITY);
    let best_public_only = matched
        .iter()
        .map(|(_, _, _, utility)| *utility)
        .max_by(f64::total_cmp)
        .unwrap_or(f64::NEG_INFINITY);
    let scores = matched
        .drain(..)
        .map(
            |(current_index, public_index, posterior_utility, public_only_utility)| {
                PublicBeliefRegretScore {
                    current_index,
                    public_index,
                    posterior_utility,
                    public_only_utility,
                    posterior_regret: (best_posterior - posterior_utility).max(0.0),
                    public_only_regret: (best_public_only - public_only_utility).max(0.0),
                }
            },
        )
        .collect::<Vec<_>>();
    let Some(baseline) = scores
        .iter()
        .find(|score| score.current_index == selected)
        .copied()
    else {
        return selected;
    };
    let Some(best) = scores.iter().copied().min_by(|left, right| {
        left.worst_regret()
            .total_cmp(&right.worst_regret())
            .then_with(|| left.mean_regret().total_cmp(&right.mean_regret()))
            .then_with(|| right.posterior_utility.total_cmp(&left.posterior_utility))
            .then_with(|| {
                current_evaluations[left.current_index]
                    .action
                    .repr()
                    .cmp(&current_evaluations[right.current_index].action.repr())
            })
    }) else {
        return selected;
    };
    let minimum_gain = configured_number(PUBLIC_BELIEF_REGRET_MIN_GAIN_ENV, 50.0, 0.0, 5_000.0);
    let maximum_posterior_regret = configured_number(
        "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_PUBLIC_BELIEF_MAX_POSTERIOR_REGRET",
        1_000.0,
        0.0,
        5_000.0,
    );
    let worst_regret_gain = baseline.worst_regret() - best.worst_regret();
    let changes_action = current_evaluations[best.current_index].action
        != selected_evaluation.action
        || current_evaluations[best.current_index].macro_discard
            != selected_evaluation.macro_discard;
    let applied = public_belief_replacement_is_supported(
        changes_action,
        worst_regret_gain,
        best.posterior_regret,
        minimum_gain,
        maximum_posterior_regret,
    );
    if changes_action && configuration_value(PUBLIC_BELIEF_REGRET_AUDIT_ENV).as_deref() == Some("1")
    {
        let chosen = &current_evaluations[best.current_index];
        let public_chosen = &public_evaluations[best.public_index];
        eprintln!(
            "ORBIT_PUBLIC_BELIEF_REGRET {}",
            serde_json::json!({
                "schemaVersion": 1,
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[usize::from(observation.player_id)].len(),
                "baselineAction": selected_evaluation.action.to_mjai(),
                "baselineMacroDiscard": selected_evaluation.macro_discard.map(tid_to_mjai),
                "selectedAction": chosen.action.to_mjai(),
                "selectedMacroDiscard": chosen.macro_discard.map(tid_to_mjai),
                "baselinePosteriorUtility": baseline.posterior_utility,
                "baselinePublicOnlyUtility": baseline.public_only_utility,
                "selectedPosteriorUtility": best.posterior_utility,
                "selectedPublicOnlyUtility": best.public_only_utility,
                "baselinePosteriorRegret": baseline.posterior_regret,
                "baselinePublicOnlyRegret": baseline.public_only_regret,
                "selectedPosteriorRegret": best.posterior_regret,
                "selectedPublicOnlyRegret": best.public_only_regret,
                "baselineWorstRegret": baseline.worst_regret(),
                "selectedWorstRegret": best.worst_regret(),
                "worstRegretGain": worst_regret_gain,
                "minimumWorstRegretGain": minimum_gain,
                "maximumPosteriorRegret": maximum_posterior_regret,
                "baselinePosteriorTerminal": selected_evaluation.projection.map(terminal_risk_audit),
                "baselinePublicOnlyTerminal": public_evaluations[baseline.public_index]
                    .projection
                    .map(terminal_risk_audit),
                "posteriorTerminal": chosen.projection.map(terminal_risk_audit),
                "publicOnlyTerminal": public_chosen.projection.map(terminal_risk_audit),
                "applied": applied,
                "scope": if draw_decision { "draw-riichi-dama" } else { "call-pass" },
                "reason": "構造化手読みと交換可能な残り枚数モデルの最大後悔を最小化",
            })
        );
    }
    if applied {
        best.current_index
    } else {
        selected
    }
}

fn public_belief_replacement_is_supported(
    changes_action: bool,
    worst_regret_gain: f64,
    posterior_regret: f64,
    minimum_gain: f64,
    maximum_posterior_regret: f64,
) -> bool {
    changes_action
        && worst_regret_gain.is_finite()
        && posterior_regret.is_finite()
        && worst_regret_gain + 1.0e-9 >= minimum_gain
        && posterior_regret <= maximum_posterior_regret + 1.0e-9
}

/// H135 is a discard-only counterfactual over the frozen Level 5 decision.
///
/// The ordinary policy first resolves every action family. Only when that
/// winner is a discard do we re-evaluate its already-confirmed discard
/// shortlist with one mutually-exclusive terminal model. The model holds the
/// calibrated opponent hand-end mass fixed and reallocates it between direct
/// deal-in and another player's win. Calls, pass, riichi, dama and kan are not
/// rescored, so a risk-model experiment cannot silently cross an action-family
/// boundary as H134 did.
fn discard_competing_risk_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    style: StyleProfile,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(DISCARD_COMPETING_RISK_ENV).as_deref() != Some("mass-preserving-v1") {
        return selected;
    }
    let Some(selected_evaluation) = evaluations.get(selected) else {
        return selected;
    };
    let player = usize::from(observation.player_id);
    let opponent_riichi = observation
        .riichi_declared
        .iter()
        .enumerate()
        .any(|(seat, declared)| seat != player && *declared);
    if !discard_competing_risk_scope_allows(
        selected_evaluation.action.action_type,
        observation.riichi_declared[player],
        opponent_riichi,
    ) {
        return selected;
    }

    let selected_local =
        evaluate_discard(observation, &selected_evaluation.action, neutral, decision);
    if !(-1..=4).contains(&selected_local.shanten) {
        return selected;
    }
    let candidates = evaluations
        .iter()
        .enumerate()
        .filter(|(_, evaluation)| {
            evaluation.eligible_for_selection
                && evaluation.action.action_type == ActionType::Discard
                && evaluation.projection.is_some()
        })
        .filter_map(|(index, evaluation)| {
            let local = evaluate_discard(observation, &evaluation.action, neutral, decision);
            (local.shanten == selected_local.shanten).then_some((index, local))
        })
        .collect::<Vec<_>>();
    if candidates.len() < 2 {
        return selected;
    }

    let rollouts = full_completion_rollout_count(decision);
    let projected = parallel_map_with_decision(&candidates, decision, |worker_decision, task| {
        let (index, local) = *task;
        let evaluation = &evaluations[index];
        let commitment = if local.shanten == 0 {
            InitialTenpaiCommitment::Dama
        } else {
            InitialTenpaiCommitment::Automatic
        };
        let projection = full_completion_after_discard_with_commitment_and_sample_offset_and_risk(
            observation,
            &evaluation.action,
            worker_decision,
            true,
            rollouts,
            commitment,
            0,
            TerminalRiskAllocation::DiscardCompetingRiskV1,
        );
        let base = unified_match_utility(
            observation,
            &evaluation.action,
            worker_decision,
            projection,
            false,
        );
        let uncertainty = robust_uncertainty_terms(
            evaluation.action.action_type,
            "discard-competing-risk-v1",
            projection,
            rollouts,
        )
        .total();
        let style_adjustment = style_terms(style, evaluation.action.action_type, projection)
            .total()
            .clamp(-style.ev_budget(), style.ev_budget());

        let policy = base - uncertainty
            + evaluation.transition_regularization
            + evaluation.call_sequence_adjustment
            + evaluation.defensive_preparation_adjustment
            + evaluation.early_defense_adjustment;
        (index, projection, policy, policy + style_adjustment)
    });
    let Some(baseline) = projected.iter().find(|(index, ..)| *index == selected) else {
        return selected;
    };
    if !terminal_distribution_is_valid(baseline.1) {
        return selected;
    }
    let Some(best) = projected
        .iter()
        .filter(|(_, projection, ..)| terminal_distribution_is_valid(*projection))
        .max_by(|left, right| {
            left.3
                .total_cmp(&right.3)
                .then_with(|| left.2.total_cmp(&right.2))
                .then_with(|| right.0.cmp(&left.0))
        })
    else {
        return selected;
    };
    let minimum_gain = configured_number(DISCARD_COMPETING_RISK_MIN_GAIN_ENV, 150.0, 0.0, 2_000.0);
    let proposed_gain = best.3 - baseline.3;
    let applied = best.0 != selected && proposed_gain > minimum_gain + 1.0e-9;
    if best.0 != selected
        && configuration_value(DISCARD_COMPETING_RISK_AUDIT_ENV).as_deref() == Some("1")
    {
        eprintln!(
            "ORBIT_DISCARD_COMPETING_RISK {}",
            serde_json::json!({
                "schemaVersion": 1,
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[player].len(),
                "baselineAction": selected_evaluation.action.to_mjai(),
                "selectedAction": evaluations[best.0].action.to_mjai(),
                "baselineReturn": baseline.3,
                "selectedReturn": best.3,
                "proposedReturnGain": proposed_gain,
                "minimumReturnGain": minimum_gain,
                "applied": applied,
                "baselineTerminal": terminal_risk_audit(baseline.1),
                "selectedTerminal": terminal_risk_audit(best.1),
                "terminalTotalPreserved": (baseline.1.terminal_total() - 1.0).abs() <= 1.0e-9
                    && (best.1.terminal_total() - 1.0).abs() <= 1.0e-9,
                "scope": "discard-to-discard-only",
                "reason": "他家終局総量を増やさず、即時放銃と他家和了を競合事象として一度だけ配分",
            })
        );
    }
    if applied { best.0 } else { selected }
}

fn discard_competing_risk_scope_allows(
    selected_action_type: ActionType,
    self_riichi: bool,
    opponent_riichi: bool,
) -> bool {
    selected_action_type == ActionType::Discard && !self_riichi && !opponent_riichi
}

fn terminal_risk_audit(projection: FullCompletionProjection) -> serde_json::Value {
    serde_json::json!({
        "selfWin": projection.win(),
        "conditionalWinPoints": projection.conditional_win_value * 100.0,
        "expectedWinPoints": projection.expected_win_value * 100.0,
        "dealIn": projection.deal_in,
        "otherWin": projection.other_win,
        "exhaustiveDraw": projection.exhaustive_tenpai + projection.exhaustive_noten,
        "dealInRankLoss": projection.deal_in_rank_loss,
        "total": projection.terminal_total(),
    })
}

fn terminal_distribution_is_valid(projection: FullCompletionProjection) -> bool {
    projection.terminal_total().is_finite() && (projection.terminal_total() - 1.0).abs() <= 1.0e-6
}

#[derive(Clone, Copy, Debug)]
struct SplitSampleReturn {
    index: usize,
    first: f64,
    second: f64,
}

impl SplitSampleReturn {
    fn mean(self) -> f64 {
        (self.first + self.second) * 0.5
    }

    fn lower(self) -> f64 {
        self.first.min(self.second)
    }
}

/// H136 checks whether a close discard replacement survives two disjoint
/// halves of the same rollout budget. It does not use the realized wall or a
/// Mortal action. The mean must be non-worse and the lower half-return must
/// improve, turning a close expected-return tie into an explicit lower-tail
/// preference rather than claiming that both halves agree on the direction.
fn discard_rollout_consensus_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    style: StyleProfile,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(DISCARD_ROLLOUT_CONSENSUS_ENV).as_deref() != Some("two-half-min-v1") {
        return selected;
    }
    let Some(selected_evaluation) = evaluations.get(selected) else {
        return selected;
    };
    let player = usize::from(observation.player_id);
    if selected_evaluation.action.action_type != ActionType::Discard
        || observation.riichi_declared[player]
    {
        return selected;
    }
    let candidates = evaluations
        .iter()
        .enumerate()
        .filter(|(_, evaluation)| {
            evaluation.eligible_for_selection
                && evaluation.action.action_type == ActionType::Discard
                && evaluation
                    .projection
                    .is_some_and(terminal_distribution_is_valid)
        })
        .collect::<Vec<_>>();
    if candidates.len() < 2 || !candidates.iter().any(|(index, _)| *index == selected) {
        return selected;
    }

    let total_rollouts = full_completion_rollout_count(decision).max(32);
    let first_rollouts = total_rollouts / 2;
    let second_rollouts = total_rollouts - first_rollouts;
    let scores = parallel_map_with_decision(&candidates, decision, |worker_decision, task| {
        let (index, evaluation) = *task;
        let local = evaluate_discard(observation, &evaluation.action, neutral, worker_decision);
        let commitment = if local.shanten == 0 {
            InitialTenpaiCommitment::Dama
        } else {
            InitialTenpaiCommitment::Automatic
        };
        let evaluate_half = |rollouts, offset| {
            let projection = full_completion_after_discard_with_commitment_and_sample_offset(
                observation,
                &evaluation.action,
                worker_decision,
                true,
                rollouts,
                commitment,
                offset,
            );
            terminal_distribution_is_valid(projection).then(|| {
                post_selection_return(
                    observation,
                    worker_decision,
                    style,
                    evaluation,
                    projection,
                    rollouts,
                    "discard-rollout-consensus-v1",
                )
            })
        };
        evaluate_half(first_rollouts, 0)
            .zip(evaluate_half(second_rollouts, first_rollouts))
            .map(|(first, second)| SplitSampleReturn {
                index,
                first,
                second,
            })
    })
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    let Some(baseline) = scores.iter().find(|score| score.index == selected).copied() else {
        return selected;
    };
    let Some(best) = scores.iter().copied().max_by(|left, right| {
        left.lower()
            .total_cmp(&right.lower())
            .then_with(|| left.mean().total_cmp(&right.mean()))
            .then_with(|| right.index.cmp(&left.index))
    }) else {
        return selected;
    };
    let minimum_gain =
        configured_number(DISCARD_ROLLOUT_CONSENSUS_MIN_GAIN_ENV, 50.0, 0.0, 2_000.0);
    let lower_gain = best.lower() - baseline.lower();
    let mean_gain = best.mean() - baseline.mean();
    let applied = split_sample_replacement_is_supported(
        best.index != selected,
        lower_gain,
        mean_gain,
        minimum_gain,
    );
    if best.index != selected
        && configuration_value(DISCARD_ROLLOUT_CONSENSUS_AUDIT_ENV).as_deref() == Some("1")
    {
        eprintln!(
            "ORBIT_DISCARD_ROLLOUT_CONSENSUS {}",
            serde_json::json!({
                "schemaVersion": 1,
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[player].len(),
                "baselineAction": selected_evaluation.action.to_mjai(),
                "selectedAction": evaluations[best.index].action.to_mjai(),
                "baselineHalfReturns": [baseline.first, baseline.second],
                "selectedHalfReturns": [best.first, best.second],
                "lowerReturnGain": lower_gain,
                "meanReturnGain": mean_gain,
                "minimumLowerReturnGain": minimum_gain,
                "applied": applied,
                "scope": "discard-to-discard-only",
                "reason": "48 rollout二群の平均returnを落とさず、悪い側の半群returnを改善",
            })
        );
    }
    if applied { best.index } else { selected }
}

/// H141 imports the quiescence-search fallback used in chess-like engines:
/// a stochastic deep search may replace the static evaluator only when that
/// replacement remains preferable in two disjoint rollout samples. Unlike
/// H136, the static candidate is evaluated even when the 32-rollout shortlist
/// excluded it, which directly tests shortlist/model exploitation.
fn quiescence_fallback_override(
    observation: &Observation,
    actions: &[Action],
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    style: StyleProfile,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    let mode = configuration_value(QUIESCENCE_FALLBACK_ENV);
    if !matches!(
        mode.as_deref(),
        Some("static-two-half-v1" | "static-tactical-two-half-v2")
    ) {
        return selected;
    }
    let Some(selected_evaluation) = evaluations.get(selected) else {
        return selected;
    };
    let player = usize::from(observation.player_id);
    if selected_evaluation.action.action_type != ActionType::Discard
        || observation.riichi_declared[player]
    {
        return selected;
    }
    if mode.as_deref() == Some("static-tactical-two-half-v2")
        && observation.discards[player].len() < 6
        && !has_immediate_threat(observation)
        && !has_public_discard_threat(observation)
    {
        return selected;
    }

    let mut static_discards = actions
        .iter()
        .filter(|action| action.action_type == ActionType::Discard)
        .map(|action| {
            (
                action,
                evaluate_discard(observation, action, neutral, decision),
            )
        })
        .collect::<Vec<_>>();
    apply_two_step_progress_adjustment(observation, &mut static_discards);
    let Some((static_action, _)) =
        static_discards
            .iter()
            .max_by(|(left_action, left), (right_action, right)| {
                compare_discard_evaluations(
                    observation,
                    left_action,
                    *left,
                    right_action,
                    *right,
                    false,
                )
            })
    else {
        return selected;
    };
    let Some(static_index) = evaluations.iter().position(|evaluation| {
        evaluation.action.action_type == ActionType::Discard
            && evaluation.action.repr() == static_action.repr()
            && evaluation
                .projection
                .is_some_and(terminal_distribution_is_valid)
    }) else {
        return selected;
    };
    if static_index == selected {
        return selected;
    }

    let sample_rollouts = configured_number(
        "RIICHI_ORBIT_BENCHMARK_EXPLAINABLE_UNIFIED_QUIESCENCE_FALLBACK_ROLLOUTS",
        64.0,
        32.0,
        160.0,
    ) as usize;
    let first_rollouts = sample_rollouts / 2;
    let second_rollouts = sample_rollouts - first_rollouts;
    let tasks = [selected, static_index];
    let scores = parallel_map_with_decision(&tasks, decision, |worker_decision, index| {
        let evaluation = &evaluations[*index];
        let local = evaluate_discard(observation, &evaluation.action, neutral, worker_decision);
        let commitment = if local.shanten == 0 {
            InitialTenpaiCommitment::Dama
        } else {
            InitialTenpaiCommitment::Automatic
        };
        let evaluate_half = |rollouts, offset| {
            let projection = full_completion_after_discard_with_commitment_and_sample_offset(
                observation,
                &evaluation.action,
                worker_decision,
                true,
                rollouts,
                commitment,
                offset,
            );
            terminal_distribution_is_valid(projection).then(|| {
                post_selection_return(
                    observation,
                    worker_decision,
                    style,
                    evaluation,
                    projection,
                    rollouts,
                    "quiescence-static-two-half-v1",
                )
            })
        };
        evaluate_half(first_rollouts, 0)
            .zip(evaluate_half(second_rollouts, first_rollouts))
            .map(|(first, second)| SplitSampleReturn {
                index: *index,
                first,
                second,
            })
    })
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();
    let Some(search) = scores.iter().find(|score| score.index == selected).copied() else {
        return selected;
    };
    let Some(static_score) = scores
        .iter()
        .find(|score| score.index == static_index)
        .copied()
    else {
        return selected;
    };
    let minimum_gain = configured_number(QUIESCENCE_FALLBACK_MIN_GAIN_ENV, 50.0, 0.0, 2_000.0);
    let lower_gain = static_score.lower() - search.lower();
    let mean_gain = static_score.mean() - search.mean();
    let applied = lower_gain >= minimum_gain && mean_gain >= 0.0;
    if configuration_value(QUIESCENCE_FALLBACK_AUDIT_ENV).as_deref() == Some("1") {
        eprintln!(
            "ORBIT_QUIESCENCE_FALLBACK {}",
            serde_json::json!({
                "schemaVersion": 1,
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[player].len(),
                "searchAction": selected_evaluation.action.to_mjai(),
                "staticAction": evaluations[static_index].action.to_mjai(),
                "searchHalfReturns": [search.first, search.second],
                "staticHalfReturns": [static_score.first, static_score.second],
                "lowerReturnGain": lower_gain,
                "meanReturnGain": mean_gain,
                "minimumLowerReturnGain": minimum_gain,
                "sampleRollouts": sample_rollouts,
                "staticWasEligible": evaluations[static_index].eligible_for_selection,
                "applied": applied,
                "mode": mode,
                "reason": "深い探索と静的評価が不一致の時だけ、独立二群で静的手の下側returnを再確認",
            })
        );
    }
    if applied { static_index } else { selected }
}

fn post_selection_return(
    observation: &Observation,
    decision: &CpuDecisionContext,
    style: StyleProfile,
    evaluation: &ActionEvaluation,
    projection: FullCompletionProjection,
    rollouts: usize,
    source: &'static str,
) -> f64 {
    let base = unified_match_utility(observation, &evaluation.action, decision, projection, false);
    let uncertainty =
        robust_uncertainty_terms(evaluation.action.action_type, source, projection, rollouts)
            .total();
    let style_adjustment = style_terms(style, evaluation.action.action_type, projection)
        .total()
        .clamp(-style.ev_budget(), style.ev_budget());

    base - uncertainty
        + evaluation.transition_regularization
        + evaluation.call_sequence_adjustment
        + evaluation.defensive_preparation_adjustment
        + evaluation.early_defense_adjustment
        + style_adjustment
}

fn split_sample_replacement_is_supported(
    different_action: bool,
    lower_gain: f64,
    mean_gain: f64,
    minimum_gain: f64,
) -> bool {
    different_action && lower_gain > minimum_gain + 1.0e-9 && mean_gain >= -1.0e-9
}

/// H118 treats push/fold as a state transition rather than a tile-danger
/// threshold. A locally riskier discard may replace the selected fold only
/// when it advances the hand, preserves a next-turn escape route, and the
/// common terminal model predicts a material win gain without additional
/// deal-in or placement-loss probability. This prevents the local transition
/// regularizer from counting the same defensive evidence twice.
///
/// Mortal actions and Q values are never consumed. Product mode keeps the
/// research switch disabled until the complete evaluation funnel passes.
fn retreat_preserving_push_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(PUSH_BUDGET_ENV).as_deref() != Some("outcome-pareto-v1")
        || observation.tiles_remaining < 16
    {
        return selected;
    }
    let player = usize::from(observation.player_id);
    let riichi_targets = observation
        .riichi_declared
        .iter()
        .enumerate()
        .filter(|(seat, declared)| *seat != player && **declared)
        .map(|(seat, _)| seat)
        .collect::<Vec<_>>();
    if riichi_targets.len() != 1
        || (0..4).any(|target| {
            target != player
                && target != riichi_targets[0]
                && threat_weight(observation, target) > 0.0
        })
        || matches!(
            strategic_policy(&decision.public.match_context).objective,
            StrategicObjective::ProtectPlacement
        )
    {
        return selected;
    }
    let Some(selected_evaluation) = evaluations.get(selected) else {
        return selected;
    };
    let Some(selected_projection) = selected_evaluation.projection else {
        return selected;
    };
    if selected_evaluation.action.action_type != ActionType::Discard {
        return selected;
    }
    let selected_local =
        evaluate_discard(observation, &selected_evaluation.action, neutral, decision);

    let alternative = evaluations
        .iter()
        .enumerate()
        .filter(|(_, evaluation)| evaluation.action.action_type == ActionType::Discard)
        .filter_map(|(index, evaluation)| {
            let projection = evaluation.projection?;
            let local = evaluate_discard(observation, &evaluation.action, neutral, decision);
            let base_gain = evaluation.base_match_utility - selected_evaluation.base_match_utility;
            retreat_preserving_push_candidate_is_eligible(
                selected_local,
                local,
                selected_projection,
                projection,
                base_gain,
            )
            .then_some((index, local, projection, base_gain))
        })
        .max_by(
            |(_, left_local, left_projection, left_gain),
             (_, right_local, right_projection, right_gain)| {
                left_gain
                    .total_cmp(right_gain)
                    .then_with(|| left_projection.win().total_cmp(&right_projection.win()))
                    .then_with(|| right_projection.deal_in.total_cmp(&left_projection.deal_in))
                    .then_with(|| {
                        left_local
                            .safety_reserve
                            .total_cmp(&right_local.safety_reserve)
                    })
            },
        );
    let Some((alternative, local, projection, base_gain)) = alternative else {
        return selected;
    };
    if alternative == selected {
        return selected;
    }
    if configuration_value(PUSH_BUDGET_AUDIT_ENV).as_deref() == Some("1") {
        eprintln!(
            "ORBIT_PUSH_BUDGET {}",
            serde_json::json!({
                "schemaVersion": 1,
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[player].len(),
                "tilesRemaining": observation.tiles_remaining,
                "baselineAction": selected_evaluation.action.to_mjai(),
                "candidateAction": evaluations[alternative].action.to_mjai(),
                "baselineShanten": selected_local.shanten,
                "candidateShanten": local.shanten,
                "baselineDanger": selected_local.danger,
                "candidateDanger": local.danger,
                "baselineSafetyReserve": selected_local.safety_reserve,
                "candidateSafetyReserve": local.safety_reserve,
                "baselineWinProbability": selected_projection.win(),
                "candidateWinProbability": projection.win(),
                "baselineDealInProbability": selected_projection.deal_in,
                "candidateDealInProbability": projection.deal_in,
                "baselineDealInRankLossProbability": selected_projection.deal_in_rank_loss,
                "candidateDealInRankLossProbability": projection.deal_in_rank_loss,
                "terminalReturnGainPoints": base_gain,
                "localTransitionPenaltyPoints": evaluations[alternative].transition_regularization,
                "reason": "攻撃進行があり、次巡の退路を残し、終局予測で和了増・放銃非悪化",
            })
        );
    }
    alternative
}

fn retreat_preserving_push_candidate_is_eligible(
    selected: DiscardEvaluation,
    candidate: DiscardEvaluation,
    selected_projection: FullCompletionProjection,
    candidate_projection: FullCompletionProjection,
    base_gain: f64,
) -> bool {
    let advances = candidate.shanten < selected.shanten
        || (candidate.shanten == selected.shanten
            && candidate.ukeire >= selected.ukeire.saturating_add(4));
    let preserves_retreat = candidate.safety_reserve >= 25.0
        && candidate.safety_reserve + 5.0 >= selected.safety_reserve;
    advances
        && candidate.shanten <= 1
        && candidate.danger > selected.danger + 1.0
        && candidate.danger <= 45.0
        && preserves_retreat
        && base_gain >= 500.0
        && candidate_projection.win() >= selected_projection.win() + 0.08
        && candidate_projection.deal_in <= selected_projection.deal_in + 0.005
        && candidate_projection.deal_in_rank_loss <= selected_projection.deal_in_rank_loss + 0.002
}

/// H117 rejection-screen rule for one narrowly observed push/fold miss.
///
/// Mortal is not consulted here.  The override is expressed entirely in
/// Orbit's public concepts: one riichi threat, a current genbutsu-like
/// one-shanten choice, one bounded-risk discard that immediately reaches
/// tenpai, enough wall, and no placement-protection objective.  Product mode
/// keeps this disabled until fresh Orbit-only and Mortal play both pass.
fn immediate_tenpai_push_override(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
    selected: usize,
) -> usize {
    if configuration_value(TENPAI_PUSH_ENV).as_deref() != Some("single-riichi-v1")
        || observation.tiles_remaining < 24
    {
        return selected;
    }
    let player = usize::from(observation.player_id);
    let riichi_targets = observation
        .riichi_declared
        .iter()
        .enumerate()
        .filter(|(seat, declared)| *seat != player && **declared)
        .map(|(seat, _)| seat)
        .collect::<Vec<_>>();
    if riichi_targets.len() != 1
        || (0..4).any(|target| {
            target != player
                && target != riichi_targets[0]
                && threat_weight(observation, target) > 0.0
        })
        || matches!(
            strategic_policy(&decision.public.match_context).objective,
            StrategicObjective::ProtectPlacement
        )
    {
        return selected;
    }
    let Some(selected_evaluation) = evaluations.get(selected) else {
        return selected;
    };
    if selected_evaluation.action.action_type != ActionType::Discard {
        return selected;
    }
    let selected_local =
        evaluate_discard(observation, &selected_evaluation.action, neutral, decision);
    let selected_is_safe_one_shanten = selected_local.shanten == 1 && selected_local.danger <= 1.0;
    if !selected_is_safe_one_shanten {
        return selected;
    }

    let alternative = evaluations
        .iter()
        .enumerate()
        .filter(|(_, evaluation)| evaluation.action.action_type == ActionType::Discard)
        .filter_map(|(index, evaluation)| {
            let local = evaluate_discard(observation, &evaluation.action, neutral, decision);
            tenpai_push_candidate_is_eligible(selected_local, local).then_some((index, local))
        })
        .max_by(|(_, left), (_, right)| {
            left.utility
                .total_cmp(&right.utility)
                .then_with(|| right.danger.total_cmp(&left.danger))
                .then_with(|| left.ukeire.cmp(&right.ukeire))
        });
    let Some((alternative, local)) = alternative else {
        return selected;
    };
    if alternative == selected {
        return selected;
    }
    if configuration_value(AUDIT_ENV).as_deref() == Some("1") {
        eprintln!(
            "ORBIT_TENPAI_PUSH {}",
            serde_json::json!({
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[player].len(),
                "tilesRemaining": observation.tiles_remaining,
                "baselineAction": selected_evaluation.action.to_mjai(),
                "candidateAction": evaluations[alternative].action.to_mjai(),
                "baselineShanten": selected_local.shanten,
                "candidateShanten": local.shanten,
                "candidateDanger": local.danger,
                "candidateValue": local.value,
                "candidateUkeire": local.ukeire,
                "localUtilitySacrifice": (selected_local.utility - local.utility).max(0.0),
            })
        );
    }
    alternative
}

fn tenpai_push_candidate_is_eligible(
    selected: DiscardEvaluation,
    candidate: DiscardEvaluation,
) -> bool {
    candidate.shanten == 0
        && candidate.ukeire >= 2
        && candidate.danger > selected.danger + 1.0
        && candidate.danger <= 40.0
        && candidate.value >= 24.0
        && candidate.utility + 30.0 >= selected.utility
}

fn projection_parallelism(item_count: usize, decision: &CpuDecisionContext) -> usize {
    let product_max = decision
        .capabilities
        .terminal_projection_parallelism
        .clamp(1, PRODUCT_MAX_PARALLELISM);
    let configured = configuration_value(PARALLELISM_ENV)
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(product_max)
        .clamp(1, product_max);
    let available = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1);
    configured.min(available).min(item_count.max(1))
}

fn parallel_map_with_decision<T, R, F>(
    items: &[T],
    decision: &CpuDecisionContext,
    evaluate: F,
) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&CpuDecisionContext, &T) -> R + Sync,
{
    let worker_count = projection_parallelism(items.len(), decision);
    if worker_count <= 1 || items.len() <= 1 {
        return items.iter().map(|item| evaluate(decision, item)).collect();
    }
    let chunk_size = items.len().div_ceil(worker_count);
    let worker_contexts = (0..items.len().div_ceil(chunk_size))
        .map(|_| decision.fork_for_parallel_projection())
        .collect::<Vec<_>>();
    std::thread::scope(|scope| {
        let evaluate = &evaluate;
        worker_contexts
            .into_iter()
            .zip(items.chunks(chunk_size))
            .map(|(worker_decision, chunk)| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|item| evaluate(&worker_decision, item))
                        .collect::<Vec<_>>()
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|handle| handle.join().expect("H095 projection worker panicked"))
            .collect()
    })
}

fn evaluate_draw_projection_task(
    observation: &Observation,
    decision: &CpuDecisionContext,
    style: StyleProfile,
    rollouts: usize,
    task: &DrawProjectionTask,
) -> ActionEvaluation {
    let projection = full_completion_after_discard_with_commitment(
        observation,
        &task.discard,
        decision,
        task.include_calls,
        rollouts,
        task.commitment,
    );
    let base = unified_match_utility(
        observation,
        &task.discard,
        decision,
        projection,
        task.declares_riichi,
    );
    evaluation_from_projection(
        task.action.clone(),
        task.macro_discard,
        task.source,
        base,
        projection,
        style,
        rollouts,
    )
}

fn evaluate_draw_actions(
    observation: &Observation,
    actions: &[Action],
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    style: StyleProfile,
) -> Vec<ActionEvaluation> {
    let plan = rollout_plan(decision);
    let rollouts = plan.screen;
    let include_calls = true;
    let mut evaluations = Vec::new();
    let mut best_discard_base = f64::NEG_INFINITY;
    let mut seen_discard_variants = [false; 68];
    let mut discard_candidates = Vec::new();
    let immediate_post_riichi = is_immediate_post_riichi_discard(observation);
    for action in actions
        .iter()
        .filter(|action| action.action_type == ActionType::Discard)
    {
        let Some(tile) = action.tile else {
            continue;
        };
        let variant = usize::from(tile / 4) * 2 + usize::from(is_red_five(u32::from(tile)));
        if seen_discard_variants[variant] {
            continue;
        }
        seen_discard_variants[variant] = true;
        let local = evaluate_discard(observation, action, neutral, decision);
        let commitment = if immediate_post_riichi && local.shanten == 0 {
            InitialTenpaiCommitment::Riichi
        } else if local.shanten == 0
            && !observation.riichi_declared[usize::from(observation.player_id)]
        {
            InitialTenpaiCommitment::Dama
        } else {
            InitialTenpaiCommitment::Automatic
        };

        discard_candidates.push((action.clone(), local.shanten, commitment));
    }

    let riichi = actions
        .iter()
        .find(|action| action.action_type == ActionType::Riichi)
        .cloned();
    let constrain_post_riichi_to_live_wait = immediate_post_riichi
        && riichi_live_wait_guard_enabled()
        && discard_candidates.iter().any(|(discard, _, _)| {
            riichi_discard_has_publicly_live_wait(observation, decision, discard)
        });
    let mut tasks = discard_candidates
        .iter()
        .filter(|(discard, _, _)| {
            !(constrain_post_riichi_to_live_wait
                && !riichi_discard_has_publicly_live_wait(observation, decision, discard))
        })
        .map(|(discard, _, commitment)| DrawProjectionTask {
            action: discard.clone(),
            discard: discard.clone(),
            macro_discard: None,
            source: "terminal-discard",
            include_calls,
            commitment: *commitment,
            declares_riichi: false,
        })
        .collect::<Vec<_>>();
    let discard_task_count = tasks.len();
    if let Some(riichi) = riichi.as_ref() {
        tasks.extend(
            discard_candidates
                .iter()
                .filter(|(discard, shanten, _)| {
                    *shanten == 0
                        && (!riichi_live_wait_guard_enabled()
                            || riichi_discard_has_publicly_live_wait(
                                observation,
                                decision,
                                discard,
                            ))
                })
                .map(|(discard, _, _)| DrawProjectionTask {
                    action: riichi.clone(),
                    discard: discard.clone(),
                    macro_discard: discard.tile,
                    source: "terminal-riichi-discard",
                    include_calls: false,
                    commitment: explicit_riichi_commitment(observation),
                    declares_riichi: true,
                }),
        );
    }
    super::shape_graph::prepare(observation, decision, actions);
    let mut projected = parallel_map_with_decision(&tasks, decision, |worker_decision, task| {
        evaluate_draw_projection_task(observation, worker_decision, style, rollouts, task)
    });
    let riichi_evaluations = projected.split_off(discard_task_count);
    for evaluation in projected {
        if !repair_mode_enabled(decision)
            || evaluation
                .projection
                .is_some_and(terminal_distribution_is_valid)
        {
            best_discard_base = best_discard_base.max(evaluation.base_match_utility);
        }
        evaluations.push(evaluation);
    }
    // With calibrated commitment costs, each legal wait is a distinct option.
    // Keep all supported riichi macros through equal confirmation; the old
    // product's single best-base macro is unchanged when this opt-in is off.
    if balance_enabled(decision) {
        evaluations.extend(riichi_evaluations);
    } else if let Some(best_riichi) = riichi_evaluations
        .into_iter()
        .max_by(|left, right| left.base_match_utility.total_cmp(&right.base_match_utility))
    {
        evaluations.push(best_riichi);
    }

    // Kan and abortive-draw projection do not yet expose a complete terminal
    // distribution. Keep them in the common unit through the existing
    // documented transition advantage, explicitly marked as lower confidence.
    // This is auditable and avoids pretending a heuristic is a probability.
    if best_discard_base.is_finite() {
        for action in actions {
            let advantage = match action.action_type {
                ActionType::Ankan | ActionType::Kakan => {
                    kan_evaluation(observation, action, neutral, decision)
                        .map(|value| value.utility * 100.0)
                }
                ActionType::KyushuKyuhai => {
                    let shanten = discard_candidates
                        .iter()
                        .map(|(_, shanten, _)| *shanten)
                        .min()
                        .unwrap_or(4);
                    Some(kyushu_advantage(observation, neutral, shanten) * 100.0)
                }
                ActionType::Kita => Some(100.0),
                _ => None,
            };
            if let Some(advantage) = advantage {
                evaluations.push(evaluation_without_projection(
                    action.clone(),
                    "transition-estimate",
                    best_discard_base + advantage,
                    style,
                ));
            }
        }
    }
    apply_draw_transition_regularization(observation, actions, neutral, decision, &mut evaluations);
    apply_balance(observation, decision, neutral, &mut evaluations);
    if plan.screen < plan.confirmation {
        confirm_draw_shortlist(
            observation,
            actions,
            decision,
            neutral,
            style,
            plan,
            &mut evaluations,
        );
    }
    apply_adaptive_structural_support_guard(observation, &mut evaluations);
    apply_immediate_post_call_safety(observation, neutral, decision, &mut evaluations);
    apply_defensive_preparation(observation, decision, neutral, &mut evaluations);
    apply_early_defense_policy(observation, decision, neutral, &mut evaluations);
    apply_evidence_conditioned_riichi(&mut evaluations, style);
    apply_probability_bounded_riichi_guard(
        observation,
        actions,
        decision,
        neutral,
        &mut evaluations,
    );
    apply_final_leader_dama_guard(observation, &mut evaluations);
    apply_balance(observation, decision, neutral, &mut evaluations);
    evaluations
}

fn explicit_riichi_commitment(observation: &Observation) -> InitialTenpaiCommitment {
    if riichi_response_evidence_policy_enabled() && riichi_response_evidence_scope(observation) {
        InitialTenpaiCommitment::RiichiEvidence
    } else {
        InitialTenpaiCommitment::Riichi
    }
}

/// H215's low-level riichi/dama comparator already requires the primary sample
/// and an independent hidden-wall sample to clear an uncertainty allowance for
/// the unrecovered 1,000-point deposit.  The unified H095 selector used to skip
/// that result and construct a second riichi branch with the product arithmetic
/// mean opponent response.  Apply the same evidence decision to the exact
/// declaration represented by the unified candidate.  A different discard
/// type is left untouched rather than borrowing evidence across waits.
fn apply_probability_bounded_riichi_guard(
    observation: &Observation,
    actions: &[Action],
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &mut [ActionEvaluation],
) {
    if !riichi_response_evidence_policy_enabled() || !riichi_response_evidence_scope(observation) {
        return;
    }
    let evidence = evaluate_riichi_decision(observation, actions, neutral, decision);
    let Some(evidence_tile) = evidence.tenpai_tile else {
        return;
    };
    for evaluation in evaluations.iter_mut().filter(|evaluation| {
        evaluation.action.action_type == ActionType::Riichi
            && evaluation
                .macro_discard
                .is_some_and(|tile| tile / 4 == evidence_tile / 4)
    }) {
        let supported = evidence.choice == RiichiPolicyChoice::Declare;
        if !supported {
            evaluation.eligible_for_selection = false;
        }
    }
}

/// A riichi declaration cannot make a wait live. Exclude only the objectively
/// impossible case where every legal wait is already among the four copies
/// visible in our hand, rivers, melds, or indicators. This intentionally uses
/// public availability rather than the inferred wall share: an unseen tile may
/// be in an opponent hand, but a fifth copy can never exist.
fn riichi_discard_has_publicly_live_wait(
    observation: &Observation,
    decision: &CpuDecisionContext,
    discard: &Action,
) -> bool {
    let Some(discarded) = discard.tile else {
        return false;
    };
    let player = usize::from(observation.player_id);
    let mut concealed = observation.hands[player].clone();
    if let Some(index) = concealed
        .iter()
        .position(|&tile| tile == u32::from(discarded))
    {
        concealed.remove(index);
    } else if let Some(index) = concealed
        .iter()
        .position(|&tile| tile / 4 == u32::from(discarded / 4))
    {
        concealed.remove(index);
    } else {
        return false;
    }
    let concealed = concealed
        .into_iter()
        .filter_map(|tile| u8::try_from(tile).ok())
        .collect();
    HandEvaluator::new(concealed, observation.melds[player].clone())
        .get_waits_u8()
        .into_iter()
        .any(|wait| decision.public.public_remaining(usize::from(wait)) > 0.01)
}

fn riichi_live_wait_guard_enabled() -> bool {
    riichi_live_wait_guard_enabled_for(configuration_value(RIICHI_LIVE_WAIT_GUARD_ENV).as_deref())
}

fn riichi_live_wait_guard_enabled_for(configured: Option<&str>) -> bool {
    // Publicly dead waits are an objective impossibility, not a style choice.
    // Keep one explicit local-benchmark escape hatch for regression replay.
    configured != Some("off-v1")
}

fn is_immediate_post_riichi_discard(observation: &Observation) -> bool {
    observation.drawn_tile.is_some()
        && observation
            .last_public_event()
            .and_then(|event| serde_json::from_str::<serde_json::Value>(event).ok())
            .is_some_and(|event| {
                event.get("type").and_then(serde_json::Value::as_str) == Some("reach")
                    && event.get("actor").and_then(serde_json::Value::as_u64)
                        == Some(u64::from(observation.player_id))
            })
}

fn is_immediate_post_open_call(observation: &Observation) -> bool {
    if observation.drawn_tile.is_some() {
        return false;
    }
    observation
        .last_public_event()
        .and_then(|event| serde_json::from_str::<serde_json::Value>(event).ok())
        .is_some_and(|event| {
            event.get("actor").and_then(serde_json::Value::as_u64)
                == Some(u64::from(observation.player_id))
                && matches!(
                    event.get("type").and_then(serde_json::Value::as_str),
                    Some("chi" | "pon" | "daiminkan")
                )
        })
}

fn apply_immediate_post_call_safety(
    observation: &Observation,
    neutral: CpuPersona,
    decision: &CpuDecisionContext,
    evaluations: &mut [ActionEvaluation],
) {
    if call_sequence_mode() != CallSequenceMode::PostDiscardV1
        || !is_immediate_post_open_call(observation)
        || !has_immediate_threat(observation)
    {
        return;
    }
    let strategy = strategic_policy(&decision.public.match_context);
    let required_reserve = (28.0 + (strategy.axis_weights.safety - 1.0) * 15.0).clamp(22.0, 38.0);
    for evaluation in evaluations
        .iter_mut()
        .filter(|value| value.action.action_type == ActionType::Discard)
    {
        let local = evaluate_discard(observation, &evaluation.action, neutral, decision);
        let terms = CallSequenceTerms {
            immediate_discard_safety: -((local.danger - 35.0).max(0.0) * 10.0).min(700.0),
            post_call_safety_shortfall: -((required_reserve - local.safety_reserve).max(0.0)
                * 12.0)
                .min(720.0),
            ..CallSequenceTerms::default()
        };
        apply_call_sequence_adjustment(evaluation, terms);
    }
}

fn confirm_draw_shortlist(
    observation: &Observation,
    actions: &[Action],
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    style: StyleProfile,
    plan: RolloutPlan,
    evaluations: &mut [ActionEvaluation],
) {
    let mut order = evaluations
        .iter()
        .enumerate()
        .filter(|(_, value)| {
            value.projection.is_some()
                && (!repair_mode_enabled(decision)
                    || value.projection.is_some_and(terminal_distribution_is_valid))
        })
        .map(|(index, value)| (index, value.total_utility, value.policy_utility))
        .collect::<Vec<_>>();
    order.sort_by(|left, right| {
        right
            .1
            .total_cmp(&left.1)
            .then_with(|| right.2.total_cmp(&left.2))
    });
    let mut shortlist = order
        .first()
        .map(|(index, _, _)| vec![*index])
        .unwrap_or_default();
    let close_margin = configured_number(ADAPTIVE_CLOSE_MARGIN_ENV, 800.0, 0.0, 5_000.0);
    if let [best, runner_up, ..] = order.as_slice()
        && best.1 - runner_up.1 <= close_margin
    {
        shortlist.push(runner_up.0);
    }
    if let Some((best_base, _, _)) = order
        .iter()
        .max_by(|left, right| left.2.total_cmp(&right.2))
        && style.ev_budget() > 0.0
        && !shortlist.contains(best_base)
    {
        shortlist.push(*best_base);
    }
    if adaptive_structural_frontier_enabled()
        && !has_immediate_threat(observation)
        && observation.discards[usize::from(observation.player_id)].len() <= 3
    {
        let local = evaluations
            .iter()
            .enumerate()
            .filter(|(_, evaluation)| evaluation.action.action_type == ActionType::Discard)
            .map(|(index, evaluation)| {
                (
                    index,
                    evaluate_discard(observation, &evaluation.action, neutral, decision),
                )
            })
            .collect::<Vec<_>>();
        let best_shanten = local.iter().map(|(_, value)| value.shanten).min();
        let shortlist_preserves_best_shanten = best_shanten.is_some_and(|best_shanten| {
            local
                .iter()
                .any(|(index, value)| shortlist.contains(index) && value.shanten == best_shanten)
        });
        if !shortlist_preserves_best_shanten
            && let Some((structural_index, _)) = local
                .iter()
                .filter(|(_, value)| Some(value.shanten) == best_shanten)
                .max_by(|(left_index, left), (right_index, right)| {
                    left.utility
                        .total_cmp(&right.utility)
                        .then_with(|| left.ukeire.cmp(&right.ukeire))
                        .then_with(|| right_index.cmp(left_index))
                })
            && !shortlist.contains(structural_index)
        {
            shortlist.push(*structural_index);
        }
    }
    if adaptive_supported_fallback_enabled()
        && !has_immediate_threat(observation)
        && observation.discards[usize::from(observation.player_id)].len() <= 3
        && let Some((supported_index, _, _)) = evaluations
            .iter()
            .enumerate()
            .filter(|(_, evaluation)| {
                evaluation.action.action_type == ActionType::Discard
                    && evaluation
                        .projection
                        .is_some_and(terminal_distribution_is_valid)
            })
            .map(|(index, evaluation)| (index, evaluation.total_utility, evaluation.policy_utility))
            .max_by(|left, right| {
                left.1
                    .total_cmp(&right.1)
                    .then_with(|| left.2.total_cmp(&right.2))
                    .then_with(|| right.0.cmp(&left.0))
            })
        && !shortlist.contains(&supported_index)
    {
        shortlist.push(supported_index);
    }
    if adaptive_local_return_frontier_enabled()
        && !has_immediate_threat(observation)
        && observation.discards[usize::from(observation.player_id)].len() <= 3
        && let Some((leader_index, _, _)) = order.first()
        && evaluations[*leader_index]
            .projection
            .is_some_and(terminal_distribution_is_valid)
    {
        let leader_local = evaluate_discard(
            observation,
            &evaluations[*leader_index].action,
            neutral,
            decision,
        );
        if let Some((local_index, _)) = evaluations
            .iter()
            .enumerate()
            .filter(|(_, evaluation)| {
                evaluation.action.action_type == ActionType::Discard
                    && evaluation
                        .projection
                        .is_some_and(terminal_distribution_is_valid)
            })
            .map(|(index, evaluation)| {
                (
                    index,
                    evaluate_discard(observation, &evaluation.action, neutral, decision),
                )
            })
            .filter(|(_, local)| local.shanten == leader_local.shanten)
            .max_by(|(left_index, left), (right_index, right)| {
                left.utility
                    .total_cmp(&right.utility)
                    .then_with(|| left.ukeire.cmp(&right.ukeire))
                    .then_with(|| right_index.cmp(left_index))
            })
            && !shortlist.contains(&local_index)
        {
            shortlist.push(local_index);
        }
    }
    if adaptive_supported_shanten_frontier_enabled()
        && !has_immediate_threat(observation)
        && observation.discards[usize::from(observation.player_id)].len() <= 3
    {
        let local = evaluations
            .iter()
            .enumerate()
            .filter(|(_, evaluation)| {
                evaluation.action.action_type == ActionType::Discard
                    && evaluation
                        .projection
                        .is_some_and(terminal_distribution_is_valid)
            })
            .map(|(index, evaluation)| {
                (
                    index,
                    evaluate_discard(observation, &evaluation.action, neutral, decision),
                )
            })
            .collect::<Vec<_>>();
        if let Some(best_shanten) = local.iter().map(|(_, value)| value.shanten).min() {
            // Far hands are a different search stratum: the locally fastest
            // route and the best 32-rollout return can be different actions.
            // Confirm both representatives for the best shanten and the next
            // supported stratum before comparing them. This keeps a five-
            // shanten action eligible only when the terminal evaluator was
            // explicitly extended to five shanten; an all-zero out-of-domain
            // projection never enters the frontier.
            for target_shanten in best_shanten..=best_shanten.saturating_add(1) {
                let stratum = local
                    .iter()
                    .filter(|(_, value)| value.shanten == target_shanten)
                    .collect::<Vec<_>>();
                let best_return = stratum.iter().max_by(|(left_index, _), (right_index, _)| {
                    evaluations[*left_index]
                        .total_utility
                        .total_cmp(&evaluations[*right_index].total_utility)
                        .then_with(|| right_index.cmp(left_index))
                });
                let best_local =
                    stratum
                        .iter()
                        .max_by(|(left_index, left), (right_index, right)| {
                            left.utility
                                .total_cmp(&right.utility)
                                .then_with(|| left.ukeire.cmp(&right.ukeire))
                                .then_with(|| right_index.cmp(left_index))
                        });
                for representative in [best_return, best_local].into_iter().flatten() {
                    if !shortlist.contains(&representative.0) {
                        shortlist.push(representative.0);
                    }
                }
            }
        }
    }

    // The legacy transition anchor participates in the adaptive shortlist as
    // well as the final score.  Without this bounded addition, a discard that
    // strongly dominates at the public 32-sample terminal screen can be
    // excluded before the 96-sample validation required by H235.  Preserve at
    // most one such same-tenpai candidate; the final override still requires
    // the stricter confirmed thresholds.
    if configuration_value(THREAT_TERMINAL_DOMINANCE_ENV).as_deref() == Some("tenpai-v1")
        && observation
            .riichi_declared
            .iter()
            .enumerate()
            .any(|(player, declared)| player != usize::from(observation.player_id) && *declared)
        && let Some((baseline_index, _, _)) = order.first()
        && let Some(baseline_projection) = evaluations[*baseline_index].projection
    {
        let baseline_local = evaluate_discard(
            observation,
            &evaluations[*baseline_index].action,
            neutral,
            decision,
        );
        if baseline_local.shanten == 0
            && let Some((candidate_index, _)) = evaluations
                .iter()
                .enumerate()
                .filter(|(index, candidate)| {
                    *index != *baseline_index && candidate.action.action_type == ActionType::Discard
                })
                .filter_map(|(index, candidate)| {
                    let projection = candidate.projection?;
                    let local = evaluate_discard(observation, &candidate.action, neutral, decision);
                    (local.shanten == baseline_local.shanten
                        && local.ukeire >= baseline_local.ukeire.saturating_add(2)
                        && candidate.base_match_utility
                            >= evaluations[*baseline_index].base_match_utility + 1_500.0
                        && projection.win() >= baseline_projection.win() + 0.15
                        && projection.deal_in + 0.015 <= baseline_projection.deal_in
                        && projection.deal_in_rank_loss
                            <= baseline_projection.deal_in_rank_loss + 1.0e-9)
                        .then_some((index, candidate.base_match_utility))
                })
                .max_by(|left, right| {
                    left.1
                        .total_cmp(&right.1)
                        .then_with(|| right.0.cmp(&left.0))
                })
            && !shortlist.contains(&candidate_index)
        {
            shortlist.push(candidate_index);
        }
    }

    // Retain at most two graph representatives BEFORE the confirmed terminal
    // comparison. No structural heuristic is added to the point utility.
    for variant in super::shape_graph::representatives(decision) {
        if let Some((index, _)) = evaluations.iter().enumerate().find(|(_, e)| {
            e.action.action_type == ActionType::Discard
                && e.projection.is_some()
                && e.action.tile.is_some_and(|tile| {
                    (tile / 4 * 2 + u8::from(is_red_five(u32::from(tile)))) == variant
                })
        }) && !shortlist.contains(&index)
        {
            shortlist.push(index);
        }
    }
    if repair_mode_enabled(decision) {
        let frontier = evaluations
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                e.action.action_type == ActionType::Discard
                    && e.projection.is_some_and(terminal_distribution_is_valid)
            })
            .map(|(index, e)| {
                let local = evaluate_discard(observation, &e.action, neutral, decision);
                (index, local.shanten, local.inferred_ukeire)
            })
            .collect::<Vec<_>>();
        if let Some(index) = best_supported_ukeire(&frontier)
            && !shortlist.contains(&index)
        {
            shortlist.push(index);
        }
        // Riichi is a distinct irreversible option; screen noise must not
        // exclude the sole supported riichi macro before equal confirmation.
        for (index, e) in evaluations.iter().enumerate() {
            if e.action.action_type == ActionType::Riichi
                && e.projection.is_some_and(terminal_distribution_is_valid)
                && !shortlist.contains(&index)
            {
                shortlist.push(index);
            }
        }
        if balance_enabled(decision) {
            // The cost of commitment needs a same-discard dama measured with
            // the same budget. Never let screen pruning remove that reference
            // and silently subsidize one of the retained riichi macros.
            for riichi in evaluations.iter().filter(|e| {
                e.action.action_type == ActionType::Riichi
                    && e.projection.is_some_and(terminal_distribution_is_valid)
            }) {
                if let Some((index, _)) = evaluations.iter().enumerate().find(|(_, e)| {
                    e.action.action_type == ActionType::Discard
                        && e.action.tile == riichi.macro_discard
                        && e.projection.is_some_and(terminal_distribution_is_valid)
                }) && !shortlist.contains(&index)
                {
                    shortlist.push(index);
                }
            }
        }
        shortlist.retain(|&index| {
            evaluations[index]
                .projection
                .is_some_and(terminal_distribution_is_valid)
        });
    }

    if decision.capabilities.level == CpuStrengthLevel::Level7 {
        level7::confirm_alternative(observation, decision, evaluations, &mut shortlist);
    }
    for (index, evaluation) in evaluations.iter_mut().enumerate() {
        if evaluation.projection.is_some() {
            evaluation.eligible_for_selection = shortlist.contains(&index);
        }
    }
    // Re-evaluating a sole eligible projected action cannot change the chosen
    // action. Keep the 32-rollout estimate in that case unless a lower-
    // confidence transition action (kan/abort/kita) can still compete with it.
    // This removes work without approximating or changing the policy choice.
    let has_transition_competitor = evaluations
        .iter()
        .any(|evaluation| evaluation.projection.is_none() && evaluation.eligible_for_selection);
    let force_confirmation = configuration_value(FORCE_CONFIRMATION_ENV).as_deref() == Some("1");
    if decision.capabilities.skip_redundant_unified_confirmation
        && shortlist.len() == 1
        && !has_transition_competitor
        && !force_confirmation
    {
        return;
    }
    let confirmation_tasks = shortlist
        .into_iter()
        .filter_map(|index| evaluations.get(index).cloned().map(|value| (index, value)))
        .collect::<Vec<_>>();
    let replacements =
        parallel_map_with_decision(&confirmation_tasks, decision, |worker_decision, task| {
            confirm_draw_evaluation(
                observation,
                actions,
                worker_decision,
                neutral,
                style,
                plan,
                &task.1,
            )
        });
    for ((index, existing), replacement) in confirmation_tasks.into_iter().zip(replacements) {
        if let Some(mut replacement) = replacement {
            apply_transition_regularization(&mut replacement, existing.transition_regularization);
            evaluations[index] = replacement;
        }
    }
}

fn repair_mode_enabled(decision: &CpuDecisionContext) -> bool {
    configuration_value(REPAIR_MODE_ENV).map_or(decision.capabilities.v10_planning, |mode| {
        mode == "support-frontier-v10"
    })
}

fn best_supported_ukeire(frontier: &[(usize, i32, f64)]) -> Option<usize> {
    let best_shanten = frontier.iter().map(|x| x.1).min()?;
    frontier
        .iter()
        .filter(|x| x.1 == best_shanten && x.2.is_finite())
        .max_by(|a, b| a.2.total_cmp(&b.2).then_with(|| b.0.cmp(&a.0)))
        .map(|x| x.0)
}

fn apply_terminal_support_guard(evaluations: &mut [ActionEvaluation], enabled: bool) {
    if !enabled {
        return;
    }
    for e in evaluations {
        if e.projection
            .is_some_and(|p| !terminal_distribution_is_valid(p))
        {
            // Absence of a normalized outcome is unknown, never zero loss.
            e.eligible_for_selection = false;
        }
    }
}

fn apply_ukeire_priority(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &mut [ActionEvaluation],
) {
    let frontier = evaluations
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.eligible_for_selection
                && e.action.action_type == ActionType::Discard
                && e.projection.is_some_and(terminal_distribution_is_valid)
        })
        .map(|(i, e)| {
            let local = evaluate_discard(observation, &e.action, neutral, decision);
            (i, local.shanten, local.inferred_ukeire)
        })
        .collect::<Vec<_>>();
    let Some(best) = best_supported_ukeire(&frontier) else {
        return;
    };
    let (_, shanten, live) = frontier.iter().find(|x| x.0 == best).copied().unwrap();
    for (index, s, u) in frontier {
        if s != shanten || u + 1e-9 < live {
            evaluations[index].eligible_for_selection = false;
        }
    }
}

fn balance_enabled(decision: &CpuDecisionContext) -> bool {
    repair_mode_enabled(decision)
        && configuration_value(BALANCE_ENV).as_deref() == Some("balanced-live-v11")
}

fn balance_speed_scope(observation: &Observation) -> bool {
    let player = usize::from(observation.player_id);
    !has_immediate_threat(observation)
        && observation.melds[player].is_empty()
        && !observation.riichi_declared[player]
        && observation.tiles_remaining >= 4
}

/// Marginal probability of losing one next-draw advancement, plus one such
/// advancement for each added shanten. Continuous in fractional stock: a
/// 0.006-copy advantage cannot erase thousands of points of future value.
fn balance_speed_cost(
    best_shanten: i32,
    shanten: i32,
    best_live: f64,
    live: f64,
    wall: f64,
    cost_per_progress: f64,
) -> f64 {
    if wall < 4.0 || !wall.is_finite() || !live.is_finite() || !best_live.is_finite() {
        return 0.0;
    }
    let missed = (best_live - live).max(0.0)
        + f64::from((shanten - best_shanten).max(0)) * best_live.max(0.0);
    cost_per_progress.max(0.0) * (missed / wall).clamp(0.0, 1.0)
}

fn balance_commitment_cost(committed: f64, dama: f64, premium: f64) -> f64 {
    (committed - dama).max(0.0) * premium.max(0.0)
}

/// Public opponent value times modeled target-specific deal-in probability,
/// plus phase-weighted rank-loss exposure. This is a conservative risk proxy
/// for calibration, separate from (and additional to) base terminal return.
fn balance_risk_exposure(
    observation: &Observation,
    decision: &CpuDecisionContext,
    discard: &Action,
    projection: FullCompletionProjection,
) -> f64 {
    let player = usize::from(observation.player_id);
    let mut points = 0.0;
    for target in 0..4 {
        if target == player {
            continue;
        }
        let value = estimate_opponent_value_with_belief(
            observation,
            target,
            discard.tile.unwrap_or(0),
            &decision.opponent_beliefs.beliefs[target],
        );
        points +=
            projection.deal_in_by_target[target] * value.expected_points.clamp(1000.0, 48000.0);
    }
    points
        + 40000.0
            * strategic_policy(&decision.public.match_context).phase_strength
            * projection.deal_in_rank_loss
}

fn apply_balance(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &mut [ActionEvaluation],
) {
    if !balance_enabled(decision) {
        return;
    }
    // Idempotent: the screen terms are replaced, never accumulated after
    // confirmation or on a later call with the same evaluation vector.
    for e in evaluations.iter_mut() {
        e.balance_terms = BalanceTerms::default();
        refresh_policy_utility(e);
    }
    let speed_scope = balance_speed_scope(observation);
    let speed_scale = configured_number(BALANCE_SPEED_COST_ENV, 6000.0, 0.0, 50000.0);
    let risk_premium = configured_number(BALANCE_RIICHI_RISK_ENV, 0.25, 0.0, 2.0);
    let frontier = evaluations
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.eligible_for_selection
                && e.action.action_type == ActionType::Discard
                && e.projection.is_some_and(terminal_distribution_is_valid)
        })
        .map(|(i, e)| {
            (
                i,
                evaluate_discard(observation, &e.action, neutral, decision),
            )
        })
        .collect::<Vec<_>>();
    let best_shanten = frontier.iter().map(|(_, l)| l.shanten).min();
    let best_live = best_shanten.map_or(0.0, |s| {
        frontier
            .iter()
            .filter(|(_, l)| l.shanten == s)
            .map(|(_, l)| l.inferred_ukeire)
            .filter(|u| u.is_finite())
            .fold(0.0, f64::max)
    });
    let wall = decision.public.live_wall_total;
    let paired = evaluations
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.eligible_for_selection
                && e.action.action_type == ActionType::Riichi
                && e.projection.is_some_and(terminal_distribution_is_valid)
        })
        .filter_map(|(i, r)| {
            let tile = r.macro_discard?;
            // Match the exact red/non-red physical discard, not another wait.
            let (d, _) = frontier
                .iter()
                .find(|(d, _)| evaluations[*d].action.tile == Some(tile))?;
            Some((i, *d))
        })
        .collect::<Vec<_>>();
    for (i, local) in &frontier {
        if speed_scope {
            let terms = &mut evaluations[*i].balance_terms;
            terms.speed_active = true;
            terms.best_shanten = best_shanten.unwrap();
            terms.shanten = local.shanten;
            terms.best_live_acceptance = best_live;
            terms.live_acceptance = local.inferred_ukeire;
            terms.live_wall = wall;
            terms.speed_cost = balance_speed_cost(
                terms.best_shanten,
                local.shanten,
                best_live,
                local.inferred_ukeire,
                wall,
                speed_scale,
            );
        }
    }
    for (r, d) in paired {
        // Speed penalty is identical for riichi and its paired dama. Charging
        // discards alone would accidentally subsidize the irreversible action.
        let mut terms = evaluations[d].balance_terms;
        terms.paired_dama_risk = balance_risk_exposure(
            observation,
            decision,
            &evaluations[d].action,
            evaluations[d].projection.unwrap(),
        );
        terms.committed_risk = balance_risk_exposure(
            observation,
            decision,
            &evaluations[d].action,
            evaluations[r].projection.unwrap(),
        );
        terms.riichi_risk_cost =
            balance_commitment_cost(terms.committed_risk, terms.paired_dama_risk, risk_premium);
        evaluations[r].balance_terms = terms;
    }
    for e in evaluations {
        refresh_policy_utility(e);
    }
}

fn adaptive_structural_frontier_enabled() -> bool {
    matches!(
        configuration_value(ADAPTIVE_STRUCTURAL_FRONTIER_ENV).as_deref(),
        Some("early-shanten-confirm-v1" | "early-normalized-terminal-v2")
    )
}

fn adaptive_supported_shanten_frontier_enabled() -> bool {
    configuration_value(ADAPTIVE_STRUCTURAL_FRONTIER_ENV).as_deref()
        == Some("early-supported-shanten-pareto-v3")
}

fn adaptive_supported_fallback_enabled() -> bool {
    configuration_value(ADAPTIVE_STRUCTURAL_FRONTIER_ENV).as_deref()
        == Some("early-supported-fallback-v4")
}

fn adaptive_local_return_frontier_enabled() -> bool {
    configuration_value(ADAPTIVE_STRUCTURAL_FRONTIER_ENV).as_deref()
        == Some("early-local-return-frontier-v5")
}

/// The terminal evaluator intentionally supports only afterstates at four
/// shanten or better. A default all-zero projection is therefore "outside the
/// model domain", not a zero-loss match outcome. During the early, unthreatened
/// development phase, keep such an action out of selection whenever at least
/// one legal discard has a normalized terminal distribution. If every action
/// is outside the domain, the ordinary local policy remains untouched.
fn apply_adaptive_structural_support_guard(
    observation: &Observation,
    evaluations: &mut [ActionEvaluation],
) {
    if !matches!(
        configuration_value(ADAPTIVE_STRUCTURAL_FRONTIER_ENV).as_deref(),
        Some("early-normalized-terminal-v2" | "early-supported-fallback-v4")
    ) || has_immediate_threat(observation)
        || observation.discards[usize::from(observation.player_id)].len() > 3
    {
        return;
    }
    let has_normalized_discard = evaluations.iter().any(|evaluation| {
        evaluation.action.action_type == ActionType::Discard
            && evaluation
                .projection
                .is_some_and(terminal_distribution_is_valid)
    });
    if !has_normalized_discard {
        return;
    }
    for evaluation in evaluations.iter_mut().filter(|evaluation| {
        evaluation.action.action_type == ActionType::Discard
            && evaluation
                .projection
                .is_some_and(|projection| !terminal_distribution_is_valid(projection))
    }) {
        evaluation.eligible_for_selection = false;
    }
}

fn confirm_draw_evaluation(
    observation: &Observation,
    actions: &[Action],
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    style: StyleProfile,
    plan: RolloutPlan,
    existing: &ActionEvaluation,
) -> Option<ActionEvaluation> {
    match existing.source {
        "terminal-discard" => {
            let local = evaluate_discard(observation, &existing.action, neutral, decision);
            let commitment = if local.shanten == 0
                && !observation.riichi_declared[usize::from(observation.player_id)]
            {
                InitialTenpaiCommitment::Dama
            } else {
                InitialTenpaiCommitment::Automatic
            };
            let projection = full_completion_after_discard_with_commitment(
                observation,
                &existing.action,
                decision,
                true,
                plan.confirmation,
                commitment,
            );
            let base =
                unified_match_utility(observation, &existing.action, decision, projection, false);
            Some(evaluation_from_projection(
                existing.action.clone(),
                None,
                "terminal-discard-adaptive-confirmed",
                base,
                projection,
                style,
                plan.confirmation,
            ))
        }
        "terminal-riichi-discard" => existing.macro_discard.and_then(|tile| {
            let discard = actions.iter().find(|candidate| {
                candidate.action_type == ActionType::Discard && candidate.tile == Some(tile)
            })?;
            let projection = full_completion_after_discard_with_commitment(
                observation,
                discard,
                decision,
                false,
                plan.confirmation,
                explicit_riichi_commitment(observation),
            );
            let base = unified_match_utility(observation, discard, decision, projection, true);
            Some(evaluation_from_projection(
                existing.action.clone(),
                Some(tile),
                "terminal-riichi-discard-adaptive-confirmed",
                base,
                projection,
                style,
                plan.confirmation,
            ))
        }),
        _ => None,
    }
}

/// Selects the discard that the call branch expects to make. H095 used only
/// the old local discard winner here, even though the real next decision uses
/// the unified terminal policy. H106 cheaply screens two locally strong tiles
/// plus the safest distinct escape tile, then scores that shortlist with the
/// same terminal return and named regularizers as the real post-call decision.
fn select_post_call_discard(
    observation: &Observation,
    call: &Action,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    style: StyleProfile,
    response_rollouts: usize,
    mode: CallSequenceMode,
) -> Option<(Action, DiscardEvaluation, usize)> {
    let mut candidates = discard_candidates_after_open_call(observation, call, neutral, decision);
    if candidates.is_empty() {
        return None;
    }
    candidates.sort_by(|(left, left_evaluation), (right, right_evaluation)| {
        compare_discard_evaluations(
            observation,
            left,
            *left_evaluation,
            right,
            *right_evaluation,
            false,
        )
        .reverse()
    });
    if decision.capabilities.level == CpuStrengthLevel::Level7
        && let Some(index) = level7::ready_after_call(observation, decision, &candidates)
    {
        let count = candidates.len();
        let (action, evaluation) = candidates.remove(index);
        return Some((action, evaluation, count));
    }
    let preserve_product_call = matches!(
        mode,
        CallSequenceMode::ConservativeFrontierV2
            | CallSequenceMode::ClosedHandTrustRegionV3
            | CallSequenceMode::SplitSampleConsensusV4
            | CallSequenceMode::IrreversibleOptionLcbV5
    ) && !conservative_frontier_available(mode, observation, call);
    if !call_sequence_enabled(mode) || preserve_product_call || candidates.len() == 1 {
        let (action, evaluation) = candidates.remove(0);
        return Some((action, evaluation, 1));
    }

    let safest = candidates
        .iter()
        .min_by(|(_, left), (_, right)| {
            left.danger
                .total_cmp(&right.danger)
                .then_with(|| right.safety_reserve.total_cmp(&left.safety_reserve))
        })
        .cloned();
    let mut shortlist = candidates.into_iter().take(2).collect::<Vec<_>>();
    if let Some(safest) = safest
        && !shortlist
            .iter()
            .any(|(action, _)| action.repr() == safest.0.repr())
    {
        shortlist.push(safest);
    }
    let post_call_candidates = shortlist.len();
    let screen_rollouts = response_rollouts.min(32).max(1);
    let actions = shortlist
        .iter()
        .map(|(action, _)| action.clone())
        .collect::<Vec<_>>();
    let mut evaluations = shortlist
        .iter()
        .map(|(discard, _)| {
            let projection = full_completion_after_discard_with_commitment(
                observation,
                discard,
                decision,
                true,
                screen_rollouts,
                InitialTenpaiCommitment::Automatic,
            );
            let base = unified_match_utility(observation, discard, decision, projection, false);
            evaluation_from_projection(
                discard.clone(),
                None,
                "terminal-call-post-discard-screen",
                base,
                projection,
                style,
                screen_rollouts,
            )
        })
        .collect::<Vec<_>>();
    apply_draw_transition_regularization(
        observation,
        &actions,
        neutral,
        decision,
        &mut evaluations,
    );
    let selected = select_candidate(&evaluations, style)?;
    let (discard, local) = shortlist.swap_remove(selected);
    Some((discard, local, post_call_candidates))
}

fn post_call_safety_gate(discard: DiscardEvaluation) -> f64 {
    let immediate = ((60.0 - discard.danger) / 45.0).clamp(0.0, 1.0);
    let reserve = ((discard.safety_reserve - 15.0) / 45.0).clamp(0.0, 1.0);
    immediate * reserve
}

fn last_live_wall_drawer(first_drawer: usize, tiles_remaining: u8) -> Option<usize> {
    (tiles_remaining > 0)
        .then(|| (first_drawer + usize::from(tiles_remaining.saturating_sub(1))) % 4)
}

fn opponent_haitei_readiness(
    observation: &Observation,
    target: usize,
    decision: &CpuDecisionContext,
) -> f64 {
    if target == usize::from(observation.player_id) {
        return 0.0;
    }
    if observation.riichi_declared[target] {
        1.0
    } else {
        decision.public_tenpai_probability(observation, target, 0)
    }
}

fn call_sequence_terms(
    observation: &Observation,
    action: &Action,
    discard: DiscardEvaluation,
    post_call_candidates: usize,
    decision: &CpuDecisionContext,
    mode: CallSequenceMode,
) -> CallSequenceTerms {
    if !call_sequence_enabled(mode) {
        return CallSequenceTerms::default();
    }
    if matches!(
        mode,
        CallSequenceMode::ConservativeFrontierV2
            | CallSequenceMode::ClosedHandTrustRegionV3
            | CallSequenceMode::SplitSampleConsensusV4
            | CallSequenceMode::IrreversibleOptionLcbV5
    ) && !conservative_frontier_available(mode, observation, action)
    {
        // H161 is a one-sided policy improvement experiment. Calls that H125
        // can already evaluate keep their exact product score and discard.
        return CallSequenceTerms::default();
    }
    let player = usize::from(observation.player_id);
    let strategy = strategic_policy(&decision.public.match_context);
    let consequence =
        (0.75 + strategy.axis_weights.safety.max(0.0) * 0.20 + strategy.phase_strength * 0.30)
            .clamp(0.75, 1.45);
    let safety_gate = post_call_safety_gate(discard);
    let current_reserve = safety_reserve_score(
        observation,
        &observation.hands[player],
        &decision.public.visible_counts,
    );
    let mut safety_reserve_change =
        -((current_reserve - discard.safety_reserve).max(0.0) * 8.0).min(900.0);
    let immediate_discard_safety = if has_immediate_threat(observation) {
        -((discard.danger - 35.0).max(0.0) * 12.0).min(900.0)
    } else {
        0.0
    };

    let post_call_safety_shortfall =
        if mode == CallSequenceMode::PostCallV2 && has_immediate_threat(observation) {
            safety_reserve_change *= strategy.axis_weights.safety.clamp(0.72, 1.45);
            let required_reserve =
                (30.0 + (strategy.axis_weights.safety - 1.0) * 20.0).clamp(22.0, 42.0);
            -((required_reserve - discard.safety_reserve).max(0.0) * 18.0).min(900.0)
        } else {
            0.0
        };

    if matches!(
        mode,
        CallSequenceMode::PostCallV1 | CallSequenceMode::PostCallV2 | CallSequenceMode::PostCallV3
    ) {
        return CallSequenceTerms {
            immediate_discard_safety,
            safety_reserve_change,
            post_call_safety_shortfall,
            post_call_candidates,
            ..CallSequenceTerms::default()
        };
    }

    let ippatsu_opponents = observation
        .ippatsu_available
        .iter()
        .enumerate()
        .filter(|(target, available)| *target != player && **available)
        .count() as f64;
    let ippatsu_late_factor = match observation.tiles_remaining {
        0..=4 => 1.40,
        5..=8 => 1.25,
        9..=16 => 1.10,
        _ => 1.00,
    };
    let ippatsu_cancellation = if safety_gate >= 0.35 {
        (ippatsu_opponents * 700.0 * ippatsu_late_factor * consequence * safety_gate).min(1_600.0)
    } else {
        0.0
    };

    // A call changes the next drawer without consuming a live-wall tile. Only
    // the final twelve tiles are scored: earlier alignment is too likely to be
    // changed again by another call. Positive value means that the call moves
    // the last live-wall draw away from a readier opponent.
    let proximity = match observation.tiles_remaining {
        1..=4 => 1.00,
        5..=8 => 0.60,
        9..=12 => 0.25,
        _ => 0.0,
    };
    let haitei_shift = observation.last_discard_player.map_or(0.0, |discarder| {
        let pass_first = (usize::from(discarder) + 1) % 4;
        let call_first = (player + 1) % 4;
        let Some(pass_last) = last_live_wall_drawer(pass_first, observation.tiles_remaining) else {
            return 0.0;
        };
        let Some(call_last) = last_live_wall_drawer(call_first, observation.tiles_remaining) else {
            return 0.0;
        };
        let pass_risk = opponent_haitei_readiness(observation, pass_last, decision);
        let call_risk = opponent_haitei_readiness(observation, call_last, decision);
        ((pass_risk * safety_gate - call_risk) * 700.0 * proximity * consequence)
            .clamp(-1_000.0, 1_000.0)
    });

    let hard_yaku = call_yaku_path_penalty(observation, action) >= 1_000.0;
    let tactical_yaku_override = hard_yaku
        && discard.danger <= 30.0
        && discard.safety_reserve >= 35.0
        && (ippatsu_cancellation >= 450.0 || haitei_shift >= 350.0);
    CallSequenceTerms {
        ippatsu_cancellation,
        haitei_shift,
        immediate_discard_safety,
        safety_reserve_change,
        post_call_safety_shortfall,
        conservative_call_cap: 0.0,
        prospective_yaku_route_score: 0.0,
        prospective_yaku_penalty: 0.0,
        counterfactual_frontier: false,
        legacy_transition_suppressed: false,
        legacy_transition_without_yaku: 0.0,
        bounded_transition_prior: 0.0,
        irreversible_option_cost: 0.0,
        conservative_deviation_gate: false,
        deviation_supported: false,
        split_sample_consensus: false,
        split_sample_supported: false,
        split_sample_utility_gain: 0.0,
        split_sample_win_gain: 0.0,
        split_sample_deal_in_increase: 0.0,
        split_sample_rank_loss_increase: 0.0,
        split_sample_placement_component_gain: 0.0,
        split_expected_win_points_gain: 0.0,
        pareto_evidence_gate: false,
        pareto_supported: false,
        pareto_base_gain: 0.0,
        pareto_win_gain: 0.0,
        pareto_deal_in_increase: 0.0,
        pareto_rank_loss_increase: 0.0,
        pareto_placement_component_gain: 0.0,
        primary_expected_win_points_gain: 0.0,
        speculative_yaku_value_gate: false,
        speculative_yaku_value_supported: false,
        primary_conditional_win_points: 0.0,
        split_conditional_win_points: 0.0,
        concrete_yaku_gate: false,
        concrete_yaku_supported: false,
        exact_tenpai_yaku_confidence: false,
        post_call_candidates,
        tactical_yaku_override,
    }
}

/// Converts the explainable yaku planner into a soft feasibility cost for the
/// H160 action frontier. A missing currently-visible route is uncertainty, not
/// proof that the hand can never acquire a yaku, so it receives a bounded cost
/// instead of the legacy -10,000 local-unit veto (about -800,000 points after
/// transition scaling). Exact and structural routes use the same named public
/// concepts shown by the navigator.
fn counterfactual_frontier_yaku_terms(
    observation: &Observation,
    projected: &Observation,
    discard: &Action,
    discard_evaluation: DiscardEvaluation,
    decision: &CpuDecisionContext,
) -> (f64, f64) {
    let plans = yaku_plan_snapshots(
        projected,
        discard,
        Some(discard_evaluation.shanten),
        discard_evaluation.agari_ease,
        decision,
    );
    let route_score = plans
        .iter()
        .filter(|plan| plan.role != "bonus" && (plan.is_yakuman || plan.open_han.unwrap_or(0) > 0))
        .map(|plan| f64::from(plan.route_score))
        .max_by(f64::total_cmp);
    let score = route_score.unwrap_or(0.0);
    let route_shortfall = (72.0 - score).max(0.0) * 12.0;
    let distance = f64::from(discard_evaluation.shanten.max(0)) * 120.0;
    let missing_route = if route_score.is_none() { 350.0 } else { 0.0 };
    let late_uncertainty = if observation.tiles_remaining < 12 {
        350.0
    } else if observation.tiles_remaining < 20 {
        180.0
    } else {
        0.0
    };
    let penalty =
        -(route_shortfall + distance + missing_route + late_uncertainty).clamp(0.0, 1_800.0);
    (score, penalty)
}

fn conservative_call_deviation_supported(
    route_score: f64,
    policy_gain: f64,
    win_gain: f64,
    deal_in_increase: f64,
    rank_loss_increase: f64,
) -> bool {
    route_score >= 75.0
        && policy_gain >= 300.0
        && win_gain >= 0.10
        && deal_in_increase <= 1.0e-9
        && rank_loss_increase <= 1.0e-9
}

fn split_sample_call_supported(
    policy_gain: f64,
    win_gain: f64,
    deal_in_increase: f64,
    rank_loss_increase: f64,
) -> bool {
    policy_gain >= 300.0
        && win_gain >= 0.08
        && deal_in_increase <= 0.005
        && rank_loss_increase <= 0.005
}

fn pareto_shared_call_supported(
    base_gain: f64,
    win_gain: f64,
    deal_in_increase: f64,
    rank_loss_increase: f64,
) -> bool {
    base_gain >= 300.0
        && win_gain >= 0.10
        && deal_in_increase <= 0.002
        && rank_loss_increase <= 0.002
}

#[allow(clippy::too_many_arguments)]
fn agari_value_call_supported(
    base_gain: f64,
    win_gain: f64,
    expected_win_points_gain: f64,
    conditional_win_points: f64,
    deal_in_increase: f64,
    rank_loss_increase: f64,
    selected_shanten: i32,
    minimum_base_gain: f64,
    minimum_win_gain: f64,
    minimum_expected_win_points_gain: f64,
    risk_allowance: f64,
) -> bool {
    selected_shanten <= 1
        && conditional_win_points >= 1_000.0
        && base_gain >= minimum_base_gain
        && win_gain >= minimum_win_gain
        && expected_win_points_gain >= minimum_expected_win_points_gain
        && deal_in_increase <= risk_allowance
        && rank_loss_increase <= risk_allowance
}

fn agari_value_call_scope_supported(observation: &Observation, selected_shanten: i32) -> bool {
    selected_shanten <= 1 && agari_value_call_observation_scope_supported(observation)
}

fn agari_value_call_observation_scope_supported(observation: &Observation) -> bool {
    let player = usize::from(observation.player_id);
    observation.tiles_remaining >= 16
        && !has_immediate_threat(observation)
        && observation.melds[player].iter().all(|meld| !meld.opened)
}

/// Cheap H230 gate before any candidate terminal rollout. A call can only
/// qualify when at least one legal kuikae-safe immediate discard leaves the
/// hand at one shanten or better. This uses the ordinary deterministic local
/// evaluator and therefore cannot turn an unsupported call into a deviation;
/// it only avoids expensive proofs for obviously distant afterstates.
fn agari_value_call_prefilter_supported(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
) -> bool {
    if !agari_value_call_observation_scope_supported(observation) {
        return false;
    }
    let Some(projected) = observation_after_open_call(observation, action) else {
        return false;
    };
    discard_candidates_after_open_call(&projected, action, neutral, decision)
        .into_iter()
        .any(|(_, evaluation)| evaluation.shanten <= 1)
}

fn speculative_yaku_value_supported(
    hard_yaku_penalty: f64,
    primary_conditional_win_points: f64,
    split_conditional_win_points: f64,
) -> bool {
    hard_yaku_penalty < 1_000.0
        || (primary_conditional_win_points >= 1_500.0 && split_conditional_win_points >= 1_500.0)
}

fn concrete_open_yaku_supported(hard_yaku_penalty: f64) -> bool {
    hard_yaku_penalty.abs() <= f64::EPSILON
}

#[allow(clippy::too_many_arguments)]
fn joint_afterstate_conflict_supported(
    base_gain: f64,
    win_gain: f64,
    deal_in_increase: f64,
    rank_loss_increase: f64,
    conditional_win_points: f64,
    selected_shanten: i32,
    hard_yaku_penalty: f64,
    legacy_transition_advantage: f64,
) -> bool {
    // This is a conflict resolver, not a new call bonus. The frozen terminal
    // afterstate must dominate on every observable risk axis, while the old
    // local transition layer is the actual reason it remains suppressed.
    hard_yaku_penalty.abs() <= f64::EPSILON
        && selected_shanten <= 1
        && conditional_win_points >= 2_000.0
        && base_gain >= 250.0
        && win_gain >= 0.12
        && deal_in_increase <= 1.0e-9
        && rank_loss_increase <= 1.0e-9
        && legacy_transition_advantage < 0.0
}

fn joint_afterstate_split_supported(
    base_gain: f64,
    win_gain: f64,
    deal_in_increase: f64,
    rank_loss_increase: f64,
    conditional_win_points: f64,
) -> bool {
    conditional_win_points >= 2_000.0
        && base_gain >= 200.0
        && win_gain >= 0.08
        && deal_in_increase <= 0.002
        && rank_loss_increase <= 0.002
}

fn irreversible_call_option_terms(local_without_yaku: f64, scale: f64) -> (f64, f64) {
    let positive_prior = local_without_yaku.max(0.0).min(6.0) * 30.0;
    let option_cost = (local_without_yaku.min(0.0) * scale).max(-2_000.0);
    (positive_prior, option_cost)
}

fn prospective_open_yaku_terms(
    observation: &Observation,
    projected: &Observation,
    call: &Action,
    discard: &Action,
    discard_evaluation: DiscardEvaluation,
    decision: &CpuDecisionContext,
) -> Option<(f64, f64)> {
    let mode = call_sequence_mode();
    if !matches!(
        mode,
        CallSequenceMode::YakuRouteV1
            | CallSequenceMode::YakuRouteV2
            | CallSequenceMode::ExactTenpaiYakuV1
            | CallSequenceMode::ExactTenpaiConfidenceV1
    ) {
        return None;
    }
    let immediate_threat = has_immediate_threat(observation);
    if matches!(
        mode,
        CallSequenceMode::ExactTenpaiYakuV1 | CallSequenceMode::ExactTenpaiConfidenceV1
    ) && (immediate_threat
        || observation.tiles_remaining < 16
        || discard_evaluation.shanten != 0)
    {
        // Formal wait-by-wait hand evaluation is unnecessary unless all
        // cheaper H112/H113 gates have already passed.
        return None;
    }
    let plans = yaku_plan_snapshots(
        projected,
        discard,
        Some(discard_evaluation.shanten),
        discard_evaluation.agari_ease,
        decision,
    );
    let route_score = plans
        .iter()
        .filter(|plan| {
            (plan.is_yakuman || plan.open_han.unwrap_or(0) > 0)
                && (mode == CallSequenceMode::YakuRouteV1 || plan.role != "bonus")
        })
        .map(|plan| f64::from(plan.route_score))
        .max_by(f64::total_cmp);
    let eligible = match mode {
        CallSequenceMode::YakuRouteV1 => {
            !immediate_threat
                && observation.tiles_remaining >= 24
                && discard_evaluation.shanten <= 1
                && discard_evaluation.danger <= 35.0
                && discard_evaluation.safety_reserve >= 30.0
                && route_score.is_some_and(|score| score >= 70.0)
        }
        CallSequenceMode::YakuRouteV2 => {
            !immediate_threat
                && observation.tiles_remaining >= 24
                && discard_evaluation.shanten <= 1
                && route_score.is_some_and(|score| score >= 70.0)
        }
        CallSequenceMode::ExactTenpaiYakuV1 | CallSequenceMode::ExactTenpaiConfidenceV1 => {
            !immediate_threat
                && observation.tiles_remaining >= 16
                && discard_evaluation.shanten == 0
                && route_score.is_some_and(|score| score >= 85.0)
        }
        _ => false,
    };
    if configuration_value(AUDIT_ENV).as_deref() == Some("1") {
        eprintln!(
            "ORBIT_H111_YAKU_ROUTE {}",
            serde_json::json!({
                "call": call.to_mjai(),
                "discard": discard.to_mjai(),
                "mode": match mode {
                    CallSequenceMode::YakuRouteV1 => "yaku-route-v1",
                    CallSequenceMode::YakuRouteV2 => "yaku-route-v2",
                    CallSequenceMode::ExactTenpaiYakuV1 => "exact-tenpai-yaku-v1",
                    CallSequenceMode::ExactTenpaiConfidenceV1 => "exact-tenpai-confidence-v1",
                    _ => "off",
                },
                "shanten": discard_evaluation.shanten,
                "danger": discard_evaluation.danger,
                "safetyReserve": discard_evaluation.safety_reserve,
                "tilesRemaining": observation.tiles_remaining,
                "immediateThreat": immediate_threat,
                "routeScore": route_score,
                "routes": plans.iter().map(|plan| serde_json::json!({
                    "name": plan.name,
                    "score": plan.route_score,
                    "openHan": plan.open_han,
                    "yakuman": plan.is_yakuman,
                })).collect::<Vec<_>>(),
                "eligible": eligible,
            })
        );
    }
    if !eligible {
        return None;
    }
    let route_score = route_score?;
    let local_penalty =
        (8.0 + (100.0 - route_score) * 0.30 + f64::from(discard_evaluation.shanten.max(0)) * 4.0)
            .clamp(8.0, 22.0);
    Some((route_score, local_penalty))
}

fn evaluate_response_actions(
    observation: &Observation,
    actions: &[Action],
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    style: StyleProfile,
) -> Vec<ActionEvaluation> {
    let response_rollouts = rollout_plan(decision).confirmation;
    let mut evaluations = Vec::new();
    let call_mode = call_sequence_mode();
    let legal_win_scope = agari_value_call_mode(call_mode);
    // Pass is the frozen product anchor. H229 may use a legal-win-normalized
    // counterfactual to decide whether one call deserves a one-sided
    // deviation, but that experimental projection must never rescore pass or
    // suppress a call that current Level 5 already makes.
    let product_pass_projection = full_completion_after_pass(observation, decision);
    if let Some(pass) = actions
        .iter()
        .find(|action| action.action_type == ActionType::Pass)
    {
        evaluations.push(evaluation_from_projection(
            pass.clone(),
            None,
            "terminal-pass",
            0.0,
            product_pass_projection,
            style,
            response_rollouts,
        ));
    }

    let call_actions = actions
        .iter()
        .filter(|action| matches!(action.action_type, ActionType::Chi | ActionType::Pon))
        .cloned()
        .collect::<Vec<_>>();
    let call_tasks = call_actions
        .into_iter()
        .map(|action| {
            let candidate_eligible = legal_win_scope
                && agari_value_call_prefilter_supported(observation, &action, decision, neutral);
            (action, candidate_eligible)
        })
        .collect::<Vec<_>>();
    if legal_win_scope {
        let product_call_evaluations =
            parallel_map_with_decision(&call_tasks, decision, |worker_decision, (action, _)| {
                with_support_aware_call_rollout(false, || {
                    evaluate_call_response_with_mode(
                        observation,
                        action,
                        worker_decision,
                        neutral,
                        style,
                        response_rollouts,
                        product_pass_projection,
                        CallSequenceMode::Off,
                        None,
                    )
                })
            });
        let mut product_response = evaluations.clone();
        product_response.extend(product_call_evaluations.iter().flatten().cloned());
        let product_prefers_pass = select_candidate(&product_response, style)
            .is_some_and(|index| product_response[index].action.action_type == ActionType::Pass);
        let candidate_allowed = product_prefers_pass
            && !actions
                .iter()
                .any(|action| action.action_type == ActionType::Daiminkan);
        let any_candidate_eligible = candidate_allowed
            && call_tasks
                .iter()
                .any(|(_, candidate_eligible)| *candidate_eligible);
        if any_candidate_eligible {
            let candidate_rollouts = agari_value_candidate_rollouts(call_mode, response_rollouts);
            let call_comparison_pass_projection = with_support_aware_call_rollout(true, || {
                full_completion_after_pass_with_commitment_and_sample_offset(
                    observation,
                    decision,
                    candidate_rollouts,
                    0,
                    InitialTenpaiCommitment::Dama,
                )
            });
            let candidate_tasks = call_tasks
                .iter()
                .zip(product_call_evaluations)
                .map(|((action, eligible), product)| (action.clone(), *eligible, product))
                .collect::<Vec<_>>();
            evaluations.extend(
                parallel_map_with_decision(
                    &candidate_tasks,
                    decision,
                    |worker_decision, (action, candidate_eligible, product)| {
                        let Some(product) = product.clone() else {
                            return None;
                        };
                        if !candidate_eligible {
                            return Some(product);
                        }
                        with_support_aware_call_rollout(true, || {
                            evaluate_call_response_with_mode(
                                observation,
                                action,
                                worker_decision,
                                neutral,
                                style,
                                candidate_rollouts,
                                call_comparison_pass_projection,
                                call_mode,
                                Some(product),
                            )
                        })
                    },
                )
                .into_iter()
                .flatten(),
            );
        } else {
            evaluations.extend(product_call_evaluations.into_iter().flatten());
        }
    } else {
        evaluations.extend(
            parallel_map_with_decision(&call_tasks, decision, |worker_decision, (action, _)| {
                with_support_aware_call_rollout(false, || {
                    evaluate_call_response_with_mode(
                        observation,
                        action,
                        worker_decision,
                        neutral,
                        style,
                        response_rollouts,
                        product_pass_projection,
                        call_mode,
                        None,
                    )
                })
            })
            .into_iter()
            .flatten(),
        );
    }

    // Daiminkan still lacks the normalized post-kan terminal vocabulary. Its
    // component evaluator is retained as an explicitly lower-confidence
    // relative estimate until rinshan/new-dora completion is implemented.
    for action in actions
        .iter()
        .filter(|action| action.action_type == ActionType::Daiminkan)
    {
        if let Some(kan) = kan_evaluation(observation, action, neutral, decision) {
            evaluations.push(evaluation_without_projection(
                action.clone(),
                "transition-estimate",
                kan.utility * 100.0,
                style,
            ));
        }
    }
    apply_early_defense_policy(observation, decision, neutral, &mut evaluations);
    if configuration_value(CALL_FRONTIER_AUDIT_ENV).as_deref() == Some("1")
        && evaluations.iter().any(|evaluation| {
            matches!(
                evaluation.action.action_type,
                ActionType::Chi | ActionType::Pon
            )
        })
    {
        eprintln!(
            "ORBIT_CALL_FRONTIER {}",
            serde_json::json!({
                "seat": observation.player_id,
                "roundWind": observation.round_wind,
                "roundIndex": observation.kyoku_index,
                "turn": observation.discards[usize::from(observation.player_id)].len(),
                "tilesRemaining": observation.tiles_remaining,
                "scores": observation.scores,
                "immediateThreat": has_immediate_threat(observation),
                "candidates": evaluations.iter().filter(|evaluation| {
                    matches!(evaluation.action.action_type, ActionType::Pass | ActionType::Chi | ActionType::Pon)
                }).map(|evaluation| serde_json::json!({
                    "action": evaluation.action.to_mjai(),
                    "macroDiscard": evaluation.macro_discard.map(tid_to_mjai),
                    "hardYakuPenalty": if matches!(evaluation.action.action_type, ActionType::Chi | ActionType::Pon) {
                        call_yaku_path_penalty(observation, &evaluation.action)
                    } else { 0.0 },
                    "baseMatchUtility": evaluation.base_match_utility,
                    "transitionRegularization": evaluation.transition_regularization,
                    "callSequenceTerms": evaluation.call_sequence_terms,
                    "callSequenceAdjustment": evaluation.call_sequence_adjustment,
                    "uncertainty": evaluation.model_uncertainty_penalty,
                    "eligibleForSelection": evaluation.eligible_for_selection,
                    "policyUtility": evaluation.policy_utility,
                    "totalUtility": evaluation.total_utility,
                    "win": evaluation.projection.map(FullCompletionProjection::win),
                    "conditionalWinPoints": evaluation.projection.map(|projection| projection.conditional_win_value * 100.0),
                    "dealIn": evaluation.projection.map(|projection| projection.deal_in),
                    "dealInRankLoss": evaluation.projection.map(|projection| projection.deal_in_rank_loss),
                    "tenpaiWithinThreeCycles": evaluation.projection.map(|projection| projection.tenpai_within_three_cycles),
                })).collect::<Vec<_>>(),
            })
        );
    }
    evaluations
}

fn evaluate_call_response_with_mode(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    style: StyleProfile,
    response_rollouts: usize,
    pass_projection: FullCompletionProjection,
    mode: CallSequenceMode,
    product_fallback: Option<ActionEvaluation>,
) -> Option<ActionEvaluation> {
    let projected = observation_after_open_call(observation, action)?;
    let conservative_reference = (mode == CallSequenceMode::PostCallV3)
        .then(|| best_discard_after_open_call(&projected, action, neutral, decision))
        .flatten();
    let (discard, discard_evaluation, post_call_candidates) = select_post_call_discard(
        &projected,
        action,
        decision,
        neutral,
        style,
        response_rollouts,
        mode,
    )?;
    let call_projection = full_completion_after_discard_with_commitment(
        &projected,
        &discard,
        decision,
        true,
        response_rollouts,
        InitialTenpaiCommitment::Automatic,
    );
    // The pass branch uses the same future-deal-in value proxy as this call
    // branch. The proxy error therefore cancels in the advantage.
    let call_utility =
        unified_match_utility(&projected, &discard, decision, call_projection, false);
    let pass_utility =
        unified_match_utility(observation, &discard, decision, pass_projection, false);
    let mut evaluation = evaluation_from_projection(
        action.clone(),
        discard.tile,
        "terminal-call-discard",
        call_utility - pass_utility,
        call_projection,
        style,
        response_rollouts,
    );
    let pareto_mode = matches!(
        mode,
        CallSequenceMode::ParetoSharedConsensusV6
            | CallSequenceMode::ParetoProductSafeConsensusV7
            | CallSequenceMode::ParetoProductSafeValueFloorV8
            | CallSequenceMode::ParetoConcreteYakuConsensusV9
            | CallSequenceMode::JointAfterstateConflictV10
            | CallSequenceMode::AgariValueConsensusV11
            | CallSequenceMode::AgariValueFastV12
    );
    let mut sequence_terms = if pareto_mode {
        // H204 is a one-sided deviation from the frozen product. Tactical
        // terms are introduced only after both return samples support the new
        // call; unsupported actions must retain their exact Level 5 score.
        CallSequenceTerms::default()
    } else {
        call_sequence_terms(
            observation,
            action,
            discard_evaluation,
            post_call_candidates,
            decision,
            mode,
        )
    };
    sequence_terms.post_call_candidates = post_call_candidates;
    let mut transition_advantage =
        call_advantage(observation, action, neutral, decision).unwrap_or(-20.0);
    let hard_yaku_penalty = call_yaku_path_penalty(observation, action);
    if pareto_mode {
        let win_gain = call_projection.win() - pass_projection.win();
        let deal_in_increase = call_projection.deal_in - pass_projection.deal_in;
        let rank_loss_increase =
            call_projection.deal_in_rank_loss - pass_projection.deal_in_rank_loss;
        let primary_expected_win_points_gain =
            (call_projection.expected_win_value - pass_projection.expected_win_value) * 100.0;
        let primary_supported = if mode == CallSequenceMode::JointAfterstateConflictV10 {
            joint_afterstate_conflict_supported(
                evaluation.base_match_utility,
                win_gain,
                deal_in_increase,
                rank_loss_increase,
                call_projection.conditional_win_value * 100.0,
                discard_evaluation.shanten,
                hard_yaku_penalty,
                transition_advantage,
            )
        } else if agari_value_call_mode(mode) {
            agari_value_call_scope_supported(observation, discard_evaluation.shanten)
                && agari_value_call_supported(
                    evaluation.base_match_utility,
                    win_gain,
                    primary_expected_win_points_gain,
                    call_projection.conditional_win_value * 100.0,
                    deal_in_increase,
                    rank_loss_increase,
                    discard_evaluation.shanten,
                    300.0,
                    0.10,
                    100.0,
                    1.0e-9,
                )
        } else {
            pareto_shared_call_supported(
                evaluation.base_match_utility,
                win_gain,
                deal_in_increase,
                rank_loss_increase,
            )
        };
        sequence_terms.pareto_evidence_gate = true;
        sequence_terms.pareto_base_gain = evaluation.base_match_utility;
        sequence_terms.pareto_win_gain = win_gain;
        sequence_terms.pareto_deal_in_increase = deal_in_increase;
        sequence_terms.pareto_rank_loss_increase = rank_loss_increase;
        sequence_terms.primary_conditional_win_points =
            call_projection.conditional_win_value * 100.0;
        sequence_terms.primary_expected_win_points_gain = primary_expected_win_points_gain;
        sequence_terms.pareto_placement_component_gain =
            unified_placement_component(&projected, &discard, decision, call_projection)
                - unified_placement_component(observation, &discard, decision, pass_projection);
        if primary_supported {
            let split_rollouts = response_rollouts.div_ceil(2).max(32);
            let sample_offset = response_rollouts.max(split_rollouts);
            let split_call = full_completion_after_discard_with_commitment_and_sample_offset(
                &projected,
                &discard,
                decision,
                true,
                split_rollouts,
                InitialTenpaiCommitment::Automatic,
                sample_offset,
            );
            let split_pass = full_completion_after_pass_with_sample_offset(
                observation,
                decision,
                split_rollouts,
                sample_offset,
            );
            let split_base_gain =
                unified_match_utility(&projected, &discard, decision, split_call, false)
                    - unified_match_utility(observation, &discard, decision, split_pass, false);
            let split_win_gain = split_call.win() - split_pass.win();
            let split_deal_in_increase = split_call.deal_in - split_pass.deal_in;
            let split_rank_loss_increase =
                split_call.deal_in_rank_loss - split_pass.deal_in_rank_loss;
            let split_expected_win_points_gain =
                (split_call.expected_win_value - split_pass.expected_win_value) * 100.0;
            let split_supported = if mode == CallSequenceMode::JointAfterstateConflictV10 {
                joint_afterstate_split_supported(
                    split_base_gain,
                    split_win_gain,
                    split_deal_in_increase,
                    split_rank_loss_increase,
                    split_call.conditional_win_value * 100.0,
                )
            } else if agari_value_call_mode(mode) {
                agari_value_call_supported(
                    split_base_gain,
                    split_win_gain,
                    split_expected_win_points_gain,
                    split_call.conditional_win_value * 100.0,
                    split_deal_in_increase,
                    split_rank_loss_increase,
                    discard_evaluation.shanten,
                    200.0,
                    0.08,
                    0.0,
                    0.002,
                )
            } else {
                split_sample_call_supported(
                    split_base_gain,
                    split_win_gain,
                    split_deal_in_increase,
                    split_rank_loss_increase,
                )
            };
            sequence_terms.split_sample_consensus = true;
            sequence_terms.split_sample_supported = split_supported;
            sequence_terms.split_sample_utility_gain = split_base_gain;
            sequence_terms.split_sample_win_gain = split_win_gain;
            sequence_terms.split_sample_deal_in_increase = split_deal_in_increase;
            sequence_terms.split_sample_rank_loss_increase = split_rank_loss_increase;
            sequence_terms.split_conditional_win_points = split_call.conditional_win_value * 100.0;
            sequence_terms.split_expected_win_points_gain = split_expected_win_points_gain;
            sequence_terms.split_sample_placement_component_gain =
                unified_placement_component(&projected, &discard, decision, split_call)
                    - unified_placement_component(observation, &discard, decision, split_pass);
            sequence_terms.pareto_supported = split_supported;
        }
        if mode == CallSequenceMode::ParetoProductSafeValueFloorV8
            && sequence_terms.pareto_supported
        {
            sequence_terms.speculative_yaku_value_gate = hard_yaku_penalty >= 1_000.0;
            let value_supported = speculative_yaku_value_supported(
                hard_yaku_penalty,
                sequence_terms.primary_conditional_win_points,
                sequence_terms.split_conditional_win_points,
            );
            sequence_terms.speculative_yaku_value_supported = value_supported;
            sequence_terms.pareto_supported &= value_supported;
        }
        if mode == CallSequenceMode::ParetoConcreteYakuConsensusV9
            && sequence_terms.pareto_supported
        {
            sequence_terms.concrete_yaku_gate = true;
            let yaku_supported = concrete_open_yaku_supported(hard_yaku_penalty);
            sequence_terms.concrete_yaku_supported = yaku_supported;
            sequence_terms.pareto_supported &= yaku_supported;
        }
        if mode == CallSequenceMode::JointAfterstateConflictV10 && sequence_terms.pareto_supported {
            // Record the deterministic yaku boundary in the same audit fields
            // as H207. Unlike H207, the primary gate above was computed from
            // the frozen product's exact immediate discard rather than an
            // experimental post-call shortlist.
            sequence_terms.concrete_yaku_gate = true;
            sequence_terms.concrete_yaku_supported = true;
        }
        if matches!(
            mode,
            CallSequenceMode::ParetoProductSafeConsensusV7
                | CallSequenceMode::ParetoProductSafeValueFloorV8
                | CallSequenceMode::ParetoConcreteYakuConsensusV9
                | CallSequenceMode::JointAfterstateConflictV10
                | CallSequenceMode::AgariValueConsensusV11
                | CallSequenceMode::AgariValueFastV12
        ) && !sequence_terms.pareto_supported
        {
            // Product-safe fallback is deliberately a complete re-evaluation,
            // not a score cap. This guarantees the same discard shortlist,
            // projection, yaku path, uncertainty, and transition terms as the
            // frozen Level 5 response policy.
            if agari_value_call_mode(mode) {
                if let Some(product) = product_fallback {
                    return Some(product);
                }
                return with_support_aware_call_rollout(false, || {
                    // The candidate pass projection is cached per decision,
                    // so bypass that cache when restoring the product branch.
                    // Otherwise a rejected H229 call would still be compared
                    // against candidate-only legal-win normalization.
                    let product_pass = full_completion_after_pass_with_sample_offset(
                        observation,
                        decision,
                        response_rollouts,
                        0,
                    );
                    evaluate_call_response_with_mode(
                        observation,
                        action,
                        decision,
                        neutral,
                        style,
                        response_rollouts,
                        product_pass,
                        CallSequenceMode::Off,
                        None,
                    )
                });
            }
            return evaluate_call_response_with_mode(
                observation,
                action,
                decision,
                neutral,
                style,
                response_rollouts,
                pass_projection,
                CallSequenceMode::Off,
                None,
            );
        }
    }
    let counterfactual_deviation = matches!(mode, CallSequenceMode::CounterfactualFrontierV1)
        || conservative_frontier_available(mode, observation, action);
    let counterfactual_deviation =
        counterfactual_deviation || (pareto_mode && sequence_terms.pareto_supported);
    if counterfactual_deviation {
        // The terminal model already compares pass with the selected
        // call+discard continuation. Keep the independent local evaluator as
        // an auditable prior only, after removing its yaku penalty, and bound
        // it to a scale that cannot dominate the shared match return.
        let local_without_yaku = transition_advantage + hard_yaku_penalty;
        sequence_terms.counterfactual_frontier = true;
        sequence_terms.legacy_transition_suppressed = true;
        sequence_terms.legacy_transition_without_yaku = local_without_yaku;
        sequence_terms.conservative_deviation_gate = matches!(
            mode,
            CallSequenceMode::ConservativeFrontierV2
                | CallSequenceMode::ClosedHandTrustRegionV3
                | CallSequenceMode::SplitSampleConsensusV4
                | CallSequenceMode::IrreversibleOptionLcbV5
        );
        if matches!(
            mode,
            CallSequenceMode::JointAfterstateConflictV10
                | CallSequenceMode::AgariValueConsensusV11
                | CallSequenceMode::AgariValueFastV12
        ) {
            // The dual-sample gate has already established that this is an
            // evaluator conflict. Do not replace the removed legacy prior
            // with another hand-tuned prior or a speculative route penalty.
            sequence_terms.bounded_transition_prior = 0.0;
        } else if mode == CallSequenceMode::IrreversibleOptionLcbV5 {
            let (positive_prior, option_cost) =
                irreversible_call_option_terms(local_without_yaku, transition_scale());
            sequence_terms.bounded_transition_prior = positive_prior;
            sequence_terms.irreversible_option_cost = option_cost;
        } else {
            sequence_terms.bounded_transition_prior = local_without_yaku.clamp(-6.0, 6.0) * 30.0;
        }
        if !matches!(
            mode,
            CallSequenceMode::JointAfterstateConflictV10
                | CallSequenceMode::AgariValueConsensusV11
                | CallSequenceMode::AgariValueFastV12
        ) {
            let (route_score, route_penalty) = counterfactual_frontier_yaku_terms(
                observation,
                &projected,
                &discard,
                discard_evaluation,
                decision,
            );
            sequence_terms.prospective_yaku_route_score = route_score;
            sequence_terms.prospective_yaku_penalty = route_penalty;
        }

        // A fixed action-family uncertainty duplicates the now-explicit
        // synthetic-state, yaku, and safety costs. Sampling error and observed
        // call/pass outcome disagreement remain active below.
        evaluation.uncertainty_terms.structural_transition = 0.0;
        evaluation.model_uncertainty_penalty = evaluation.uncertainty_terms.total();
    }
    let prospective_yaku =
        if hard_yaku_penalty >= 1_000.0 || mode == CallSequenceMode::ExactTenpaiConfidenceV1 {
            prospective_open_yaku_terms(
                observation,
                &projected,
                action,
                &discard,
                discard_evaluation,
                decision,
            )
        } else {
            None
        };
    if hard_yaku_penalty >= 1_000.0
        && let Some((route_score, local_penalty)) = prospective_yaku
    {
        // The legacy utility already contains -10,000. Remove that fixed veto
        // and replace it with the graded, named route penalty. All speed,
        // value, call-cost, uncertainty, terminal-return, and safety terms are
        // otherwise unchanged.
        transition_advantage += hard_yaku_penalty;
        sequence_terms.prospective_yaku_route_score = route_score;
        sequence_terms.prospective_yaku_penalty = -local_penalty * transition_scale();
    }
    if mode == CallSequenceMode::ExactTenpaiConfidenceV1 && prospective_yaku.is_some() {
        // Exact shanten and formal yaku evaluation remove the specific source
        // represented by the generic 650-point structural-call allowance.
        // Do not refund sampling or outcome disagreement: the future hand
        // return and danger forecast remain uncertain even at tenpai.
        evaluation.uncertainty_terms.structural_transition = 0.0;
        evaluation.model_uncertainty_penalty = evaluation.uncertainty_terms.total();
        sequence_terms.exact_tenpai_yaku_confidence = true;
    }
    if sequence_terms.tactical_yaku_override && !counterfactual_deviation {
        // A safe defensive interruption does not need a winning yaku route.
        // Remove only the legacy hard-yaku veto; speed, hand damage, the normal
        // call threshold, terminal return, and every safety term still apply.
        transition_advantage += call_yaku_path_penalty(observation, action);
    }
    let transition = if counterfactual_deviation {
        0.0
    } else {
        transition_advantage * transition_scale()
    };
    apply_transition_regularization(&mut evaluation, transition);
    apply_call_sequence_adjustment(&mut evaluation, sequence_terms);
    apply_call_outcome_disagreement(&mut evaluation, call_projection, pass_projection);
    if matches!(
        mode,
        CallSequenceMode::ConservativeFrontierV2
            | CallSequenceMode::ClosedHandTrustRegionV3
            | CallSequenceMode::SplitSampleConsensusV4
            | CallSequenceMode::IrreversibleOptionLcbV5
    ) && counterfactual_deviation
    {
        let supported = conservative_call_deviation_supported(
            sequence_terms.prospective_yaku_route_score,
            evaluation.policy_utility,
            call_projection.win() - pass_projection.win(),
            call_projection.deal_in - pass_projection.deal_in,
            call_projection.deal_in_rank_loss - pass_projection.deal_in_rank_loss,
        );
        sequence_terms.deviation_supported = supported;
        evaluation.eligible_for_selection = supported;
        apply_call_sequence_adjustment(&mut evaluation, sequence_terms);
        if matches!(
            mode,
            CallSequenceMode::SplitSampleConsensusV4 | CallSequenceMode::IrreversibleOptionLcbV5
        ) && supported
        {
            let split_rollouts = response_rollouts.div_ceil(2).max(32);
            let sample_offset = response_rollouts.max(split_rollouts);
            let split_call = full_completion_after_discard_with_commitment_and_sample_offset(
                &projected,
                &discard,
                decision,
                true,
                split_rollouts,
                InitialTenpaiCommitment::Automatic,
                sample_offset,
            );
            let split_pass = full_completion_after_pass_with_sample_offset(
                observation,
                decision,
                split_rollouts,
                sample_offset,
            );
            let split_base_gain =
                unified_match_utility(&projected, &discard, decision, split_call, false)
                    - unified_match_utility(observation, &discard, decision, split_pass, false);
            let split_uncertainty = robust_uncertainty_terms(
                action.action_type,
                "terminal-call-discard-split-sample",
                split_call,
                split_rollouts,
            )
            .total()
                + call_outcome_disagreement_penalty(split_call, split_pass);
            let split_policy_gain = split_base_gain - split_uncertainty
                + sequence_terms.bounded_transition_prior
                + sequence_terms.irreversible_option_cost
                + sequence_terms.prospective_yaku_penalty
                + sequence_terms.immediate_discard_safety
                + sequence_terms.safety_reserve_change
                + sequence_terms.post_call_safety_shortfall;
            let split_win_gain = split_call.win() - split_pass.win();
            let split_deal_in_increase = split_call.deal_in - split_pass.deal_in;
            let split_rank_loss_increase =
                split_call.deal_in_rank_loss - split_pass.deal_in_rank_loss;
            let split_supported = split_sample_call_supported(
                split_policy_gain,
                split_win_gain,
                split_deal_in_increase,
                split_rank_loss_increase,
            );
            sequence_terms.split_sample_consensus = true;
            sequence_terms.split_sample_supported = split_supported;
            sequence_terms.split_sample_utility_gain = split_policy_gain;
            sequence_terms.split_sample_win_gain = split_win_gain;
            sequence_terms.split_sample_deal_in_increase = split_deal_in_increase;
            sequence_terms.split_sample_rank_loss_increase = split_rank_loss_increase;
            evaluation.eligible_for_selection = split_supported;
            apply_call_sequence_adjustment(&mut evaluation, sequence_terms);
        }
    }

    if let Some((reference_discard, _)) = conservative_reference
        && reference_discard.repr() != discard.repr()
    {
        let reference_projection = full_completion_after_discard_with_commitment(
            &projected,
            &reference_discard,
            decision,
            true,
            response_rollouts,
            InitialTenpaiCommitment::Automatic,
        );
        let reference_call_utility = unified_match_utility(
            &projected,
            &reference_discard,
            decision,
            reference_projection,
            false,
        );
        let reference_pass_utility = unified_match_utility(
            observation,
            &reference_discard,
            decision,
            pass_projection,
            false,
        );
        let mut reference = evaluation_from_projection(
            action.clone(),
            reference_discard.tile,
            "terminal-call-local-reference",
            reference_call_utility - reference_pass_utility,
            reference_projection,
            style,
            response_rollouts,
        );
        let reference_transition = call_advantage(observation, action, neutral, decision)
            .unwrap_or(-20.0)
            * transition_scale();
        apply_transition_regularization(&mut reference, reference_transition);
        apply_call_outcome_disagreement(&mut reference, reference_projection, pass_projection);
        // Selection first applies the EV budget to policy utility and then
        // ranks eligible actions by total utility. Capping only one of those
        // scores still allowed a style term to create a new call. One shared
        // non-positive adjustment therefore caps both comparisons.
        sequence_terms.conservative_call_cap = (reference.policy_utility
            - evaluation.policy_utility)
            .min(reference.total_utility - evaluation.total_utility)
            .min(0.0);
        apply_call_sequence_adjustment(&mut evaluation, sequence_terms);
    }
    Some(evaluation)
}

fn unified_match_utility(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    projection: FullCompletionProjection,
    declares_riichi: bool,
) -> f64 {
    let full = full_completion_match_utility_internal(
        observation,
        action,
        decision,
        projection,
        declares_riichi,
        strategic_policy(&decision.public.match_context).phase_strength,
        false,
        false,
    );
    let goal = placement_goal(&decision.public.match_context);
    if !decision.public.match_context.raw_score_recovery && goal.is_final_regular_hand {
        let raw = full_completion_match_utility_internal(
            observation,
            action,
            decision,
            projection,
            declares_riichi,
            0.0,
            false,
            false,
        );
        full - raw
    } else {
        full
    }
}

/// The expected placement-award component of the same terminal distribution.
/// Subtracting the zero-weight utility from the full-weight utility removes
/// raw points while retaining rank changes from self win, deal-in, other-player
/// win, and exhaustive draw. This is a diagnostic axis, not a second reward.
fn unified_placement_component(
    observation: &Observation,
    action: &Action,
    decision: &CpuDecisionContext,
    projection: FullCompletionProjection,
) -> f64 {
    let full = full_completion_match_utility_internal(
        observation,
        action,
        decision,
        projection,
        false,
        1.0,
        false,
        false,
    );
    let raw = full_completion_match_utility_internal(
        observation,
        action,
        decision,
        projection,
        false,
        0.0,
        false,
        false,
    );
    full - raw
}

fn evaluation_from_projection(
    action: Action,
    macro_discard: Option<u8>,
    source: &'static str,
    base_match_utility: f64,
    projection: FullCompletionProjection,
    style: StyleProfile,
    rollouts: usize,
) -> ActionEvaluation {
    let terms = style_terms(style, action.action_type, projection);
    let budget = style.ev_budget();
    let style_adjustment = terms.total().clamp(-budget, budget);
    let uncertainty_terms =
        robust_uncertainty_terms(action.action_type, source, projection, rollouts);
    let model_uncertainty_penalty = uncertainty_terms.total();
    let transition_regularization = 0.0;
    let call_sequence_terms = CallSequenceTerms::default();
    let call_sequence_adjustment = 0.0;

    let policy_utility = base_match_utility - model_uncertainty_penalty
        + transition_regularization
        + call_sequence_adjustment;
    ActionEvaluation {
        action,
        macro_discard,
        source,
        base_match_utility,
        projection: Some(projection),
        terms,
        style_adjustment,
        uncertainty_terms,
        model_uncertainty_penalty,
        transition_regularization,
        call_sequence_terms,
        call_sequence_adjustment,
        riichi_evidence_terms: RiichiEvidenceTerms::default(),
        balance_terms: BalanceTerms::default(),
        defensive_preparation_terms: DefensivePreparationTerms::default(),
        defensive_preparation_adjustment: 0.0,
        early_defense_terms: EarlyDefenseTerms::default(),
        early_defense_adjustment: 0.0,

        policy_utility,
        total_utility: policy_utility + style_adjustment,
        rollouts,
        eligible_for_selection: true,
    }
}

fn evaluation_without_projection(
    action: Action,
    source: &'static str,
    base_match_utility: f64,
    style: StyleProfile,
) -> ActionEvaluation {
    let mut terms = StyleTerms::default();
    let intensity = style.intensity();
    if matches!(
        action.action_type,
        ActionType::Chi | ActionType::Pon | ActionType::Daiminkan
    ) {
        terms.call_preference = style.call * intensity * 650.0;
    }
    let budget = style.ev_budget();
    let style_adjustment = terms.total().clamp(-budget, budget);
    let uncertainty_terms = if policy_mode().robust() {
        UncertaintyTerms {
            structural_transition: 1_200.0,
            ..Default::default()
        }
    } else {
        UncertaintyTerms::default()
    };
    let model_uncertainty_penalty = uncertainty_terms.total();
    let transition_regularization = 0.0;
    let call_sequence_terms = CallSequenceTerms::default();
    let call_sequence_adjustment = 0.0;
    let policy_utility = base_match_utility - model_uncertainty_penalty
        + transition_regularization
        + call_sequence_adjustment;
    ActionEvaluation {
        action,
        macro_discard: None,
        source,
        base_match_utility,
        projection: None,
        terms,
        style_adjustment,
        uncertainty_terms,
        model_uncertainty_penalty,
        transition_regularization,
        call_sequence_terms,
        call_sequence_adjustment,
        riichi_evidence_terms: RiichiEvidenceTerms::default(),
        balance_terms: BalanceTerms::default(),
        defensive_preparation_terms: DefensivePreparationTerms::default(),
        defensive_preparation_adjustment: 0.0,
        early_defense_terms: EarlyDefenseTerms::default(),
        early_defense_adjustment: 0.0,

        policy_utility,
        total_utility: policy_utility + style_adjustment,
        rollouts: 0,
        eligible_for_selection: true,
    }
}

fn transition_scale() -> f64 {
    if !policy_mode().transition_consistent() {
        return 0.0;
    }
    configured_number(TRANSITION_SCALE_ENV, 80.0, 0.0, 200.0)
}

fn apply_draw_transition_regularization(
    observation: &Observation,
    actions: &[Action],
    neutral: CpuPersona,
    decision: &CpuDecisionContext,
    evaluations: &mut [ActionEvaluation],
) {
    let scale = transition_scale();
    if scale <= 0.0 {
        return;
    }
    let mut local_by_variant = [f64::NEG_INFINITY; 68];
    for action in actions
        .iter()
        .filter(|action| action.action_type == ActionType::Discard)
    {
        let Some(tile) = action.tile else {
            continue;
        };
        let variant = usize::from(tile / 4) * 2 + usize::from(is_red_five(u32::from(tile)));
        local_by_variant[variant] =
            evaluate_discard(observation, action, neutral, decision).utility;
    }
    let best = local_by_variant
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .max_by(f64::total_cmp)
        .unwrap_or(f64::NEG_INFINITY);
    if !best.is_finite() {
        return;
    }
    for evaluation in evaluations {
        let tile = if evaluation.action.action_type == ActionType::Discard {
            evaluation.action.tile
        } else if evaluation.action.action_type == ActionType::Riichi {
            evaluation.macro_discard
        } else {
            None
        };
        let Some(tile) = tile else {
            continue;
        };
        let variant = usize::from(tile / 4) * 2 + usize::from(is_red_five(u32::from(tile)));
        let local = local_by_variant[variant];
        if local.is_finite() {
            apply_transition_regularization(evaluation, (local - best) * scale);
        }
    }
}

fn apply_transition_regularization(evaluation: &mut ActionEvaluation, value: f64) {
    evaluation.transition_regularization = value;
    refresh_policy_utility(evaluation);
}

fn apply_call_sequence_adjustment(evaluation: &mut ActionEvaluation, terms: CallSequenceTerms) {
    evaluation.call_sequence_terms = terms;
    evaluation.call_sequence_adjustment = terms.total();
    refresh_policy_utility(evaluation);
}

fn refresh_policy_utility(evaluation: &mut ActionEvaluation) {
    evaluation.policy_utility = evaluation.base_match_utility
        - evaluation.model_uncertainty_penalty
        + evaluation.transition_regularization
        + evaluation.call_sequence_adjustment
        + evaluation.defensive_preparation_adjustment
        + evaluation.early_defense_adjustment
        + evaluation.balance_terms.adjustment();
    evaluation.total_utility = evaluation.policy_utility + evaluation.style_adjustment;
}

fn apply_evidence_conditioned_riichi(evaluations: &mut [ActionEvaluation], style: StyleProfile) {
    if configuration_value(RIICHI_EVIDENCE_POLICY_ENV).as_deref() != Some("paired-return-v1") {
        return;
    }
    let riichi_indices = evaluations
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            (value.action.action_type == ActionType::Riichi).then_some(index)
        })
        .collect::<Vec<_>>();
    for riichi_index in riichi_indices {
        let Some(discard) = evaluations[riichi_index].macro_discard else {
            continue;
        };
        let Some(dama_index) = evaluations
            .iter()
            .enumerate()
            .filter(|(_, value)| {
                value.action.action_type == ActionType::Discard
                    && value.eligible_for_selection
                    && value
                        .action
                        .tile
                        .is_some_and(|tile| tile / 4 == discard / 4)
            })
            .max_by(|(_, left), (_, right)| left.total_utility.total_cmp(&right.total_utility))
            .map(|(index, _)| index)
        else {
            continue;
        };
        let dama_policy = evaluations[dama_index].policy_utility;
        let delta = evaluations[riichi_index].policy_utility - dama_policy;
        let allowance = evaluations[riichi_index]
            .model_uncertainty_penalty
            .max(evaluations[dama_index].model_uncertainty_penalty)
            .max(1.0);
        let scale = riichi_preference_evidence_scale(delta, allowance);
        let original = evaluations[riichi_index].terms.riichi_preference;
        let applied = original * scale;
        let riichi = &mut evaluations[riichi_index];
        riichi.terms.riichi_preference = applied;
        riichi.style_adjustment = riichi
            .terms
            .total()
            .clamp(-style.ev_budget(), style.ev_budget());
        riichi.total_utility = riichi.policy_utility + riichi.style_adjustment;
        riichi.riichi_evidence_terms = RiichiEvidenceTerms {
            active: true,
            paired_dama_policy_utility: dama_policy,
            riichi_minus_dama_policy_utility: delta,
            sampling_allowance: allowance,
            preference_scale: scale,
            original_preference: original,
            applied_preference: applied,
        };
    }
}

fn riichi_preference_evidence_scale(delta: f64, allowance: f64) -> f64 {
    if delta >= 0.0 {
        1.0
    } else {
        (1.0 + delta / allowance.max(1.0)).clamp(0.0, 1.0)
    }
}

/// In the final regular hand, a current leader already converts an ordinary
/// dama win into first place.  Do not trade a material share of that closure
/// probability for extra hand value when dama already has mangan-class value
/// and does not materially increase deal-in/rank-loss risk.  This is a named
/// objective guard over the shared terminal forecasts, not a fixed riichi
/// penalty and not a Mortal-action imitation rule.
fn apply_final_leader_dama_guard(observation: &Observation, evaluations: &mut [ActionEvaluation]) {
    if configuration_value(FINAL_LEADER_DAMA_GUARD_ENV).as_deref() != Some("closure-v1") {
        return;
    }
    let goal = placement_goal(&match_context(observation));
    if !goal.is_final_regular_hand || goal.rank != 0 {
        return;
    }

    let riichi_indices = evaluations
        .iter()
        .enumerate()
        .filter_map(|(index, value)| {
            (value.action.action_type == ActionType::Riichi).then_some(index)
        })
        .collect::<Vec<_>>();
    for riichi_index in riichi_indices {
        let Some(discard) = evaluations[riichi_index].macro_discard else {
            continue;
        };
        let Some(dama_index) = evaluations
            .iter()
            .enumerate()
            .filter(|(_, value)| {
                value.action.action_type == ActionType::Discard
                    && value.eligible_for_selection
                    && value
                        .action
                        .tile
                        .is_some_and(|tile| tile / 4 == discard / 4)
            })
            .max_by(|(_, left), (_, right)| left.total_utility.total_cmp(&right.total_utility))
            .map(|(index, _)| index)
        else {
            continue;
        };
        let (Some(riichi), Some(dama)) = (
            evaluations[riichi_index].projection,
            evaluations[dama_index].projection,
        ) else {
            continue;
        };
        let supported = dama_closure_dominates_riichi(dama, riichi);

        if !supported {
            continue;
        }
        evaluations[riichi_index].eligible_for_selection = false;
    }
}

fn dama_closure_dominates_riichi(
    dama: FullCompletionProjection,
    riichi: FullCompletionProjection,
) -> bool {
    dama.conditional_win_value * 100.0 >= 7_700.0
        && dama.win() >= 0.15
        && dama.win() >= riichi.win() + 0.005
        && dama.deal_in <= riichi.deal_in + 0.005
        && dama.deal_in_rank_loss <= riichi.deal_in_rank_loss + 0.005
        && dama.placement_gain_by_win <= 0.001
        && riichi.placement_gain_by_win <= 0.001
}

fn apply_defensive_preparation(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &mut [ActionEvaluation],
) {
    let mode = configuration_value(DEFENSIVE_PREPARATION_ENV);
    if !matches!(
        mode.as_deref(),
        Some("retained-safety-v1" | "retained-safety-close-v2")
    ) || has_immediate_threat(observation)
        || observation.discards[usize::from(observation.player_id)].len() < 3
    {
        return;
    }
    let close_choice_only = mode.as_deref() == Some("retained-safety-close-v2");
    let player = usize::from(observation.player_id);
    let strategy = strategic_policy(&decision.public.match_context);
    let visible = decision.public.visible_counts;
    let mut prepared = Vec::new();
    for (index, evaluation) in evaluations.iter().enumerate() {
        if evaluation.action.action_type != ActionType::Discard {
            continue;
        }
        let Some(tile) = evaluation.action.tile else {
            continue;
        };
        let local = evaluate_discard(observation, &evaluation.action, neutral, decision);
        let context_strength = defensive_preparation_context(
            strategy.objective,
            strategy.rank,
            strategy.phase_strength,
            local.shanten,
            local.value,
            observation.discards[player].len(),
        );
        if context_strength <= 0.0 {
            continue;
        }
        let mut hand = observation.hands[player].clone();
        remove_tile(&mut hand, tile);
        let retained_safety = prospective_safety_reserve_score(observation, &hand, &visible);
        prepared.push((index, local, context_strength, retained_safety));
    }
    let best_policy_utility = prepared
        .iter()
        .map(|(index, _, _, _)| evaluations[*index].policy_utility)
        .max_by(f64::total_cmp)
        .unwrap_or(f64::NEG_INFINITY);
    let mut close_choices = vec![true; evaluations.len()];
    if close_choice_only {
        for (index, _, _, _) in &prepared {
            close_choices[*index] = best_policy_utility - evaluations[*index].policy_utility
                <= evaluations[*index]
                    .model_uncertainty_penalty
                    .clamp(180.0, 450.0);
        }
    }
    let best_retained_safety = prepared
        .iter()
        .filter(|(index, _, _, _)| close_choices[*index])
        .map(|(_, _, _, safety)| *safety)
        .max_by(f64::total_cmp)
        .unwrap_or(0.0);
    for (index, local, context_strength, retained_safety) in prepared {
        if !close_choices[index] {
            continue;
        }
        let adjustment =
            (-(best_retained_safety - retained_safety).max(0.0) * context_strength * 12.0)
                .max(-450.0);
        let evaluation = &mut evaluations[index];
        evaluation.defensive_preparation_terms = DefensivePreparationTerms {
            active: true,
            context_strength,
            shanten: local.shanten,
            hand_value: local.value,
            retained_safety,
            best_retained_safety,
            adjustment,
        };
        evaluation.defensive_preparation_adjustment = adjustment;
        refresh_policy_utility(evaluation);
    }
}

fn defensive_preparation_context(
    objective: StrategicObjective,
    rank: usize,
    phase_strength: f64,
    shanten: i32,
    hand_value: f64,
    turn: usize,
) -> f64 {
    let turn_strength = (turn as f64 / 12.0).clamp(0.25, 1.0);
    let distance = ((f64::from(shanten) - 1.0) / 2.0).clamp(0.0, 1.0);
    let low_value = ((55.0 - hand_value) / 55.0).clamp(0.0, 1.0);
    let weak_hand = distance * low_value * (0.45 + turn_strength * 0.55);
    let protect = if matches!(objective, StrategicObjective::ProtectPlacement) || rank == 0 {
        (0.20 + phase_strength * 0.80)
            * match shanten {
                value if value <= 0 => 0.0,
                1 => 0.30,
                _ => 1.0,
            }
    } else {
        0.0
    };
    weak_hand.max(protect).clamp(0.0, 1.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EarlyDefenseIntent {
    Normal,
    ConditionalPush,
    FullFold,
}

impl EarlyDefenseIntent {
    const fn label(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::ConditionalPush => "conditional-push",
            Self::FullFold => "full-fold",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct EarlyDefensePlan {
    intent: EarlyDefenseIntent,
    reason: &'static str,
    phase_strength: f64,
    best_win_probability: f64,
    best_short_tenpai_probability: f64,
    best_mangan_probability: f64,
    best_conditional_win_points: f64,
    best_shanten: i32,
    dealer_target: Option<usize>,
    placement_rival_target: Option<usize>,
    placement_rival_gap: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EarlyDefensePolicyMode {
    TargetedV1,
    TargetedDisguiseV2,
    TargetedTieV3,
    TargetedTieDisguiseV4,
}

impl EarlyDefensePolicyMode {
    const fn camouflage_enabled(self) -> bool {
        matches!(self, Self::TargetedDisguiseV2 | Self::TargetedTieDisguiseV4)
    }

    const fn near_tie_only(self) -> bool {
        matches!(self, Self::TargetedTieV3 | Self::TargetedTieDisguiseV4)
    }
}

fn early_defense_policy_mode() -> Option<EarlyDefensePolicyMode> {
    match configuration_value(EARLY_DEFENSE_POLICY_ENV).as_deref() {
        Some("targeted-v1") => Some(EarlyDefensePolicyMode::TargetedV1),
        Some("targeted-disguise-v2") => Some(EarlyDefensePolicyMode::TargetedDisguiseV2),
        Some("targeted-tie-v3") => Some(EarlyDefensePolicyMode::TargetedTieV3),
        Some("targeted-tie-disguise-v4") => Some(EarlyDefensePolicyMode::TargetedTieDisguiseV4),
        _ => None,
    }
}

/// Select the player immediately below us in the same deterministic standing
/// order as match utility.  A player above us is an attack target, not a
/// placement-protection target, and is deliberately excluded here.
fn placement_rival_below(context: &MatchContext) -> (Option<usize>, Option<i32>) {
    let mut order = [0usize, 1, 2, 3];
    order.sort_by(|&left, &right| {
        context.scores[right]
            .cmp(&context.scores[left])
            .then_with(|| left.cmp(&right))
    });
    let rank = order
        .iter()
        .position(|&candidate| candidate == context.player)
        .unwrap_or(3);
    let Some(&rival) = order.get(rank + 1) else {
        return (None, None);
    };
    (
        Some(rival),
        Some(
            context.scores[context.player]
                .saturating_sub(context.scores[rival])
                .max(0),
        ),
    )
}

#[allow(clippy::too_many_arguments)]
fn early_defense_intent(
    objective: StrategicObjective,
    rank: usize,
    phase_strength: f64,
    placement_rival_gap: Option<i32>,
    turn: usize,
    tiles_remaining: u8,
    best_shanten: i32,
    best_win_probability: f64,
    best_short_tenpai_probability: f64,
    best_mangan_probability: f64,
    best_conditional_win_points: f64,
    has_live_threat: bool,
) -> (EarlyDefenseIntent, &'static str) {
    let close_rival = placement_rival_gap.is_some_and(|gap| gap <= 6_000);
    let very_close_rival = placement_rival_gap.is_some_and(|gap| gap <= 2_000);
    let protect_lead = matches!(objective, StrategicObjective::ProtectPlacement);
    let high_upside = best_mangan_probability >= 0.035
        || (best_conditional_win_points >= 5_200.0 && best_win_probability >= 0.06);
    let viable_offense = best_shanten <= 1
        || best_win_probability >= 0.14
        || best_short_tenpai_probability >= 0.30
        || high_upside;
    let eligible_context = phase_strength >= 0.60
        && turn <= 10
        && tiles_remaining >= 20
        && rank < 3
        && (protect_lead || (close_rival && phase_strength >= 0.78))
        && !matches!(
            objective,
            StrategicObjective::FastRankUp
                | StrategicObjective::BuildRequiredValue
                | StrategicObjective::RecoverRawScore
        );

    if has_live_threat {
        // Live-threat push/fold already uses target-specific ron and rank-loss
        // probabilities. H121 is the earlier decision to abandon development.
        (
            EarlyDefenseIntent::Normal,
            "live-threat-policy-owns-decision",
        )
    } else if !eligible_context {
        (EarlyDefenseIntent::Normal, "placement-context-not-active")
    } else if viable_offense {
        (EarlyDefenseIntent::Normal, "offense-remains-viable")
    } else if protect_lead
        && best_shanten >= 4
        && best_win_probability < 0.055
        && best_short_tenpai_probability < 0.12
    {
        (
            EarlyDefenseIntent::FullFold,
            "late-lead-and-remote-low-return-hand",
        )
    } else if (best_shanten >= 3
        && best_win_probability < 0.13
        && best_short_tenpai_probability < 0.28)
        || (very_close_rival
            && best_shanten >= 2
            && best_win_probability < 0.08
            && best_short_tenpai_probability < 0.18)
    {
        (
            EarlyDefenseIntent::ConditionalPush,
            "protect-placement-unless-hand-materially-improves",
        )
    } else {
        (
            EarlyDefenseIntent::Normal,
            "offense-and-protection-are-balanced",
        )
    }
}

fn classify_early_defense_plan(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &[ActionEvaluation],
) -> EarlyDefensePlan {
    let context = &decision.public.match_context;
    let strategy = strategic_policy(context);
    let (placement_rival_target, placement_rival_gap) = placement_rival_below(context);
    let dealer_target = (context.dealer != context.player).then_some(context.dealer);
    let projections = evaluations
        .iter()
        .filter_map(|evaluation| evaluation.projection)
        .collect::<Vec<_>>();
    let best_win_probability = projections
        .iter()
        .map(|projection| projection.win())
        .max_by(f64::total_cmp)
        .unwrap_or(0.0);
    let best_short_tenpai_probability = projections
        .iter()
        .map(|projection| projection.tenpai_within_three_cycles)
        .max_by(f64::total_cmp)
        .unwrap_or(0.0);
    let best_mangan_probability = projections
        .iter()
        .map(|projection| projection.win_mangan_or_more)
        .max_by(f64::total_cmp)
        .unwrap_or(0.0);
    let best_conditional_win_points = projections
        .iter()
        .map(|projection| projection.conditional_win_value * 100.0)
        .max_by(f64::total_cmp)
        .unwrap_or(0.0);
    let discard_shanten = evaluations
        .iter()
        .filter(|evaluation| evaluation.action.action_type == ActionType::Discard)
        .map(|evaluation| {
            evaluate_discard(observation, &evaluation.action, neutral, decision).shanten
        })
        .min();
    let current_shanten = calculate_shanten(&observation.hands[context.player]);
    let best_shanten = discard_shanten.unwrap_or(current_shanten);
    let (intent, reason) = early_defense_intent(
        strategy.objective,
        strategy.rank,
        strategy.phase_strength,
        placement_rival_gap,
        observation.discards[context.player].len(),
        observation.tiles_remaining,
        best_shanten,
        best_win_probability,
        best_short_tenpai_probability,
        best_mangan_probability,
        best_conditional_win_points,
        has_immediate_threat(observation),
    );

    EarlyDefensePlan {
        intent,
        reason,
        phase_strength: strategy.phase_strength,
        best_win_probability,
        best_short_tenpai_probability,
        best_mangan_probability,
        best_conditional_win_points,
        best_shanten,
        dealer_target,
        placement_rival_target,
        placement_rival_gap,
    }
}

fn target_tile_safety(
    observation: &Observation,
    decision: &CpuDecisionContext,
    target: usize,
    tile_type: u8,
) -> f64 {
    (100.0
        - tile_danger_against(
            observation,
            target,
            tile_type,
            &decision.public.visible_counts,
            decision,
        ))
    .clamp(0.0, 100.0)
}

fn targeted_safety_reserve_score(
    observation: &Observation,
    hand_after_discard: &[u32],
    decision: &CpuDecisionContext,
    target: usize,
) -> f64 {
    let mut copies = [0u8; 34];
    for &tile in hand_after_discard {
        copies[(tile / 4) as usize] = copies[(tile / 4) as usize].saturating_add(1);
    }
    let mut distinct = copies
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .map(|(tile_type, _)| target_tile_safety(observation, decision, target, tile_type as u8))
        .collect::<Vec<_>>();
    distinct.sort_by(|left, right| right.total_cmp(left));
    let mut copy_scores = copies
        .iter()
        .enumerate()
        .flat_map(|(tile_type, &count)| {
            std::iter::repeat_n(
                target_tile_safety(observation, decision, target, tile_type as u8),
                usize::from(count),
            )
        })
        .collect::<Vec<_>>();
    copy_scores.sort_by(|left, right| right.total_cmp(left));
    (weighted_top_scores(&distinct, &[0.55, 0.18, 0.10])
        + weighted_top_scores(&copy_scores, &[0.08, 0.05, 0.025, 0.015]))
    .clamp(0.0, 100.0)
}

fn chi_partner_patterns(tile_type: u8) -> Vec<(u8, u8)> {
    if tile_type >= 27 {
        return Vec::new();
    }
    let suit_start = tile_type / 9 * 9;
    let rank = tile_type % 9;
    let mut patterns = Vec::new();
    for start in rank.saturating_sub(2)..=rank.min(6) {
        let sequence = [
            suit_start + start,
            suit_start + start + 1,
            suit_start + start + 2,
        ];
        let partners = sequence
            .into_iter()
            .filter(|&candidate| candidate != tile_type)
            .collect::<Vec<_>>();
        if partners.len() == 2 {
            patterns.push((partners[0], partners[1]));
        }
    }
    patterns
}

/// Probability-like accessibility index in [0,1], not a calibrated call
/// probability.  It consumes the already-built opponent belief once and is
/// therefore kept separate from ron danger and terminal return.
fn placement_rival_call_access(
    observation: &Observation,
    decision: &CpuDecisionContext,
    target: Option<usize>,
    tile_type: u8,
) -> f64 {
    let Some(target) = target else {
        return 0.0;
    };
    if observation.riichi_declared[target] {
        return 0.0;
    }
    let expected = &decision.opponent_beliefs.beliefs[target].expected_counts;
    let pon = ((expected[usize::from(tile_type)] - 0.55) / 1.45).clamp(0.0, 1.0);
    let player = usize::from(observation.player_id);
    let chi = if target == (player + 1) % 4 {
        chi_partner_patterns(tile_type)
            .into_iter()
            .map(|(left, right)| {
                (expected[usize::from(left)].clamp(0.0, 1.0)
                    * expected[usize::from(right)].clamp(0.0, 1.0))
                .sqrt()
            })
            .max_by(f64::total_cmp)
            .unwrap_or(0.0)
    } else {
        0.0
    };
    let useful = if is_value_honor_for(observation, target, tile_type)
        || is_dora_type(observation, tile_type)
    {
        1.18
    } else if !observation.melds[target].is_empty() {
        1.08
    } else {
        0.88
    };
    pon.max(chi).mul_add(useful, 0.0).clamp(0.0, 1.0)
}

/// A small public-river normality proxy. It is deliberately not described as
/// "fooling" an opponent; only self-play can tell whether another policy
/// changes behavior in response. V1 records the value with zero score impact.
fn discard_camouflage_score(observation: &Observation, tile_type: u8) -> f64 {
    let player = usize::from(observation.player_id);
    let turn = observation.discards[player].len();
    let ordinary_efficiency = if tile_type >= 27 {
        78.0
    } else {
        match tile_type % 9 + 1 {
            1 | 9 => 72.0,
            2 | 8 => 60.0,
            3 | 7 => 50.0,
            _ => 38.0,
        }
    };
    let recent_same_suit = observation.discards[player]
        .iter()
        .rev()
        .take(3)
        .filter(|tile| {
            let discarded_type = (*tile / 4) as u8;
            discarded_type < 27 && tile_type < 27 && discarded_type / 9 == tile_type / 9
        })
        .count();
    let concentration_penalty = f64::from(recent_same_suit as u32) * 7.0;
    (ordinary_efficiency * if turn <= 6 { 1.0 } else { 0.75 } - concentration_penalty)
        .clamp(0.0, 100.0)
}

fn apply_early_defense_policy(
    observation: &Observation,
    decision: &CpuDecisionContext,
    neutral: CpuPersona,
    evaluations: &mut [ActionEvaluation],
) {
    let Some(mode) = early_defense_policy_mode() else {
        return;
    };
    let camouflage_enabled = mode.camouflage_enabled();
    let plan = classify_early_defense_plan(observation, decision, neutral, evaluations);
    if plan.intent == EarlyDefenseIntent::Normal {
        return;
    }

    let best_win = plan.best_win_probability;
    let best_short_tenpai = plan.best_short_tenpai_probability;
    let best_mangan = plan.best_mangan_probability;
    let best_policy = evaluations
        .iter()
        .filter(|evaluation| evaluation.eligible_for_selection)
        .map(|evaluation| evaluation.policy_utility)
        .max_by(f64::total_cmp)
        .unwrap_or(f64::NEG_INFINITY);
    let mut discard_scores = Vec::new();
    for (index, evaluation) in evaluations.iter().enumerate() {
        if evaluation.action.action_type != ActionType::Discard {
            continue;
        }
        let Some(tile) = evaluation.action.tile else {
            continue;
        };
        let tile_type = tile / 4;
        let local = evaluate_discard(observation, &evaluation.action, neutral, decision);
        let Some(projection) = evaluation.projection else {
            continue;
        };
        let mut hand = observation.hands[usize::from(observation.player_id)].clone();
        remove_tile(&mut hand, tile);
        let dealer_safety = plan
            .dealer_target
            .map(|target| targeted_safety_reserve_score(observation, &hand, decision, target))
            .unwrap_or(0.0);
        let rival_safety = plan
            .placement_rival_target
            .map(|target| targeted_safety_reserve_score(observation, &hand, decision, target))
            .unwrap_or(0.0);
        let immediate_dealer = plan
            .dealer_target
            .map(|target| target_tile_safety(observation, decision, target, tile_type));
        let immediate_rival = plan
            .placement_rival_target
            .map(|target| target_tile_safety(observation, decision, target, tile_type));
        let immediate_target_safety = match (immediate_dealer, immediate_rival) {
            (Some(dealer), Some(_rival)) if plan.dealer_target == plan.placement_rival_target => {
                dealer
            }
            (Some(dealer), Some(rival)) => dealer * 0.45 + rival * 0.55,
            (Some(dealer), None) => dealer,
            (None, Some(rival)) => rival,
            (None, None) => 0.0,
        };
        let call_access = placement_rival_call_access(
            observation,
            decision,
            plan.placement_rival_target,
            tile_type,
        );
        let camouflage = discard_camouflage_score(observation, tile_type);
        let offense_gap = (best_win - projection.win()).max(0.0) * 5_000.0
            + (best_short_tenpai - projection.tenpai_within_three_cycles).max(0.0) * 1_200.0
            + (best_mangan - projection.win_mangan_or_more).max(0.0) * 2_000.0
            + f64::from((local.shanten - plan.best_shanten).max(0)) * 250.0;
        let target_score =
            immediate_target_safety * 1.7 + dealer_safety * 1.15 + rival_safety * 1.65
                - call_access * 220.0
                + if camouflage_enabled {
                    camouflage * 0.45
                } else {
                    0.0
                };
        let policy_regret = (best_policy - evaluation.policy_utility).max(0.0);
        let score = match plan.intent {
            EarlyDefenseIntent::FullFold => {
                target_score - (policy_regret - 1_400.0).max(0.0) * 0.35
            }
            EarlyDefenseIntent::ConditionalPush => {
                target_score - offense_gap * 0.55 - (policy_regret - 800.0).max(0.0) * 0.45
            }
            EarlyDefenseIntent::Normal => target_score,
        };
        discard_scores.push((
            index,
            score,
            offense_gap,
            immediate_target_safety,
            dealer_safety,
            rival_safety,
            call_access,
            camouflage,
        ));
    }

    if !discard_scores.is_empty() {
        let minimum_offense_gap = discard_scores
            .iter()
            .map(|(_, _, offense_gap, ..)| *offense_gap)
            .min_by(f64::total_cmp)
            .unwrap_or(0.0);
        let mut tie_eligible = vec![!mode.near_tie_only(); evaluations.len()];
        if mode.near_tie_only() {
            for (index, _, offense_gap, ..) in &discard_scores {
                tie_eligible[*index] = (best_policy - evaluations[*index].policy_utility).max(0.0)
                    <= 250.0
                    && *offense_gap <= minimum_offense_gap + 80.0;
            }
        }
        let best_score = discard_scores
            .iter()
            .filter(|(index, ..)| tie_eligible[*index])
            .map(|(_, score, ..)| *score)
            .max_by(f64::total_cmp)
            .unwrap_or(0.0);
        let maximum_penalty = match plan.intent {
            EarlyDefenseIntent::FullFold if mode.near_tie_only() => 180.0,
            EarlyDefenseIntent::ConditionalPush if mode.near_tie_only() => 120.0,
            EarlyDefenseIntent::FullFold => 900.0,
            EarlyDefenseIntent::ConditionalPush => 600.0,
            EarlyDefenseIntent::Normal => 0.0,
        };
        for (
            index,
            score,
            offense_gap,
            immediate_target_safety,
            dealer_safety,
            rival_safety,
            call_access,
            camouflage,
        ) in discard_scores
        {
            let adjustment = if tie_eligible[index] {
                (-(best_score - score).max(0.0) * 3.0).max(-maximum_penalty)
            } else {
                0.0
            };
            let evaluation = &mut evaluations[index];
            evaluation.early_defense_terms = EarlyDefenseTerms {
                active: true,
                intent: plan.intent.label(),
                reason: plan.reason,
                phase_strength: plan.phase_strength,
                best_win_probability: plan.best_win_probability,
                best_short_tenpai_probability: plan.best_short_tenpai_probability,
                best_mangan_probability: plan.best_mangan_probability,
                best_conditional_win_points: plan.best_conditional_win_points,
                best_shanten: plan.best_shanten,
                dealer_target: plan.dealer_target,
                placement_rival_target: plan.placement_rival_target,
                placement_rival_gap: plan.placement_rival_gap,
                offense_gap,
                immediate_target_safety,
                retained_dealer_safety: dealer_safety,
                retained_rival_safety: rival_safety,
                call_access,
                camouflage_score: camouflage,
                adjustment,
            };
            evaluation.early_defense_adjustment = adjustment;
            refresh_policy_utility(evaluation);
        }
        return;
    }

    // Opponent-discard response: a complete fold passes. A conditional push
    // calls only when the shared terminal forecast itself gains substantial
    // completion probability; the penalty is a bounded preference, not a
    // fixed legality veto.
    let pass_projection = evaluations
        .iter()
        .find(|evaluation| evaluation.action.action_type == ActionType::Pass)
        .and_then(|evaluation| evaluation.projection);
    let pass_policy = evaluations
        .iter()
        .find(|evaluation| evaluation.action.action_type == ActionType::Pass)
        .map(|evaluation| evaluation.policy_utility)
        .unwrap_or(0.0);
    for evaluation in evaluations {
        let is_call = matches!(
            evaluation.action.action_type,
            ActionType::Chi | ActionType::Pon
        );
        let call_improves = is_call
            && evaluation
                .projection
                .zip(pass_projection)
                .is_some_and(|(call, pass)| {
                    call.win() >= pass.win() + 0.04
                        || call.tenpai_within_three_cycles >= pass.tenpai_within_three_cycles + 0.10
                });
        let near_tie =
            !mode.near_tie_only() || (evaluation.policy_utility - pass_policy).abs() <= 250.0;
        let adjustment = if !is_call || call_improves || !near_tie {
            0.0
        } else if plan.intent == EarlyDefenseIntent::FullFold && mode.near_tie_only() {
            -80.0
        } else if mode.near_tie_only() {
            -50.0
        } else if plan.intent == EarlyDefenseIntent::FullFold {
            -700.0
        } else {
            -300.0
        };
        evaluation.early_defense_terms = EarlyDefenseTerms {
            active: true,
            intent: plan.intent.label(),
            reason: plan.reason,
            phase_strength: plan.phase_strength,
            best_win_probability: plan.best_win_probability,
            best_short_tenpai_probability: plan.best_short_tenpai_probability,
            best_mangan_probability: plan.best_mangan_probability,
            best_conditional_win_points: plan.best_conditional_win_points,
            best_shanten: plan.best_shanten,
            dealer_target: plan.dealer_target,
            placement_rival_target: plan.placement_rival_target,
            placement_rival_gap: plan.placement_rival_gap,
            adjustment,
            ..EarlyDefenseTerms::default()
        };
        evaluation.early_defense_adjustment = adjustment;
        refresh_policy_utility(evaluation);
    }
}

fn prospective_safety_reserve_score(
    observation: &Observation,
    hand_after_discard: &[u32],
    visible: &[u8; 34],
) -> f64 {
    let mut copies = [0u8; 34];
    for &tile in hand_after_discard {
        copies[(tile / 4) as usize] = copies[(tile / 4) as usize].saturating_add(1);
    }
    let mut distinct = copies
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .map(|(tile_type, _)| prospective_tile_safety(observation, tile_type as u8, visible))
        .collect::<Vec<_>>();
    distinct.sort_by(|left, right| right.total_cmp(left));
    let mut copy_scores = copies
        .iter()
        .enumerate()
        .flat_map(|(tile_type, &count)| {
            std::iter::repeat_n(
                prospective_tile_safety(observation, tile_type as u8, visible),
                usize::from(count),
            )
        })
        .collect::<Vec<_>>();
    copy_scores.sort_by(|left, right| right.total_cmp(left));
    (weighted_top_scores(&distinct, &[0.55, 0.18, 0.10])
        + weighted_top_scores(&copy_scores, &[0.08, 0.05, 0.025, 0.015]))
    .clamp(0.0, 100.0)
}

fn prospective_tile_safety(observation: &Observation, tile_type: u8, visible: &[u8; 34]) -> f64 {
    let player = usize::from(observation.player_id);
    (0..4)
        .filter(|&target| target != player)
        .map(|target| {
            let safe = super::genbutsu_types_against_at(observation, target, false);
            let discarded_types = (0u8..34)
                .filter(|&tile| safe[usize::from(tile)])
                .collect::<Vec<_>>();
            if discarded_types.contains(&tile_type) {
                100.0
            } else if tile_type >= 27 {
                match visible[usize::from(tile_type)] {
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
            }
        })
        .min_by(f64::total_cmp)
        .unwrap_or(0.0)
}

/// A lower-confidence return in the same point-equivalent unit as the common
/// terminal objective. V2 does not veto an action: it subtracts the named
/// uncertainty from every candidate before style is applied. Open calls carry
/// an additional structural term because their forecast composes a synthetic
/// meld, a post-call discard, and a longer off-policy continuation.
fn robust_uncertainty_terms(
    action_type: ActionType,
    source: &str,
    projection: FullCompletionProjection,
    rollouts: usize,
) -> UncertaintyTerms {
    robust_uncertainty_terms_for(policy_mode(), action_type, source, projection, rollouts)
}

fn robust_uncertainty_terms_for(
    mode: PolicyMode,
    action_type: ActionType,
    source: &str,
    projection: FullCompletionProjection,
    rollouts: usize,
) -> UncertaintyTerms {
    if !mode.robust() || action_type == ActionType::Pass {
        return UncertaintyTerms::default();
    }
    let count = rollouts.max(1) as f64;
    let terminal_probabilities = [
        projection.win(),
        projection.deal_in,
        projection.other_win,
        projection.exhaustive_tenpai,
        projection.exhaustive_noten,
    ];
    let maximum_standard_error = terminal_probabilities
        .into_iter()
        .map(|probability| {
            let probability = probability.clamp(0.0, 1.0);
            (probability * (1.0 - probability) / count).sqrt()
        })
        .max_by(f64::total_cmp)
        .unwrap_or(0.0);
    let sampling = maximum_standard_error * 6_000.0;
    let structural = match action_type {
        ActionType::Chi | ActionType::Pon => 650.0,
        ActionType::Riichi => 150.0,
        ActionType::Daiminkan | ActionType::Ankan | ActionType::Kakan => 1_200.0,
        _ if source == "transition-estimate" => 1_200.0,
        _ => 0.0,
    };
    UncertaintyTerms {
        sampling,
        structural_transition: structural,
        outcome_disagreement: 0.0,
    }
}

fn apply_call_outcome_disagreement(
    evaluation: &mut ActionEvaluation,
    call: FullCompletionProjection,
    pass: FullCompletionProjection,
) {
    if !policy_mode().robust() {
        return;
    }
    // This is not a staged veto. A call can still win when its common return
    // covers the allowance. The term records the extra trust required when a
    // terminal axis moves in the wrong direction relative to pass.
    evaluation.uncertainty_terms.outcome_disagreement =
        call_outcome_disagreement_penalty(call, pass);
    evaluation.model_uncertainty_penalty = evaluation.uncertainty_terms.total();
    refresh_policy_utility(evaluation);
}

fn call_outcome_disagreement_penalty(
    call: FullCompletionProjection,
    pass: FullCompletionProjection,
) -> f64 {
    (pass.win() - call.win()).max(0.0) * 6_000.0
        + (call.deal_in - pass.deal_in).max(0.0) * 9_000.0
        + (call.deal_in_rank_loss - pass.deal_in_rank_loss).max(0.0) * 6_000.0
}

fn style_terms(
    style: StyleProfile,
    action_type: ActionType,
    projection: FullCompletionProjection,
) -> StyleTerms {
    let intensity = style.intensity();
    let is_call = matches!(
        action_type,
        ActionType::Chi | ActionType::Pon | ActionType::Daiminkan
    );
    let is_riichi = action_type == ActionType::Riichi;
    // These are preferences over one immutable terminal forecast, not a
    // second probability estimate. All terms are points-equivalent and named.
    StyleTerms {
        call_preference: style.call * intensity * if is_call { 650.0 } else { 0.0 },
        speed_preference: style.speed
            * intensity
            * (projection.win() * 1_400.0 + projection.tenpai_within_three_cycles * 500.0
                - projection.expected_cycles_to_tenpai * 35.0),
        value_preference: style.value
            * intensity
            * (projection.win_mangan_or_more * 1_800.0 + projection.win_haneman_or_more * 2_600.0),
        safety_preference: style.safety
            * intensity
            * (-projection.deal_in * 4_500.0 - projection.deal_in_rank_loss * 6_500.0),
        riichi_preference: style.riichi
            * intensity
            * riichi_fixed_preference_scale(
                style.id,
                configuration_value(RIICHI_FIXED_PREFERENCE_ENV).as_deref(),
            )
            * if is_riichi { 600.0 } else { 0.0 },
    }
}

fn riichi_fixed_preference_scale(style_id: &str, configured: Option<&str>) -> f64 {
    match configured {
        // Neutralize only the default Level 5 style's direct riichi taste.
        // Explicit pressure/value/defensive styles keep their documented
        // personality; every style still shares the same terminal return.
        Some("neutral-v1") if style_id == StyleProfile::STRATEGIC_RESILIENT.id => 0.0,
        Some("half-v1") => 0.5,
        _ => 1.0,
    }
}

fn select_candidate(evaluations: &[ActionEvaluation], style: StyleProfile) -> Option<usize> {
    let best_policy = evaluations
        .iter()
        .filter(|value| value.eligible_for_selection)
        .map(|value| value.policy_utility)
        .filter(|value| value.is_finite())
        .max_by(f64::total_cmp)?;
    let budget = style.ev_budget();
    evaluations
        .iter()
        .enumerate()
        .filter(|(_, value)| {
            value.eligible_for_selection
                && value.base_match_utility.is_finite()
                && value.policy_utility + budget + 1.0e-9 >= best_policy
        })
        .max_by(|(_, left), (_, right)| {
            left.total_utility
                .total_cmp(&right.total_utility)
                .then_with(|| left.base_match_utility.total_cmp(&right.base_match_utility))
                .then_with(|| right.action.repr().cmp(&left.action.repr()))
        })
        .map(|(index, _)| index)
}

fn neutral_persona() -> CpuPersona {
    CpuPersona {
        id: "orbit-unified-neutral",
        name: "オービット",
        style: "確率推定を性格から分離した中立推定",
        speed_weight: 1.0,
        value_weight: 1.0,
        safety_weight: 1.0,
        call_weight: 1.0,
        placement_weight: 1.0,
    }
}

fn configured_number(name: &str, fallback: f64, minimum: f64, maximum: f64) -> f64 {
    configuration_value(name)
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|value| value.is_finite())
        .unwrap_or(fallback)
        .clamp(minimum, maximum)
}

fn configuration_value(name: &str) -> Option<String> {
    {
        let _ = name;
        None
    }
}
