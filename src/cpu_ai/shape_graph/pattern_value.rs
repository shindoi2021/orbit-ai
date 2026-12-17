//! Finite-horizon local shape guidance, without teacher labels or point bonuses.
//! Two-tile shapes form a Bellman graph: draw, finish a meld, or retain any
//! two tiles. Singles can grow through that graph. Compound four/five-tile
//! waits retain head allocation and multiwaits. A role DP combines disjoint
//! blocks into four melds and one head; no physical tile is used twice.
//!
//! The product of block potentials is a heuristic, NOT whole-hand win
//! probability: blocks compete for the same draws and local transitions use
//! fixed marginal draw probabilities. The surrounding wall MCTS alone uses
//! conserved inventories without replacement and measures completion.
use super::*;

const IMPOSSIBLE: f64 = f64::NEG_INFINITY;
type Roles = [f64; 10];

fn pair_index(a: usize, b: usize) -> usize {
    let (a, b) = (a.min(b), a.max(b));
    a * 9 - a * a.saturating_sub(1) / 2 + b - a
}
fn meld(a: usize, b: usize, c: usize) -> bool {
    let mut ranks = [a, b, c];
    ranks.sort_unstable();
    ranks[0] == ranks[2] || (ranks[1] == ranks[0] + 1 && ranks[2] == ranks[1] + 1)
}

/// Holding the current exact wait for all remaining own draws. A generalized
/// hypergeometric approximation accepts fractional expected copies directly.
pub(super) fn hold_value(copies: f64, total: f64, draws: u8) -> f64 {
    if total <= 0.0 || copies <= 0.0 || draws == 0 {
        return 0.0;
    }
    1.0 - (0..draws)
        .map(|n| (1.0 - copies / (total - f64::from(n)).max(1.0)).clamp(0.0, 1.0))
        .product::<f64>()
}

struct Suit {
    live: [f64; 9],
    total: f64,
    draws: u8,
    pairs: Vec<[f64; 45]>,
    singles: Vec<[f64; 9]>,
    memo: HashMap<usize, Roles>,
}
impl Suit {
    fn new(live: [f64; 9], total: f64, draws: u8) -> Self {
        let probabilities = live.map(|n| n / total.max(1.0));
        let miss = (1.0 - probabilities.iter().sum::<f64>()).max(0.0);
        let mut pairs = vec![[0.0; 45]; usize::from(draws) + 1];
        let mut singles = vec![[0.0; 9]; usize::from(draws) + 1];
        for h in 1..=usize::from(draws) {
            for a in 0..9 {
                for b in a..9 {
                    let index = pair_index(a, b);
                    pairs[h][index] = miss * pairs[h - 1][index]
                        + (0..9)
                            .map(|c| {
                                let next = if meld(a, b, c) {
                                    1.0
                                } else {
                                    pairs[h - 1][index]
                                        .max(pairs[h - 1][pair_index(a, c)])
                                        .max(pairs[h - 1][pair_index(b, c)])
                                };
                                probabilities[c] * next
                            })
                            .sum::<f64>();
                }
                singles[h][a] = miss * singles[h - 1][a]
                    + (0..9)
                        .map(|b| probabilities[b] * pairs[h - 1][pair_index(a, b)])
                        .sum::<f64>();
            }
        }
        Self {
            live,
            total,
            draws,
            pairs,
            singles,
            memo: HashMap::new(),
        }
    }
    fn block(&self, counts: &[u8; 9], size: u8) -> Vec<(usize, f64)> {
        let ranks: Vec<_> = (0..9)
            .flat_map(|t| std::iter::repeat_n(t, usize::from(counts[t])))
            .collect();
        match size {
            1 => vec![
                (1, hold_value(self.live[ranks[0]], self.total, self.draws)),
                (2, self.singles[usize::from(self.draws)][ranks[0]]),
            ],
            2 => {
                let mut roles = vec![(
                    2,
                    self.pairs[usize::from(self.draws)][pair_index(ranks[0], ranks[1])],
                )];
                if ranks[0] == ranks[1] {
                    roles.push((1, 1.0));
                }
                roles
            }
            3 if meld(ranks[0], ranks[1], ranks[2]) => vec![(2, 1.0)],
            4 | 5 => {
                let role = if size == 4 { 3 } else { 4 };
                let mut waits = 0.0;
                for t in 0..9 {
                    if counts[t] < 4
                        && suit_catalog()[suit_key(counts) + POW5[t]] & (1 << role) != 0
                    {
                        waits += self.live[t];
                    }
                }
                vec![(role, hold_value(waits, self.total, self.draws))]
            }
            _ => Vec::new(),
        }
    }
    fn profile(&mut self, counts: [u8; 9]) -> Roles {
        let key = suit_key(&counts);
        if let Some(value) = self.memo.get(&key) {
            return *value;
        }
        let Some(first) = counts.iter().position(|&n| n > 0) else {
            let mut result = [IMPOSSIBLE; 10];
            result[0] = 0.0;
            return result;
        };
        // Skip a surplus tile, or consume a block containing it. All
        // alternatives share the same role/head cap when later combined.
        let mut rest = counts;
        rest[first] -= 1;
        let mut result = self.profile(rest);
        let mut subsets = Vec::new();
        fn enumerate(
            counts: &[u8; 9],
            first: usize,
            at: usize,
            size: u8,
            block: &mut [u8; 9],
            out: &mut Vec<([u8; 9], u8)>,
        ) {
            if at == 9 {
                if size > 0 {
                    out.push((*block, size));
                }
                return;
            }
            for n in u8::from(at == first)..=counts[at].min(5 - size) {
                block[at] = n;
                enumerate(counts, first, at + 1, size + n, block, out);
            }
            block[at] = 0;
        }
        enumerate(&counts, first, 0, 0, &mut [0; 9], &mut subsets);
        for (block, size) in subsets {
            let roles = self.block(&block, size);
            if !roles.iter().any(|&(_, p)| p > 0.0) {
                continue;
            }
            let rest = std::array::from_fn(|t| counts[t] - block[t]);
            let profile = self.profile(rest);
            for (role, probability) in roles {
                if probability <= 0.0 {
                    continue;
                }
                for other in 0..10 {
                    if role / 2 + other / 2 <= 4 && role % 2 + other % 2 <= 1 {
                        let joined = 2 * (role / 2 + other / 2) + role % 2 + other % 2;
                        result[joined] = result[joined].max(profile[other] + probability.ln());
                    }
                }
            }
        }
        self.memo.insert(key, result);
        result
    }
}

