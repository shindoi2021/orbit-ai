//! Research-only draw/discard graph. Structural tables contain no teacher
//! action, outcome label, hidden hand, or context-dependent bonus.
//!
//! All 5^9 suit count vectors have an exact meld/head role mask. V5 retains
//! the two-draw graph; V6 searches remaining normal own draws; V7 adds local
//! pattern guidance and continuous good-wait route valuation. These are
//! structural estimates, NOT calibrated legal-win probability or point EV.
//! V9 discounts late routes by existing closed-reference race survival and
//! supplies the same fractional normal-wall model to terminal forecasts.
use super::*;
use riichienv_core::shanten::calc_shanten_from_counts;
use std::sync::{Arc, OnceLock};
mod long_horizon;
mod pattern_value;

const SUIT_STATES: usize = 1_953_125;
const POW5: [usize; 9] = [1, 5, 25, 125, 625, 3125, 15625, 78125, 390625];
const ENV: &str = "RIICHI_ORBIT_BENCHMARK_SHAPE_GRAPH";

fn mode(decision: &CpuDecisionContext) -> Option<String> {
    decision
        .capabilities
        .v10_planning
        .then(|| "race-terminal-v5".to_owned())
}

struct DiagnosticTimer(Option<std::time::Instant>);
impl DiagnosticTimer {
    fn start() -> Self {
        #[cfg(not(target_family = "wasm"))]
        {
            Self(Some(std::time::Instant::now()))
        }
        #[cfg(target_family = "wasm")]
        {
            Self(None)
        }
    }
    fn elapsed_micros(&self) -> u128 {
        self.0.map_or(0, |start| start.elapsed().as_micros())
    }
}

pub(super) fn enabled(decision: &CpuDecisionContext) -> bool {
    if !decision.capabilities.abstract_continuation_planning {
        return false;
    }
    matches!(
        mode(decision).as_deref(),
        Some(
            "two-draw-v1"
                | "wall-horizon-v2"
                | "shape-value-v3"
                | "shape-value-v4"
                | "race-terminal-v5"
        )
    )
}

/// Bit 2*m+h means exactly m melds and h heads use ALL tiles in this suit.
/// Enumerating complete targets, rather than choosing one decomposition,
/// preserves overlapping sequences and the alternative allocation of a head.
fn suit_catalog() -> &'static [u16] {
    static TABLE: OnceLock<Vec<u16>> = OnceLock::new();
    TABLE.get_or_init(|| {
        fn visit(table: &mut [u16], counts: &mut [u8; 9], first: usize, melds: usize) {
            let key = suit_key(counts);
            table[key] |= 1 << (2 * melds);
            for head in 0..9 {
                if counts[head] <= 2 {
                    table[key + 2 * POW5[head]] |= 1 << (2 * melds + 1);
                }
            }
            if melds == 4 {
                return;
            }
            for pattern in first..16 {
                let mut add = [0u8; 9];
                if pattern < 9 {
                    add[pattern] = 3;
                } else {
                    add[pattern - 9..pattern - 6].fill(1);
                }
                if (0..9).any(|i| counts[i] + add[i] > 4) {
                    continue;
                }
                for i in 0..9 {
                    counts[i] += add[i];
                }
                visit(table, counts, pattern, melds + 1);
                for i in 0..9 {
                    counts[i] -= add[i];
                }
            }
        }
        let mut table = vec![0; SUIT_STATES];
        visit(&mut table, &mut [0; 9], 0, 0);
        table
    })
}

fn suit_key(counts: &[u8]) -> usize {
    counts
        .iter()
        .zip(POW5)
        .map(|(&n, power)| usize::from(n) * power)
        .sum()
}

fn join_roles(left: u16, right: u16) -> u16 {
    let mut result = 0;
    for a in 0..10 {
        if left & (1 << a) == 0 {
            continue;
        }
        for b in 0..10 {
            if right & (1 << b) == 0 {
                continue;
            }
            let melds = a / 2 + b / 2;
            let heads = a % 2 + b % 2;
            if melds <= 4 && heads <= 1 {
                result |= 1 << (2 * melds + heads);
            }
        }
    }
    result
}

