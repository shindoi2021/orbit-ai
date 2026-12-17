//! Information-set tree search through the remaining own draws. Fractional
//! expected inventories generate conserved integer wall scenarios; choices
//! never see the scenario's unobserved future tiles. This is structural reach
//! probability, not legal-win probability or point EV.
use super::*;

const TRAIN: usize = 192;
const EVALUATE: usize = 192;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::cpu_ai) struct Availability {
    #[serde(serialize_with = "serialize_array")]
    pub public_remaining: [f64; 34],
    #[serde(serialize_with = "serialize_opponents")]
    pub opponent_expected: [[f64; 34]; 4],
    #[serde(serialize_with = "serialize_array")]
    pub outside_opponent_hands: [f64; 34],
    #[serde(serialize_with = "serialize_array")]
    pub dead_wall_expected: [f64; 34],
    #[serde(serialize_with = "serialize_array")]
    pub live_wall_expected: [f64; 34],
}

fn serialize_array<S: serde::Serializer>(
    values: &[f64; 34],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    values.as_slice().serialize(serializer)
}
fn serialize_opponents<S: serde::Serializer>(
    values: &[[f64; 34]; 4],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    values
        .iter()
        .map(|row| row.as_slice())
        .collect::<Vec<_>>()
        .serialize(serializer)
}

