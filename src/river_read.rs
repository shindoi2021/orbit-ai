// Public information only. Each decision is classified BEFORE adding the discarded
// tile to the set that has passed a riichi. No reconstruction by seat order.
use riichienv_core::{
    observation::Observation,
    parser::{mjai_to_tid, tid_to_mjai},
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Event<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    actor: Option<usize>,
    pai: Option<&'a str>,
    tsumogiri: Option<bool>,
}

#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Response {
    pub safe_hand: usize,
    pub safe_draw: usize,
    pub other_hand: usize,
    pub other_draw: usize,
    pub push: usize,
    pub follow: usize,
    pub pair: bool,
    pub last_safe: bool,
    last_draw: bool,
    pub skipped: u64,
    pub last: Option<usize>,
    pub since_call: usize,
    pub called: bool,
}

pub(crate) fn bit(k: usize) -> u64 {
    1u64 << k
}
fn risky(k: usize, safe: u64) -> bool {
    if k >= 27 || safe & bit(k) != 0 {
        return false;
    }
    let n = k % 9;
    (n >= 3 && safe & bit(k - 3) == 0) || (n <= 5 && safe & bit(k + 3) == 0)
}

/// Extract a complete round prefix or decline to infer chronology.
/// All four rivers, draw flags and declarations must agree with the host.
pub(crate) fn timeline(o: &Observation) -> Option<[Response; 4]> {
    let events = o.public_events();
    let mut pos = [0; 4];
    let mut out = [Response::default(); 4];
    let mut rivers = [0u64; 4];
    let mut ready = [false; 4];
    let mut pending = [false; 4];
    let mut previous = None;
    let mut sets = [0; 4];
    let mut started = false;
    for raw in events {
        let e: Event = serde_json::from_str(raw).ok()?;
        if e.kind == "start_kyoku" {
            pos = [0; 4];
            out = [Response::default(); 4];
            rivers = [0; 4];
            ready = [false; 4];
            pending = [false; 4];
            previous = None;
            sets = [0; 4];
            started = true;
            continue;
        }
        if !started
            || !matches!(
                e.kind,
                "reach"
                    | "reach_accepted"
                    | "dahai"
                    | "chi"
                    | "pon"
                    | "ankan"
                    | "kakan"
                    | "daiminkan"
            )
        {
            continue;
        }
        let seat = e.actor.filter(|a| *a < 4)?;
        let r = &mut out[seat];
        match e.kind {
            "reach" => pending[seat] = true,
            "reach_accepted" => ready[seat] = true,
            "dahai" => {
                let tile = mjai_to_tid(e.pai?)?;
                if tile >= 136 || tid_to_mjai(tile) != e.pai? {
                    return None;
                }
                let k = usize::from(tile / 4);
                let draw = e.tsumogiri?;
                if k >= 34
                    || o.discards[seat].get(pos[seat]).map(|x| *x as usize / 4) != Some(k)
                    || o.tsumogiri_flags[seat].get(pos[seat]) != Some(&draw)
                {
                    return None;
                }
                pos[seat] += 1;
                if r.called {
                    r.since_call += 1;
                }
                if ready.contains(&true) && !ready[seat] {
                    let common = (0..4)
                        .filter(|&i| ready[i])
                        .fold(!0u64, |acc, i| acc & rivers[i]);
                    let safe = common & bit(k) != 0;
                    if safe {
                        if draw {
                            r.safe_draw += 1
                        } else {
                            r.safe_hand += 1;
                            if previous == Some(k) {
                                r.follow += 1
                            }
                            r.pair |= r.last_safe && !r.last_draw && r.last == Some(k);
                        }
                    } else {
                        if draw {
                            r.other_draw += 1
                        } else {
                            r.other_hand += 1
                        }
                        let risk = (0..4).any(|i| ready[i] && risky(k, rivers[i]));
                        if risk {
                            r.push += 1
                        }
                        // After a demonstrated fold, choosing a less safe tile
                        // suggests earlier genbutsu may have run out. Never exclude them.
                        if r.safe_hand > 0 && r.push <= 1 && !draw {
                            r.skipped = common;
                        }
                    }
                    if safe || r.push > 1 {
                        r.skipped = 0;
                    }
                    r.skipped &= !bit(k);
                    r.last = Some(k);
                    r.last_safe = safe;
                    r.last_draw = draw;
                }
                for i in 0..4 {
                    if i == seat || ready[i] {
                        rivers[i] |= bit(k)
                    }
                }
                if pending[seat] {
                    ready[seat] = true;
                    pending[seat] = false;
                    // A second declaration changes the set of common safe choices.
                    for other in &mut out {
                        other.skipped = 0;
                    }
                }
                previous = Some(k);
            }
            _ => {
                if e.kind != "kakan" {
                    sets[seat] += 1;
                }
                *r = Response {
                    called: true,
                    ..Default::default()
                };
                previous = None;
            }
        }
    }
    (started
        && ready == o.riichi_declared
        && (0..4).all(|i| pos[i] == o.discards[i].len() && sets[i] == o.melds[i].len()))
    .then_some(out)
}
#[derive(Clone, Copy)]
pub(crate) struct Read {
    pub probability: f64,
    pub reason: &'static str,
    pub last_change: Option<(usize, u8, usize)>,
    response: Option<Response>,
}
impl Read {
    pub fn evidence(self) -> Vec<String> {
        let mut v = Vec::new();
        if let Some((turn, tile, streak)) = self.last_change {
            v.push(format!(
                "{}巡目に{}を手出し。その後の連続ツモ切りは{}回です。",
                turn,
                tid_to_mjai(tile),
                streak
            ));
        }
        if let Some(r) = self.response
            && r.last.is_some()
        {
            v.push(format!(
                "リーチ後の共通現物は手出し{}回、ツモ切り{}回。無筋は{}回です。",
                r.safe_hand, r.safe_draw, r.push
            ));
            if r.skipped != 0 {
                v.push("現物の手出しから別の牌に移り、現物が尽きた可能性もあります。".into());
            }
        }
        v
    }
}