fn honor_roles(counts: &[u8]) -> u16 {
    let mut melds = 0;
    let mut heads = 0;
    for &count in counts {
        match count {
            0 => {}
            2 => heads += 1,
            3 => melds += 1,
            _ => return 0,
        }
    }
    if melds <= 4 && heads <= 1 {
        1 << (2 * melds + heads)
    } else {
        0
    }
}

fn complete(counts: &[u8; 34]) -> bool {
    // Closed 14-tile states only. A quad is not two pairs in chiitoitsu.
    if counts.iter().map(|&n| u16::from(n)).sum::<u16>() != 14 || counts.iter().any(|&n| n > 4) {
        return false;
    }
    if counts.iter().filter(|&&n| n == 2).count() == 7 {
        return true;
    }
    const TERMINALS: [usize; 13] = [0, 8, 9, 17, 18, 26, 27, 28, 29, 30, 31, 32, 33];
    if TERMINALS.iter().all(|&i| counts[i] > 0)
        && TERMINALS.iter().map(|&i| counts[i]).sum::<u8>() == 14
    {
        return true;
    }
    let mut roles = 1;
    for suit in 0..3 {
        roles = join_roles(
            roles,
            suit_catalog()[suit_key(&counts[suit * 9..suit * 9 + 9])],
        );
    }
    roles = join_roles(roles, honor_roles(&counts[27..]));
    roles & (1 << 9) != 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Key {
    counts: [u8; 34],
    drawn: [u8; 34],
    furiten: u64,
}

fn counts_of(hand: &[u32]) -> Option<[u8; 34]> {
    let mut counts = [0; 34];
    for &tile in hand {
        let index = (tile / 4) as usize;
        if index >= 34 || counts[index] == 4 {
            return None;
        }
        counts[index] += 1;
    }
    Some(counts)
}

fn river_mask(observation: &Observation) -> u64 {
    observation.discards[usize::from(observation.player_id)]
        .iter()
        .fold(0, |mask, &tile| mask | (1 << (tile / 4)))
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Value {
    /// Dimensionless leaf heuristic plus absorbing structural completion.
    pub potential: f64,
    pub completed_within_two: f64,
    pub completed_within_horizon: f64,
    pub tenpai_reached: f64,
    pub wide_live_tenpai_reached: f64,
    pub tenpai_at_horizon: f64,
    pub wide_live_tenpai_at_horizon: f64,
    pub wait_copies_at_horizon: f64,
    pub expected_shanten: f64,
    /// V7: expected best held-wait continuation value along the measured
    /// route. A continuous structural heuristic, never a point bonus.
    pub good_shape_route_value: f64,
    /// V9: structural completion weighted by public competing-end survival.
    /// It remains separate from legal ron/tsumo probability and point value.
    pub race_completed_within_horizon: f64,
}

impl Value {
    fn accumulate(&mut self, other: Self, probability: f64) {
        self.potential += probability * other.potential;
        self.completed_within_two += probability * other.completed_within_two;
        self.completed_within_horizon += probability * other.completed_within_horizon;
        self.tenpai_reached += probability * other.tenpai_reached;
        self.wide_live_tenpai_reached += probability * other.wide_live_tenpai_reached;
        self.tenpai_at_horizon += probability * other.tenpai_at_horizon;
        self.wide_live_tenpai_at_horizon += probability * other.wide_live_tenpai_at_horizon;
        self.wait_copies_at_horizon += probability * other.wait_copies_at_horizon;
        self.expected_shanten += probability * other.expected_shanten;
        self.good_shape_route_value += probability * other.good_shape_route_value;
        self.race_completed_within_horizon += probability * other.race_completed_within_horizon;
    }
}

#[derive(Clone, Copy)]
struct Structure {
    shanten: i8,
    effective: u64,
    waits: u64,
}

struct Planner {
    pool: [f64; 34],
    structures: HashMap<[u8; 34], Structure>,
    values: HashMap<(Key, u8), Value>,
    advice: HashMap<Key, u8>,
}

impl Planner {
    fn structure(&mut self, counts: [u8; 34]) -> Structure {
        if let Some(&value) = self.structures.get(&counts) {
            return value;
        }
        let shanten = calc_shanten_from_counts(&counts, 4);
        let mut next = counts;
        let mut effective = 0;
        let mut waits = 0;
        for tile in 0..34 {
            if counts[tile] == 4 {
                continue;
            }
            next[tile] += 1;
            if shanten == 0 {
                if complete(&next) {
                    waits |= 1 << tile;
                    effective |= 1 << tile;
                }
            } else if calc_shanten_from_counts(&next, 4) < shanten {
                effective |= 1 << tile;
            }
            next[tile] -= 1;
        }
        let value = Structure {
            shanten,
            effective,
            waits,
        };
        self.structures.insert(counts, value);
        value
    }

    fn masses(&self, drawn: &[u8; 34]) -> [f64; 34] {
        std::array::from_fn(|tile| (self.pool[tile] - f64::from(drawn[tile])).max(0.0))
    }

    fn leaf(&mut self, key: Key) -> Value {
        let structure = self.structure(key.counts);
        let live = self.masses(&key.drawn);
        let total = live.iter().sum::<f64>();
        let effective = (0..34)
            .filter(|&tile| structure.effective & (1 << tile) != 0)
            .map(|tile| live[tile])
            .sum::<f64>();
        let waits = (0..34)
            .filter(|&tile| structure.waits & (1 << tile) != 0)
            .map(|tile| live[tile])
            .sum::<f64>();
        let wait_types = (0..34)
            .filter(|&tile| structure.waits & (1 << tile) != 0 && live[tile] > 0.01)
            .count();
        // Furiten applies to the entire wait, including a dead discarded wait.
        // Tsumo remains available. This leaf models structural accessibility,
        // not a ron frequency or expected payment.
        let ron_factor = if structure.waits & key.furiten == 0 {
            1.0
        } else {
            0.0
        };
        let potential = if total <= 0.01 {
            0.0
        } else if structure.shanten == 0 {
            waits / total * (1.0 + ron_factor) * 0.5
        } else {
            effective / total * 0.25f64.powi(i32::from(structure.shanten.max(0)))
        };
        Value {
            potential,
            race_completed_within_horizon: 0.0,
            good_shape_route_value: 0.0,
            completed_within_two: 0.0,
            completed_within_horizon: 0.0,
            tenpai_reached: f64::from(structure.shanten == 0),
            wide_live_tenpai_reached: f64::from(
                structure.shanten == 0 && wait_types >= 2 && waits >= 6.0 && ron_factor > 0.0,
            ),
            tenpai_at_horizon: f64::from(structure.shanten == 0),
            wide_live_tenpai_at_horizon: f64::from(
                structure.shanten == 0 && wait_types >= 2 && waits >= 6.0 && ron_factor > 0.0,
            ),
            wait_copies_at_horizon: waits,
            expected_shanten: f64::from(structure.shanten),
        }
    }

    fn node(&mut self, key: Key, depth: u8) -> Value {
        if depth == 0 {
            return self.leaf(key);
        }
        if let Some(&value) = self.values.get(&(key, depth)) {
            return value;
        }
        let live = self.masses(&key.drawn);
        let total = live.iter().sum::<f64>();
        if total <= 0.01 {
            return self.leaf(key);
        }
        let mut result = Value::default();
        for draw in 0..34 {
            // Counts of four cannot receive a fifth tile. Positive invalid
            // mass is kept as an unchanged-state branch, never renormalized
            // into productive draws. Valid inputs normally have zero here.
            if live[draw] <= 0.0 {
                continue;
            }
            let probability = live[draw] / total;
            let mut drawn = key;
            drawn.drawn[draw] += 1;
            if key.counts[draw] == 4 {
                result.accumulate(self.node(drawn, depth - 1), probability);
                continue;
            }
            drawn.counts[draw] += 1;
            if complete(&drawn.counts) {
                result.accumulate(
                    Value {
                        potential: 1.0,
                        race_completed_within_horizon: 0.0,
                        good_shape_route_value: 0.0,
                        completed_within_two: 1.0,
                        completed_within_horizon: 1.0,
                        tenpai_reached: 1.0,
                        wide_live_tenpai_reached: 0.0,
                        tenpai_at_horizon: 0.0,
                        wide_live_tenpai_at_horizon: 0.0,
                        wait_copies_at_horizon: 0.0,
                        expected_shanten: -1.0,
                    },
                    probability,
                );
                continue;
            }
            let (next, discard, value) = self.choose_discard(drawn, depth - 1);
            self.advice.insert(drawn, discard);
            let _ = next;
            result.accumulate(value, probability);
        }
        self.values.insert((key, depth), result);
        result
    }

    fn choose_discard(&mut self, drawn: Key, depth: u8) -> (Key, u8, Value) {
        let mut branches = Vec::new();
        for discard in 0..34 {
            if drawn.counts[discard] == 0 {
                continue;
            }
            let mut next = drawn;
            next.counts[discard] -= 1;
            next.furiten |= 1 << discard;
            branches.push((next, discard as u8, self.leaf(next)));
        }
        // Decision widening: best potential, best wide-wait route and fastest
        // structural route. All chance branches remain; only future decisions
        // are approximate. Temporary loss of one shanten is permitted.
        branches.sort_by(|a, b| {
            b.2.potential
                .total_cmp(&a.2.potential)
                .then_with(|| a.1.cmp(&b.1))
        });
        let mut retained = vec![0];
        for criterion in 0..2 {
            let index = (0..branches.len())
                .max_by(|&a, &b| {
                    let left = branches[a].2;
                    let right = branches[b].2;
                    if criterion == 0 {
                        left.wide_live_tenpai_at_horizon
                            .total_cmp(&right.wide_live_tenpai_at_horizon)
                            .then_with(|| {
                                left.wait_copies_at_horizon
                                    .total_cmp(&right.wait_copies_at_horizon)
                            })
                    } else {
                        right.expected_shanten.total_cmp(&left.expected_shanten)
                    }
                    .then_with(|| left.potential.total_cmp(&right.potential))
                    .then_with(|| b.cmp(&a))
                })
                .unwrap();
            if !retained.contains(&index) {
                retained.push(index);
            }
        }
        let best_shanten = branches
            .iter()
            .map(|b| b.2.expected_shanten)
            .fold(f64::INFINITY, f64::min);
        let mut best = branches[0];
        best.2 = self.node(best.0, depth);
        for &index in retained.iter().skip(1) {
            let mut branch = branches[index];
            if branch.2.expected_shanten > best_shanten + 1.0 {
                continue;
            }
            branch.2 = self.node(branch.0, depth);
            if branch.2.potential > best.2.potential + 1e-12 {
                best = branch;
            }
        }
        best
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Root {
    pub discard_variant: u8,
    pub value: Value,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Prepared {
    pub roots: Vec<Root>,
    advice: HashMap<Key, u8>,
    pub states: usize,
    pub elapsed_micros: u128,
    pub horizon: u8,
    pub long_search: Option<long_horizon::Diagnostics>,
    pub(super) terminal_pool: Option<[f64; 34]>,
}

/// Precompute before parallel terminal rollouts, then share immutable advice.
pub(super) fn prepare(
    observation: &Observation,
    decision: &CpuDecisionContext,
    actions: &[Action],
) {
    if enabled(decision)
        && matches!(
            mode(decision).as_deref(),
            Some("wall-horizon-v2" | "shape-value-v3" | "shape-value-v4" | "race-terminal-v5")
        )
    {
        let refined = matches!(
            mode(decision).as_deref(),
            Some("shape-value-v3" | "shape-value-v4" | "race-terminal-v5")
        );
        let preserve_ukeire = matches!(
            mode(decision).as_deref(),
            Some("shape-value-v4" | "race-terminal-v5")
        );
        let race_terminal = mode(decision).as_deref() == Some("race-terminal-v5");
        long_horizon::prepare(
            observation,
            decision,
            actions,
            refined,
            preserve_ukeire,
            race_terminal,
        );
        return;
    }
    let player = usize::from(observation.player_id);
    if !enabled(decision)
        || observation.melds[player].len() > 0
        || observation.riichi_declared[player]
        || observation.hands[player].len() != 14
        || has_immediate_threat(observation)
        || observation.tiles_remaining < 8
        || observation.barrier_armed_players.iter().any(|armed| *armed)
    {
        return;
    }
    let started = DiagnosticTimer::start();
    let Some(counts) = counts_of(&observation.hands[player]) else {
        return;
    };
    let mut planner = Planner {
        pool: std::array::from_fn(|tile| decision.attack_live_copies(tile)),
        structures: HashMap::new(),
        values: HashMap::new(),
        advice: HashMap::new(),
    };
    let mut roots = Vec::new();
    let mut seen = [false; 68];
    for action in actions {
        if action.action_type != ActionType::Discard {
            continue;
        }
        let Some(tile) = action.tile else {
            continue;
        };
        let tile_type = usize::from(tile / 4);
        let variant = (tile_type * 2 + usize::from(is_red_five(u32::from(tile)))) as u8;
        if seen[usize::from(variant)] || counts[tile_type] == 0 {
            continue;
        }
        seen[usize::from(variant)] = true;
        let mut after = counts;
        after[tile_type] -= 1;
        let shanten = calc_shanten_from_counts(&after, 4);
        if !(0..=3).contains(&shanten) {
            continue;
        }
        let key = Key {
            counts: after,
            drawn: [0; 34],
            furiten: river_mask(observation) | (1 << tile_type),
        };
        roots.push(Root {
            discard_variant: variant,
            value: planner.node(key, 2),
        });
    }
    let prepared = Prepared {
        roots,
        states: planner.structures.len(),
        advice: planner.advice,
        elapsed_micros: started.elapsed_micros(),
        horizon: 2,
        long_search: None,
        terminal_pool: None,
    };
    let _ = decision.shape_graph.set(Arc::new(prepared));
}

pub(super) fn coherent_forecast(decision: &CpuDecisionContext) -> bool {
    decision
        .shape_graph
        .get()
        .is_some_and(|p| p.terminal_pool.is_some())
}

/// Independent conserved normal-wall samples, shared by root candidates and
/// screen/confirmation prefixes. Choices never receive the unobserved stream.
pub(super) fn forecast_draws(decision: &CpuDecisionContext, sample: usize) -> Option<Vec<u8>> {
    let pool = decision.shape_graph.get()?.terminal_pool.as_ref()?;
    Some(long_horizon::forecast_scenario(pool, sample))
}

/// Guidance after observed own draws only. Future calls remain an explicit
/// marginal approximation and do not expose sampled hidden opponent hands.
pub(super) fn forecast_live(decision: &CpuDecisionContext, seen: &[u8; 34]) -> Option<[f64; 34]> {
    let pool = decision.shape_graph.get()?.terminal_pool.as_ref()?;
    Some(long_horizon::conditional_live(pool, seen))
}

pub(super) fn suggested_discard(
    observation: &Observation,
    state: &FullCompletionRolloutState,
    after_draw: &[u32],
    decision: &CpuDecisionContext,
) -> Option<u8> {
    if !enabled(decision) || !state.melds.is_empty() || state.assumed_riichi {
        return None;
    }
    let prepared = decision.shape_graph.get()?;
    let mut furiten = river_mask(observation);
    for (tile, &discarded) in state.future_furiten.iter().enumerate() {
        if discarded {
            furiten |= 1 << tile;
        }
    }
    prepared
        .advice
        .get(&Key {
            counts: counts_of(after_draw)?,
            drawn: state.future_seen,
            furiten,
        })
        .copied()
}

pub(super) fn representatives(decision: &CpuDecisionContext) -> Vec<u8> {
    let Some(prepared) = decision.shape_graph.get() else {
        return Vec::new();
    };
    if prepared.long_search.is_some() && prepared.horizon == 0 {
        return Vec::new();
    }
    let mut variants = Vec::new();
    for wide in [false, true] {
        if let Some(root) = prepared.roots.iter().max_by(|a, b| {
            if wide {
                let metric = |r: &Root| {
                    if prepared.long_search.is_some() {
                        if prepared
                            .long_search
                            .as_ref()
                            .is_some_and(|d| d.pattern_guidance)
                        {
                            r.value.good_shape_route_value
                        } else {
                            r.value.wide_live_tenpai_reached
                        }
                    } else {
                        r.value.wide_live_tenpai_at_horizon
                    }
                };
                metric(a).total_cmp(&metric(b))
            } else {
                a.value.potential.total_cmp(&b.value.potential)
            }
            .then_with(|| a.value.potential.total_cmp(&b.value.potential))
            .then_with(|| b.discard_variant.cmp(&a.discard_variant))
        }) && !variants.contains(&root.discard_variant)
        {
            variants.push(root.discard_variant);
        }
    }
    variants
}