impl Availability {
    fn new(decision: &CpuDecisionContext) -> Self {
        let public_remaining = std::array::from_fn(|t| decision.public.public_remaining(t));
        let opponent_expected = decision.opponent_beliefs.joint_opponent_counts;
        let outside_opponent_hands = std::array::from_fn(|t| {
            (public_remaining[t] - opponent_expected.iter().map(|row| row[t]).sum::<f64>()).max(0.0)
        });
        let dead_wall_expected = decision.opponent_beliefs.dead_wall_copies;
        let live_wall_expected = std::array::from_fn(|t| {
            (outside_opponent_hands[t] - dead_wall_expected[t]).clamp(0.0, public_remaining[t])
        });
        Self {
            public_remaining,
            opponent_expected,
            outside_opponent_hands,
            dead_wall_expected,
            live_wall_expected,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::cpu_ai) struct Slice {
    pub own_draws_elapsed: u8,
    pub completed_by_now: f64,
    /// Noncompleted paths only; completed + these seven bins sum to one.
    pub shanten_probability: [f64; 7],
    pub wide_live_tenpai: f64,
    pub expected_live_wait_copies: f64,
    pub race_completed_by_now: Option<f64>,
    pub race_ended_by_now: Option<f64>,
    pub race_shanten_probability: Option<[f64; 7]>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::cpu_ai) struct Route {
    pub discard_variant: u8,
    pub initial_pattern_value: Option<f64>,
    pub timeline: Vec<Slice>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::cpu_ai) struct Diagnostics {
    pub availability: Availability,
    pub train_scenarios: usize,
    pub evaluation_scenarios: usize,
    pub tree_decision_nodes: usize,
    pub decision_edges: usize,
    pub decisions_with_all_actions_visited: usize,
    pub normal_turn_clock: bool,
    pub opponents_end_hand_modelled: bool,
    pub pattern_guidance: bool,
    pub guidance_preserves_immediate_ukeire: bool,
    pub guidance_root_draws: u8,
    pub pattern_choice_states: usize,
    pub pattern_changed_greedy_choices: usize,
    pub closed_survival_before_own_draw: Option<Vec<f64>>,
    pub forecast_uses_conserved_normal_wall: bool,
    pub routes: Vec<Route>,
}

/// A wall mean is an expectation, not a physical inventory. Dependent
/// rounding preserves each mean and the integer total. Each type has floor
/// or ceil copies, never more than its certain public physical bound.
fn rounded_wall(pool: &[f64; 34], random: &mut Random) -> [u8; 34] {
    let mut result = pool.map(|n| n.max(0.0).floor() as u8);
    let mut fractions = std::array::from_fn::<_, 34, _>(|t| pool[t] - f64::from(result[t]));
    loop {
        let indices: Vec<_> = (0..34)
            .filter(|&t| fractions[t] > 1e-10 && fractions[t] < 1.0 - 1e-10)
            .take(2)
            .collect();
        if indices.len() < 2 {
            break;
        }
        let (a, b) = (indices[0], indices[1]);
        let up = (1.0 - fractions[a]).min(fractions[b]);
        let down = fractions[a].min(1.0 - fractions[b]);
        if random.unit() < down / (up + down) {
            fractions[a] += up;
            fractions[b] -= up;
        } else {
            fractions[a] -= down;
            fractions[b] += down;
        }
    }
    for t in 0..34 {
        result[t] += u8::from(fractions[t] >= 0.5);
    }
    debug_assert_eq!(
        result.iter().map(|&n| usize::from(n)).sum::<usize>(),
        pool.iter().sum::<f64>().round() as usize
    );
    result
}

struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut n = self.0;
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((n ^ (n >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn scenarios(pool: &[f64; 34], count: usize, seed: u64) -> Vec<Vec<u8>> {
    let mut random = Random(seed);
    (0..count)
        .map(|_| {
            let mut wall = rounded_wall(pool, &mut random);
            let total = wall.iter().map(|&n| usize::from(n)).sum::<usize>();
            let mut own = Vec::new();
            for tick in 1..=total {
                let weights = wall.map(f64::from);
                let tile =
                    sample_weighted_index(&weights, random.unit()).expect("nonempty sampled wall");
                wall[tile] -= 1;
                // Current player's draw is already in the 14-tile root hand.
                // Three other normal draws precede this player's next draw.
                if tick % 4 == 0 {
                    own.push(tile as u8);
                }
            }
            own
        })
        .collect()
}

pub(super) fn forecast_scenario(pool: &[f64; 34], sample: usize) -> Vec<u8> {
    // Separate from the training and structural evaluation seeds. Each sample
    // is independently indexed, so a 32-sample screen is a prefix of 160.
    let seed = 0x3c6ef372fe94f82bu64.wrapping_add((sample as u64).wrapping_mul(0x9e3779b97f4a7c15));
    scenarios(pool, 1, seed).pop().unwrap()
}

pub(super) fn conditional_live(pool: &[f64; 34], drawn: &[u8; 34]) -> [f64; 34] {
    let total = pool.iter().sum::<f64>();
    let elapsed = drawn.iter().map(|&n| f64::from(n)).sum::<f64>();
    let share = ((total - 4.0 * elapsed).max(0.0) / (total - elapsed).max(1.0)).clamp(0.0, 1.0);
    std::array::from_fn(|t| conditional_remaining(pool[t], drawn[t]) * share)
}

fn survival_curve(calibrations: &[CompletionCycleCalibration]) -> Vec<f64> {
    let mut result = vec![1.0];
    for c in calibrations {
        result.push(
            result.last().unwrap()
                * (1.0 - c.opponent_win_before_next_draw).clamp(0.0, 1.0)
                * (1.0 - c.exhaustive_before_next_draw).clamp(0.0, 1.0),
        );
    }
    result
}

/// Marginal size-biasing for our observed draws. The dependencies between
/// columns remain approximated here; actual chance paths always come from
/// the conserved sampled wall. This quantity is only rollout guidance.
fn conditional_remaining(mean: f64, seen: u8) -> f64 {
    let low = mean.floor();
    let fraction = mean - low;
    let likelihood = |n: f64| {
        if n < f64::from(seen) {
            return 0.0;
        }
        (0..seen).fold(1.0, |p, k| p * (n - f64::from(k)))
    };
    let a = (1.0 - fraction) * likelihood(low);
    let b = fraction * likelihood(low + 1.0);
    if a + b <= 1e-12 {
        0.0
    } else {
        (a * (low - f64::from(seen)).max(0.0) + b * (low + 1.0 - f64::from(seen)).max(0.0))
            / (a + b)
    }
}

#[derive(Clone, Copy)]
struct Outcome {
    completed: bool,
    shanten: i8,
    waits: f64,
    wide: bool,
    credit: f64,
}
impl Default for Outcome {
    fn default() -> Self {
        Self {
            completed: false,
            shanten: 0,
            waits: 0.0,
            wide: false,
            credit: 1.0,
        }
    }
}

#[derive(Clone, Default)]
struct Stats {
    visits: u32,
    completed: f64,
    tenpai: f64,
    shanten: f64,
    waits: f64,
}
impl Stats {
    fn add(&mut self, result: Outcome) {
        self.visits += 1;
        self.completed += f64::from(result.completed) * result.credit;
        self.tenpai += f64::from(result.completed || result.shanten == 0) * result.credit;
        self.shanten +=
            f64::from(if result.completed { -1 } else { result.shanten }) * result.credit;
        self.waits += result.waits * result.credit;
    }
    fn mean(&self, value: f64) -> f64 {
        value / f64::from(self.visits.max(1))
    }
    fn compare(&self, other: &Self) -> Ordering {
        self.mean(self.completed)
            .total_cmp(&other.mean(other.completed))
            .then_with(|| self.mean(self.tenpai).total_cmp(&other.mean(other.tenpai)))
            .then_with(|| {
                other
                    .mean(other.shanten)
                    .total_cmp(&self.mean(self.shanten))
            })
            .then_with(|| self.mean(self.waits).total_cmp(&other.mean(other.waits)))
    }
    fn exploration_score(&self, total: u32) -> f64 {
        // Search allocation only; these weights never become point bonuses
        // or the reported completion probability / final root ranking.
        self.mean(self.completed) + 0.15 * self.mean(self.tenpai)
            - 0.02 * self.mean(self.shanten) / 6.0
            + 1.2 * (f64::from(total.max(2)).ln() / f64::from(self.visits)).sqrt()
    }
}

struct Node {
    choices: Vec<(u8, Stats)>,
    visits: u32,
}
struct Search {
    shape: Planner,
    tree: HashMap<Key, Node>,
    greedy: HashMap<Key, u8>,
    total_wall: f64,
    refined: bool,
    preserve_ukeire: bool,
    pattern_choice_states: usize,
    pattern_changed_greedy_choices: usize,
    guides: HashMap<[u8; 34], super::pattern_value::Evaluator>,
    survival: Option<Vec<f64>>,
}

impl Search {
    fn new(pool: [f64; 34]) -> Self {
        Self {
            total_wall: pool.iter().sum(),
            refined: false,
            preserve_ukeire: false,
            pattern_choice_states: 0,
            pattern_changed_greedy_choices: 0,
            guides: HashMap::new(),
            shape: Planner {
                pool,
                structures: HashMap::new(),
                values: HashMap::new(),
                advice: HashMap::new(),
            },
            tree: HashMap::new(),
            greedy: HashMap::new(),
            survival: None,
        }
    }
    fn live(&self, key: Key) -> [f64; 34] {
        conditional_live(&self.shape.pool, &key.drawn)
    }
    fn credit(&self, step: usize) -> f64 {
        self.survival
            .as_ref()
            .map_or(1.0, |s| s[step.min(s.len() - 1)])
    }
    fn outcome(&mut self, key: Key) -> Outcome {
        let structure = self.shape.structure(key.counts);
        let live = self.live(key);
        let waits = (0..34)
            .filter(|&t| structure.waits & (1 << t) != 0)
            .map(|t| live[t])
            .sum();
        let types = (0..34)
            .filter(|&t| structure.waits & (1 << t) != 0 && live[t] > 0.01)
            .count();
        Outcome {
            completed: false,
            shanten: structure.shanten,
            waits,
            wide: structure.shanten == 0
                && types >= 2
                && (if self.refined {
                    self.held_wait_value(key, structure, &live) >= 0.5
                } else {
                    waits >= 6.0
                })
                && structure.waits & key.furiten == 0,
            credit: self.credit(key.drawn.iter().map(|&n| usize::from(n)).sum()),
        }
    }
    fn remaining_draws(&self, key: Key) -> u8 {
        if self.preserve_ukeire {
            // The wall allocation has an integer total, but its floating
            // sum can be 67.99999999999999. Do not truncate that to 16.
            let clock = self.total_wall.round() as u8 / 4;
            return clock.saturating_sub(key.drawn.iter().sum::<u8>());
        }
        let elapsed = key.drawn.iter().map(|&n| f64::from(n)).sum::<f64>();
        ((self.total_wall - 4.0 * elapsed).max(0.0) / 4.0).floor() as u8
    }
    fn held_wait_value(&self, key: Key, structure: Structure, live: &[f64; 34]) -> f64 {
        let copies = (0..34)
            .filter(|&t| structure.waits & (1 << t) != 0)
            .map(|t| live[t])
            .sum();
        super::pattern_value::hold_value(copies, live.iter().sum(), self.remaining_draws(key))
    }
    fn pattern_value(
        &mut self,
        key: Key,
        evaluator: &mut super::pattern_value::Evaluator,
        live: &[f64; 34],
    ) -> f64 {
        let structure = self.shape.structure(key.counts);
        if structure.shanten == 0 {
            self.held_wait_value(key, structure, live)
        } else {
            evaluator.value(&key.counts)
        }
    }
    fn after_discard(mut key: Key, tile: u8) -> Key {
        key.counts[usize::from(tile)] -= 1;
        key.furiten |= 1 << tile;
        key
    }
    fn choices(&mut self, drawn: Key) -> Vec<u8> {
        let live = self.live(drawn);
        let mut options: Vec<_> = (0..34)
            .filter(|&t| drawn.counts[t] > 0)
            .map(|t| {
                let next = Self::after_discard(drawn, t as u8);
                let structure = self.shape.structure(next.counts);
                let ukeire: f64 = (0..34)
                    .filter(|&d| structure.effective & (1 << d) != 0)
                    .map(|d| live[d])
                    .sum();
                (t as u8, structure.shanten, ukeire)
            })
            .collect();
        options.sort_by(|a, b| {
            a.1.cmp(&b.1)
                .then_with(|| b.2.total_cmp(&a.2))
                .then_with(|| a.0.cmp(&b.0))
        });
        if self.refined && self.remaining_draws(drawn) > 0 {
            let original = options[0].0;
            let minimum = options[0].1;
            let maximum_ukeire = options[0].2;
            let is_best_progress = |s: i8, u: f64| s == minimum && u >= maximum_ukeire - 1e-9;
            if self.preserve_ukeire
                && options
                    .iter()
                    .filter(|&&(_, s, u)| is_best_progress(s, u))
                    .count()
                    < 2
            {
                return options.into_iter().map(|r| r.0).collect();
            }
            let mut evaluator = self.guides.remove(&drawn.drawn).unwrap_or_else(|| {
                super::pattern_value::Evaluator::new(live, self.remaining_draws(drawn))
            });
            // Shanten remains the primary rollout ordering. Within that
            // distance, use disjoint-block future shape potential instead
            // of reverting to immediate ukeire alone. All discards remain
            // registered as explorable tree actions.
            let mut values: Vec<_> = options
                .iter()
                .map(|&(t, s, u)| {
                    let key = Self::after_discard(drawn, t);
                    (
                        t,
                        s,
                        u,
                        if s == minimum && (!self.preserve_ukeire || is_best_progress(s, u)) {
                            self.pattern_value(key, &mut evaluator, &live)
                        } else {
                            0.0
                        },
                    )
                })
                .collect();
            self.guides.insert(drawn.drawn, evaluator);
            values.sort_by(|a, b| {
                a.1.cmp(&b.1)
                    .then_with(|| {
                        if self.preserve_ukeire {
                            is_best_progress(b.1, b.2).cmp(&is_best_progress(a.1, a.2))
                        } else {
                            std::cmp::Ordering::Equal
                        }
                    })
                    .then_with(|| {
                        if self.preserve_ukeire && !is_best_progress(a.1, a.2) {
                            b.2.total_cmp(&a.2)
                        } else {
                            std::cmp::Ordering::Equal
                        }
                    })
                    .then_with(|| b.3.total_cmp(&a.3))
                    .then_with(|| b.2.total_cmp(&a.2))
                    .then_with(|| a.0.cmp(&b.0))
            });
            self.pattern_choice_states += 1;
            self.pattern_changed_greedy_choices += usize::from(values[0].0 != original);
            return values.into_iter().map(|r| r.0).collect();
        }
        options.into_iter().map(|a| a.0).collect()
    }
    fn choose(&mut self, drawn: Key, train: bool) -> (u8, bool) {
        if !train {
            if let Some(node) = self.tree.get(&drawn) {
                if let Some((tile, _)) = node
                    .choices
                    .iter()
                    .filter(|(_, s)| s.visits > 0)
                    .max_by(|a, b| a.1.compare(&b.1).then_with(|| b.0.cmp(&a.0)))
                {
                    return (*tile, false);
                }
            }
            if let Some(&tile) = self.greedy.get(&drawn) {
                return (tile, false);
            }
            let tile = self.choices(drawn)[0];
            self.greedy.insert(drawn, tile);
            return (tile, false);
        }
        let new = !self.tree.contains_key(&drawn);
        if new {
            let choices = self
                .choices(drawn)
                .into_iter()
                .map(|t| (t, Stats::default()))
                .collect();
            self.tree.insert(drawn, Node { choices, visits: 0 });
        }
        let node = &self.tree[&drawn];
        // Every physical discard type can be explored, including a temporary
        // shanten increase. There is no three-representative beam.
        let tile = node
            .choices
            .iter()
            .find(|(_, s)| s.visits == 0)
            .map(|(t, _)| *t)
            .unwrap_or_else(|| {
                node.choices
                    .iter()
                    .max_by(|a, b| {
                        a.1.exploration_score(node.visits)
                            .total_cmp(&b.1.exploration_score(node.visits))
                            .then_with(|| b.0.cmp(&a.0))
                    })
                    .unwrap()
                    .0
            });
        (tile, new)
    }
    fn simulate(&mut self, key: Key, stream: &[u8], train: bool) -> Outcome {
        if stream.is_empty() {
            return self.outcome(key);
        }
        let tile = usize::from(stream[0]);
        assert!(
            key.counts[tile] < 4,
            "sampled wall cannot contain a fifth physical copy"
        );
        let mut drawn = key;
        drawn.counts[tile] += 1;
        drawn.drawn[tile] += 1;
        if complete(&drawn.counts) {
            return Outcome {
                completed: true,
                shanten: -1,
                credit: self.credit(drawn.drawn.iter().map(|&n| usize::from(n)).sum()),
                ..Default::default()
            };
        }
        let (discard, new) = self.choose(drawn, train);
        let result = self.simulate(
            Self::after_discard(drawn, discard),
            &stream[1..],
            train && !new,
        );
        if train {
            let node = self.tree.get_mut(&drawn).unwrap();
            node.visits += 1;
            node.choices
                .iter_mut()
                .find(|(t, _)| *t == discard)
                .unwrap()
                .1
                .add(result);
        }
        result
    }
    fn evaluate(
        &mut self,
        root: Key,
        streams: &[Vec<u8>],
        variant: u8,
        horizon: u8,
    ) -> (Root, Route) {
        let mut timeline: Vec<_> = (0..=horizon)
            .map(|step| Slice {
                own_draws_elapsed: step,
                completed_by_now: 0.0,
                shanten_probability: [0.0; 7],
                wide_live_tenpai: 0.0,
                expected_live_wait_copies: 0.0,
                race_completed_by_now: self.survival.as_ref().map(|_| 0.0),
                race_ended_by_now: self.survival.as_ref().map(|_| 0.0),
                race_shanten_probability: self.survival.as_ref().map(|_| [0.0; 7]),
            })
            .collect();
        let mass = 1.0 / streams.len() as f64;
        let mut value = Value::default();
        let initial_pattern_value = if self.refined {
            let live = self.live(root);
            let mut evaluator = super::pattern_value::Evaluator::new(live, horizon);
            Some(self.pattern_value(root, &mut evaluator, &live))
        } else {
            None
        };
        for stream in streams {
            let mut key = root;
            let mut completed = false;
            let mut ready = false;
            let mut wide = false;
            let mut good_shape: f64 = 0.0;
            let mut completion_credit = 1.0;
            let mut ready_credit = 0.0;
            for step in 0..=usize::from(horizon) {
                if step > 0 && !completed {
                    let tile = usize::from(stream[step - 1]);
                    assert!(key.counts[tile] < 4);
                    key.counts[tile] += 1;
                    key.drawn[tile] += 1;
                    if complete(&key.counts) {
                        completed = true;
                        completion_credit = self.credit(step);
                    } else {
                        let (discard, _) = self.choose(key, false);
                        key = Self::after_discard(key, discard);
                    }
                }
                let outcome = if completed {
                    Outcome {
                        completed: true,
                        shanten: -1,
                        ..Default::default()
                    }
                } else {
                    self.outcome(key)
                };
                if !ready && (completed || outcome.shanten == 0) {
                    ready_credit = self.credit(step);
                }
                ready |= completed || outcome.shanten == 0;
                wide |= outcome.wide;
                if self.refined && !completed && outcome.shanten == 0 {
                    let live = self.live(key);
                    let structure = self.shape.structure(key.counts);
                    good_shape = good_shape
                        .max(self.credit(step) * self.held_wait_value(key, structure, &live));
                }
                let slice = &mut timeline[step];
                slice.completed_by_now += mass * f64::from(completed);
                if !completed {
                    slice.shanten_probability[outcome.shanten.clamp(0, 6) as usize] += mass;
                }
                slice.wide_live_tenpai += mass * f64::from(outcome.wide);
                slice.expected_live_wait_copies += mass * outcome.waits;
                if let Some(race_completed) = &mut slice.race_completed_by_now {
                    let active = if completed {
                        completion_credit
                    } else {
                        self.credit(step)
                    };
                    *race_completed += mass * f64::from(completed) * active;
                    *slice.race_ended_by_now.as_mut().unwrap() += mass * (1.0 - active);
                    if !completed {
                        slice.race_shanten_probability.as_mut().unwrap()
                            [outcome.shanten.clamp(0, 6) as usize] += mass * active;
                    }
                }
                if step == usize::from(horizon.min(2)) {
                    value.completed_within_two += mass * f64::from(completed);
                }
                if step == usize::from(horizon) {
                    value.potential += mass * f64::from(completed) * completion_credit;
                    value.completed_within_horizon += mass * f64::from(completed);
                    value.race_completed_within_horizon +=
                        mass * f64::from(completed) * completion_credit;
                    value.tenpai_at_horizon += mass * f64::from(!completed && outcome.shanten == 0);
                    value.tenpai_reached += mass
                        * if self.survival.is_some() {
                            ready_credit
                        } else {
                            f64::from(ready)
                        };
                    value.wide_live_tenpai_reached += mass * f64::from(wide);
                    value.wide_live_tenpai_at_horizon += mass * f64::from(outcome.wide);
                    value.wait_copies_at_horizon += mass * outcome.waits;
                    value.expected_shanten += mass * f64::from(outcome.shanten);
                    value.good_shape_route_value += mass
                        * if completed {
                            completion_credit.max(good_shape)
                        } else {
                            good_shape
                        };
                }
            }
        }
        (
            Root {
                discard_variant: variant,
                value,
            },
            Route {
                discard_variant: variant,
                initial_pattern_value,
                timeline,
            },
        )
    }
}

pub(super) fn prepare(
    observation: &Observation,
    decision: &CpuDecisionContext,
    actions: &[Action],
    refined: bool,
    preserve_ukeire: bool,
    race_terminal: bool,
) {
    let player = usize::from(observation.player_id);
    if !observation.melds[player].is_empty()
        || observation.riichi_declared[player]
        || observation.hands[player].len() != 14
        || has_immediate_threat(observation)
        || observation.barrier_armed_players.iter().any(|armed| *armed)
    {
        return;
    }
    let started = DiagnosticTimer::start();
    let Some(counts) = counts_of(&observation.hands[player]) else {
        return;
    };
    let availability = Availability::new(decision);
    let pool = availability.live_wall_expected;
    // Fail closed on malformed observations / allocation; don't create mass.
    if (pool.iter().sum::<f64>() - f64::from(observation.tiles_remaining)).abs() > 1e-6 {
        return;
    }
    let horizon = observation.tiles_remaining / 4;
    let training = scenarios(&pool, TRAIN, 0x6a09e667f3bcc909);
    let testing = scenarios(&pool, EVALUATE, 0xbb67ae8584caa73b);
    let mut search = Search::new(pool);
    search.refined = refined;
    search.preserve_ukeire = preserve_ukeire;
    if race_terminal {
        // The terminal forecast starts after the current discard. Reuse that
        // exact public turn bucket rather than lagging it by one discard.
        let mut after_discard = observation.clone();
        if let Some(tile) = actions
            .iter()
            .find(|a| a.action_type == ActionType::Discard)
            .and_then(|a| a.tile)
        {
            remove_tile(&mut after_discard.hands[player], tile);
            after_discard.record_simulated_discard(player, u32::from(tile));
        }
        let calibrations: Vec<_> = (0..usize::from(horizon))
            .map(|cycle| {
                completion_cycle_calibration(
                    &after_discard,
                    CompletionRoute::Closed,
                    cycle,
                    Some(decision),
                )
            })
            .collect();
        search.survival = Some(survival_curve(&calibrations));
    }
    let mut roots = Vec::new();
    let mut seen = [false; 68];
    let mut keys = Vec::new();
    for action in actions {
        if action.action_type != ActionType::Discard {
            continue;
        }
        let Some(tile) = action.tile else {
            continue;
        };
        let t = usize::from(tile / 4);
        let variant = t * 2 + usize::from(is_red_five(u32::from(tile)));
        if seen[variant] || counts[t] == 0 {
            continue;
        }
        seen[variant] = true;
        let key = Search::after_discard(
            Key {
                counts,
                drawn: [0; 34],
                furiten: river_mask(observation),
            },
            t as u8,
        );
        keys.push((key, variant as u8));
    }
    // All root actions share the same scenarios, without inspecting their
    // future contents when choosing a continuation.
    for stream in &training {
        for &(key, _) in &keys {
            search.simulate(key, stream, true);
        }
    }
    let mut routes = Vec::new();
    for &(key, variant) in &keys {
        let (root, route) = search.evaluate(key, &testing, variant, horizon);
        roots.push(root);
        routes.push(route);
    }
    let guidance_root_draws = search.remaining_draws(Key {
        counts,
        drawn: [0; 34],
        furiten: 0,
    });
    let mut advice = search.greedy;
    for (&key, node) in &search.tree {
        if let Some((tile, _)) = node
            .choices
            .iter()
            .filter(|(_, s)| s.visits > 0)
            .max_by(|a, b| a.1.compare(&b.1).then_with(|| b.0.cmp(&a.0)))
        {
            advice.insert(key, *tile);
        }
    }
    let diagnostics = Diagnostics {
        availability,
        train_scenarios: TRAIN,
        evaluation_scenarios: EVALUATE,
        tree_decision_nodes: search.tree.len(),
        decision_edges: search.tree.values().map(|n| n.choices.len()).sum(),
        decisions_with_all_actions_visited: search
            .tree
            .values()
            .filter(|n| n.choices.iter().all(|(_, s)| s.visits > 0))
            .count(),
        normal_turn_clock: true,
        opponents_end_hand_modelled: race_terminal,
        pattern_guidance: refined,
        guidance_preserves_immediate_ukeire: preserve_ukeire,
        guidance_root_draws,
        pattern_choice_states: search.pattern_choice_states,
        pattern_changed_greedy_choices: search.pattern_changed_greedy_choices,
        closed_survival_before_own_draw: search.survival.clone(),
        forecast_uses_conserved_normal_wall: race_terminal,
        routes,
    };
    let prepared = Prepared {
        roots,
        advice,
        states: search.shape.structures.len(),
        elapsed_micros: started.elapsed_micros(),
        horizon,
        long_search: Some(diagnostics),
        terminal_pool: race_terminal.then_some(pool),
    };
    let _ = decision.shape_graph.set(Arc::new(prepared));
}