pub(crate) fn read(o: &Observation, t: usize, prior: f64) -> Read {
    let river = &o.discards[t];
    let flags = &o.tsumogiri_flags[t];
    let m = o.melds[t].len();
    let open = o.melds[t].iter().any(|m| m.opened);
    let n = river.len();
    let mut result = Read {
        probability: prior,
        reason: "巡目と副露数を基準にします。",
        last_change: None,
        response: None,
    };
    if o.riichi_declared[t] {
        result.probability = 1.;
        result.reason = "リーチ宣言済みです。";
        return result;
    }
    if n == 0 || n != flags.len() {
        return result;
    }
    let trace = if o.riichi_declared.contains(&true) || (open && !o.scene_has_called[t]) {
        timeline(o).map(|a| a[t])
    } else {
        None
    };
    let since = if let Some(x) = trace.filter(|x| x.called) {
        x.since_call
    } else if o.scene_has_called[t] {
        o.scene_discards_since_last_call[t]
    } else if open {
        0
    } else {
        n
    };
    if since == 0 || since > n {
        return result;
    }
    let start = n - since;
    let last = flags[start..].iter().rposition(|d| !*d).map(|i| start + i);
    let streak = last.map_or(since, |i| n - i - 1);
    let k = last.map_or(34, |i| river[i] as usize / 4);
    let inside = k < 27 && (2..=6).contains(&(k % 9));
    let from_outer = last
        .and_then(|i| flags[start..i].iter().rposition(|d| !*d))
        .is_some_and(|j| {
            let p = river[start + j] / 4;
            p >= 27 || !(2..=6).contains(&(p % 9))
        });
    result.last_change = last.map(|i| (i + 1, river[i] as u8, streak));
    let threat = o.riichi_declared.contains(&true);
    // Smooth the step changes at turns 6, 9 and 12 in the historical prior.
    // These odds ratios are design choices reviewed on development games only.
    let phase = match m {
        0 => match n {
            15.. => 2.5,
            13.. => 1.35,
            _ => 1.,
        },
        1 => match n {
            0..=2 => 0.5,
            3..=5 => 1.,
            6..=7 => 0.65,
            8 => 1.,
            9 => 0.6,
            10 => 0.8,
            11 => 1.,
            12..=13 => 1.4,
            _ => 2.,
        },
        2 => {
            if n >= 12 {
                1.5
            } else {
                1.
            }
        }
        _ => 1.5,
    };
    let (shape, mut reason) = if last.is_none() {
        (
            1.,
            "直近の手出しが分からないため、巡目と副露数を基準にします。",
        )
    } else if inside && streak >= 2 && (open || n >= 9) {
        (
            2.0,
            "数牌の3〜7を手出しした後のツモ切りが続き、手が固まった可能性があります。",
        )
    } else if inside && (from_outer || open) {
        (
            1.35,
            if from_outer {
                "外側の牌や字牌の手出しから数牌の3〜7に移り、手の進行を見込みます。"
            } else {
                "副露後に数牌の3〜7を手放し、手の進行を警戒します。"
            },
        )
    } else if m == 1 && k >= 27 {
        (
            0.45,
            "一副露で直近の手出しが字牌なので、まだ形を整えている可能性があります。",
        )
    } else if m == 1 {
        (
            0.65,
            "一副露で外側の数牌を手放しており、手の進行を控えめに見ます。",
        )
    } else if m == 2 && streak >= 3 {
        (1.5, "二副露でツモ切りが続いています。")
    } else {
        (1., "巡目と副露数から判断します。")
    };
    let mut factor: f64 = phase * shape;
    // Two melds still leave seven concealed tiles. Early calls and repeated
    // rearrangements without middle-tile surplus are weaker than a settled hand.
    if !threat && open && (m == 1 || m == 2) && last.is_some() {
        let middle = river
            .iter()
            .filter(|&&x| x / 4 < 27 && (2..=6).contains(&((x / 4) % 9)))
            .count();
        let swaps = flags.iter().rev().take(4).filter(|&&draw| !draw).count();
        let (scale, label) = if m == 1 {
            if n >= 6 && middle <= 1 {
                (
                    0.55,
                    "一副露でも河に3〜7の数牌がほとんどなく、手が整うまで時間がかかる可能性があります。",
                )
            } else if n <= 8
                && matches!(
                    o.melds[t][0].meld_type,
                    riichienv_core::types::MeldType::Chi
                )
            {
                (
                    1.6,
                    "早い巡目のチーで順子を確定し、残りの形も進んでいる可能性があります。",
                )
            } else if middle >= 3 && n >= 6 {
                (
                    1.35,
                    "一副露ですでに3〜7の数牌を3枚以上切っており、手の進行を警戒します。",
                )
            } else {
                (1., reason)
            }
        } else if middle <= 1 && n <= 11 {
            (
                0.45,
                "二副露ですが河に3〜7の数牌がほとんどなく、形が整っていない可能性を見ます。",
            )
        } else if swaps >= 3 && n >= 6 {
            (
                0.65,
                "二副露でも直近4枚のうち3枚以上が手出しで、組み替えが続いています。",
            )
        } else if k >= 27 || (k < 27 && matches!(k % 9, 1 | 7)) {
            (
                0.7,
                "二副露後の最終手出しが字牌か2・8なので、手の進行を控えめに見ます。",
            )
        } else if inside && streak >= 2 && n >= 9 {
            (
                1.25,
                "二副露で中盤以降に3〜7を手出しし、その後の形を維持しています。",
            )
        } else {
            (1., reason)
        };
        factor *= scale;
        reason = label;
    }
    if threat {
        let fallback = || {
            let total = o.scene_post_threat_discard_counts[t];
            let safe = o.scene_post_threat_genbutsu_counts[t].min(total);
            let draws = o.scene_post_threat_tsumogiri_counts[t].min(total);
            // Only use provable lower bounds when the ordering is missing.
            Response {
                safe_hand: safe.saturating_sub(draws),
                other_draw: draws.saturating_sub(safe),
                ..Default::default()
            }
        };
        result.response = trace;
        let x = trace.unwrap_or_else(fallback);
        let (scale, label) = if x.pair && x.safe_hand >= 2 {
            (
                0.1,
                "現物を続けて手から抜いており、対子を崩して降りた可能性があります。",
            )
        } else if x.safe_hand >= 2 {
            (
                0.12,
                "リーチ後に現物を繰り返し手から抜いており、降りを強く見ます。",
            )
        } else if x.skipped != 0 {
            (
                0.4,
                "現物を手から抜いた後に現物以外を手出し。安全牌が尽きた可能性を考慮します。",
            )
        } else if x.safe_hand > 0 && x.push == 0 {
            (
                0.25,
                if x.follow > 0 {
                    "直前に通った牌を手から合わせており、降りを考慮します。"
                } else {
                    "リーチ後に現物を手から抜いており、降りを考慮します。"
                },
            )
        } else if x.safe_hand > 0 {
            (
                0.6,
                "現物の手出しと無筋の打牌が混在するため、押し引きは慎重に読みます。",
            )
        } else if x.push >= 2 || (x.push > 0 && x.other_draw > 0) {
            (2.5, "無筋を押しているため、テンパイを警戒します。")
        } else if x.other_draw >= 1 && x.other_hand == 0 {
            (1.6, "現物以外もツモ切りしており、手を維持しています。")
        } else if x.other_hand > 0 && x.push == 0 {
            (
                0.5,
                "リーチを受けて無筋を避けた手出しがあり、守備を考慮します。",
            )
        } else {
            (1., reason)
        };
        reason = label;
        factor *= scale;
    }
    result.reason = reason;
    result.probability = prior * factor / (1. - prior + prior * factor);
    result
}