fn combine(left: Roles, right: Roles) -> Roles {
    let mut result = [IMPOSSIBLE; 10];
    for a in 0..10 {
        for b in 0..10 {
            if a / 2 + b / 2 <= 4 && a % 2 + b % 2 <= 1 {
                let role = 2 * (a / 2 + b / 2) + a % 2 + b % 2;
                result[role] = result[role].max(left[a] + right[b]);
            }
        }
    }
    result
}

pub(super) struct Evaluator {
    suits: [Suit; 3],
    live: [f64; 34],
    total: f64,
    draws: u8,
}
impl Evaluator {
    pub fn new(live: [f64; 34], draws: u8) -> Self {
        let total = live.iter().sum();
        Self {
            suits: std::array::from_fn(|s| {
                Suit::new(std::array::from_fn(|t| live[s * 9 + t]), total, draws)
            }),
            live,
            total,
            draws,
        }
    }
    pub fn value(&mut self, counts: &[u8; 34]) -> f64 {
        let mut result = [IMPOSSIBLE; 10];
        result[0] = 0.0;
        for s in 0..3 {
            result = combine(
                result,
                self.suits[s].profile(std::array::from_fn(|t| counts[s * 9 + t])),
            );
        }
        for t in 27..34 {
            let mut honor = [IMPOSSIBLE; 10];
            honor[0] = 0.0;
            if counts[t] > 0 {
                honor[1] = if counts[t] >= 2 {
                    0.0
                } else {
                    hold_value(self.live[t], self.total, self.draws).ln()
                };
                honor[2] = if counts[t] >= 3 {
                    0.0
                } else if counts[t] == 2 {
                    hold_value(self.live[t], self.total, self.draws).ln()
                } else if self.draws >= 2 && self.live[t] > 1.0 {
                    // Fixed-marginal binomial approximation for two copies,
                    // capped by the available expected stock.
                    let p = self.live[t] / self.total.max(1.0);
                    (1.0 - (1.0 - p).powi(i32::from(self.draws))
                        - f64::from(self.draws) * p * (1.0 - p).powi(i32::from(self.draws - 1)))
                    .max(0.0)
                    .ln()
                } else {
                    IMPOSSIBLE
                };
            }
            result = combine(result, honor);
        }
        result[9].exp().clamp(0.0, 1.0)
    }
}