pub(crate) fn applies(observation: &Observation, target: usize) -> bool {
    target < 4
        && (observation.melds[target].iter().any(|meld| meld.opened)
            || observation.discards[target].len() >= 9
            || observation
                .riichi_declared
                .iter()
                .enumerate()
                .any(|(seat, declared)| seat != target && *declared))
}

pub(crate) fn discount_skipped(
    observation: &Observation,
    observer: usize,
    beliefs: &mut [crate::opponent_value::TileBelief; 4],
) -> bool {
    // A defender who leaves genbutsu unused after folding may no longer
    // hold those tiles. Discount, never exclude. Joint allocation redistributes
    // each copy across the other seats, live wall and dead wall.
    let mut reflected = false;
    if observation.riichi_declared.contains(&true)
        && let Some(table) = crate::river_read::timeline(observation)
    {
        for (seat, read) in table.iter().enumerate() {
            if read.skipped == 0 || seat == observer || observation.riichi_declared[seat] {
                continue;
            }
            let counts = &mut beliefs[seat].expected_counts;
            for (k, count) in counts.iter_mut().enumerate() {
                if read.skipped & (1 << k) != 0 && *count > 0.0 {
                    *count *= 0.5;
                    reflected = true;
                }
            }
        }
    }
    reflected
}
