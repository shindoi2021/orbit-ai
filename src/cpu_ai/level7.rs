//! Level 7 compares the cost of surrendering options on the next few turns.
//! Inputs are public observations and the existing candidate forecasts only.
//! Constants below are bounded policy preferences in utility units, not points
//! won, learned weights, or estimates of a particular opponent's policy.
use super::*;

struct Table {
    // Rows exclude temporary same-turn passes: they expire before the next draw.
    permanent: [[bool; 34]; 4],
    remaining: [usize; 4],
    common: usize,
    ready: [f64; 4],
    soon: [f64; 4],
    pressure: f64,
    turns: f64,
    urgency: f64,
}

impl Table {
    fn new(o: &Observation, d: &CpuDecisionContext) -> Self {
        let me = o.player_id as usize;
        let mut state = Self {
            permanent: [[false; 34]; 4],
            remaining: [0; 4],
            common: 0,
            ready: [0.; 4],
            soon: [0.; 4],
            pressure: 0.,
            turns: f64::from(o.tiles_remaining) / 4.,
            urgency: 1.,
        };
        let rank = rank_of(&o.scores, me);
        if placement_goal(&d.public.match_context).is_final_regular_hand {
            state.urgency = match rank {
                0 => 0.75,
                3 => 1.55,
                _ => 1.,
            };
        }
        for i in 0..4 {
            if i == me {
                continue;
            }
            state.permanent[i] = genbutsu_types_against_at(o, i, false);
            state.remaining[i] = o.hands[me]
                .iter()
                .filter(|t| state.permanent[i][(**t / 4) as usize])
                .count();
            state.ready[i] = d.public_tenpai_probability(o, i, 0);
            state.soon[i] = d.public_tenpai_probability(o, i, 2);
            state.pressure = state.pressure.max(state.ready[i]);
        }
        state.common = o.hands[me]
            .iter()
            .filter(|t| state.covers((**t / 4) as usize) >= 2)
            .count();
        state
    }

    // Sum exposure across seats. A quiet opponent can be ready before the
    // turn/meld thresholds used by the older tactical threat detector.
    fn risk(&self, o: &Observation, d: &CpuDecisionContext, tile: u8) -> f64 {
        let me = o.player_id as usize;
        let mut combined = 0.;
        for i in 0..4 {
            if i == me {
                continue;
            }
            let readiness = self.ready[i].max(threat_weight(o, i));
            if readiness <= 0. {
                continue;
            }
            let impact = deal_in_impact_multiplier_with_belief(
                o,
                &d.public.match_context,
                i,
                tile,
                &d.opponent_beliefs.beliefs[i],
            );
            combined += readiness
                * impact
                * tile_danger_against(o, i, tile / 4, &d.public.visible_counts, d);
        }
        combined.clamp(0., 160.)
    }

    fn covers(&self, t: usize) -> usize {
        self.permanent.iter().filter(|safe| safe[t]).count()
    }

    fn release_cost(&self, tile: usize, shanten: i32, progress: f64) -> f64 {
        // Distinguish the last common exit from separate single-seat exits.
        // Once under attack, prioritize safety now over saving a tile for later.
        let last_common = self.common == 1 && self.covers(tile) >= 2;
        let mut weight = 0.;
        let mut covered = 0;
        for i in 0..4 {
            if !self.permanent[i][tile] || (self.remaining[i] != 1 && !last_common) {
                continue;
            }
            let emerging = (self.soon[i] * 3.5).clamp(0., 1.);
            let spend = ((0.80 - self.ready[i]) / 0.40).clamp(0., 1.);
            let scarcity = if self.remaining[i] == 1 { 1. } else { 0.55 };
            weight += emerging * spend * scarcity;
            covered += 1;
        }
        let overlap = match covered {
            0 | 1 => 1.,
            2 => 1.28,
            _ => 1.45,
        };
        let room = ((self.turns - 1.) / 4.).clamp(0., 1.);
        let attack = if shanten == 0 {
            0.
        } else {
            (1. - progress).clamp(0., 1.)
        };
        (350. * weight * overlap * room * attack * (1. - self.pressure) / self.urgency).min(950.)
    }
}

// At the last discard, progress has no value if no legal cut can
// earn tenpai payments. Compare all legal discards before pruning.
pub(super) fn last_discard(
    o: &Observation,
    d: &CpuDecisionContext,
    actions: &[Action],
) -> Option<Action> {
    let me = o.player_id as usize;
    if o.tiles_remaining != 0
        || o.riichi_declared[me]
        || is_immediate_post_riichi_discard(o)
        || !actions.iter().all(|a| a.action_type == ActionType::Discard)
    {
        return None;
    }
    let table = Table::new(o, d);
    let mut best = None;
    let mut least = f64::INFINITY;
    for action in actions {
        let tile = action.tile?;
        let mut hand = o.hands[me].clone();
        remove_tile(&mut hand, tile);
        if calculate_shanten(&hand) <= 0 {
            return None;
        }
        let risk = table.risk(o, d, tile);
        if risk < least {
            least = risk;
            best = Some(action.clone());
        }
    }
    best
}

// Keep an exit only when the lost efficiency is small. The reference
// compares cuts with identical shanten, among confirmed candidates.
fn reserve_factor(lost: i32, best: i32) -> f64 {
    if best <= 0 {
        return 1.;
    }
    (1. - f64::from(lost.max(0)) / (0.35 * f64::from(best)).max(2.)).clamp(0., 1.)
}

// Scale the cost of spending a reserve by the best remaining efficiency
// if we actually retain it. Do not penalize the only advancing discard.
fn retention_value(
    o: &Observation,
    rows: &[ActionEvaluation],
    visible: &[u8; 34],
    table: &Table,
    s: i32,
    outs: i32,
    cost: f64,
) -> f64 {
    if cost <= 0. {
        return 0.;
    }
    rows.iter()
        .filter(|r| r.action.action_type == ActionType::Discard && r.eligible_for_selection)
        .filter_map(|r| {
            let tile = r.action.tile?;
            if table.release_cost((tile / 4) as usize, s, 0.) >= cost {
                return None;
            }
            let mut hand = o.hands[o.player_id as usize].clone();
            remove_tile(&mut hand, tile);
            if calculate_shanten(&hand) != s {
                return None;
            }
            let keep = effective_tile_metrics_with_visible(&hand, s, visible).0;
            Some(cost * reserve_factor(outs - keep, outs))
        })
        .fold(0., f64::max)
}

fn recovery_value(outs: i32, wide: f64, turns: f64, pressure: f64, urgency: f64) -> f64 {
    let routes = (f64::from(outs) * wide - 8.).clamp(0., 16.) / 16.;
    let time = ((turns - 4.) / 6.).clamp(0., 1.);
    1250. * routes * time * (1. - pressure / 0.4).max(0.) / urgency
}

// Among physically unseen draws which advance one shanten, how many yield
// a ready hand with at least five live outs? This is a shape upper bound;
// actual yaku, furiten and discard risk still belong to the rollout.
fn wide_routes(hand: &[u32], visible: &[u8; 34]) -> f64 {
    let mut total = 0;
    let mut wide = 0;
    for (draw, s) in calculate_shanten_after_draws(hand).into_iter().enumerate() {
        let copies = 4u8.saturating_sub(visible[draw]) as i32;
        if s != 0 || copies == 0 {
            continue;
        }
        total += copies;
        let mut next = hand.to_vec();
        next.push(draw as u32 * 4);
        let mut tried = [false; 34];
        for j in 0..hand.len() {
            let t = (hand[j] / 4) as usize;
            if tried[t] {
                continue;
            }
            tried[t] = true;
            let drop = next.swap_remove(j);
            let ready = calculate_shanten(&next) == 0;
            let good = ready
                && calculate_shanten_after_draws(&next)
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| **s < 0)
                    .map(|(i, _)| (4 - i32::from(visible[i]) - i32::from(i == draw)).max(0))
                    .sum::<i32>()
                    >= 5;
            next.push(drop);
            let last = next.len() - 1;
            next.swap(j, last);
            if good {
                wide += copies;
                break;
            }
        }
    }
    wide as f64 / total.max(1) as f64
}

fn scoring_wait(o: &Observation, hand: &[u32], cut: u8, visible: &[u8; 34]) -> (i32, u32) {
    let me = o.player_id as usize;
    let wait = calculate_shanten_after_draws(hand);
    if wait[(cut / 4) as usize] < 0 || o.furiten_discards(me).any(|t| wait[(*t / 4) as usize] < 0) {
        return (0, 0);
    }
    let mut live = 0;
    let mut high = 0;
    for (i, &s) in wait.iter().enumerate() {
        if s >= 0 || visible[i] >= 4 {
            continue;
        }
        // Use a normal five, not a hypothetical red five, for the value estimate.
        let id = (i * 4 + 1) as u8;
        if let Some(result) = projected_win_result_for_hand(
            o,
            hand.iter().map(|t| *t as u8).collect(),
            o.melds[me].clone(),
            id,
            ActionType::Ron,
            false,
        ) {
            live += 4 - i32::from(visible[i]);
            high = high.max(result.ron_agari);
        }
    }
    (live, high)
}

#[cfg(test)]
fn dama_ron(o: &Observation, hand: &[u32], cut: u8, visible: &[u8; 34]) -> bool {
    scoring_wait(o, hand, cut, visible).0 > 0
}

fn declaration_cost(outs: i32, can_ron: bool, turns: f64, pressure: f64, urgency: f64) -> f64 {
    let narrow = ((6. - f64::from(outs)) / 4.).clamp(0., 1.);
    let time = ((turns - 1.) / 7.).clamp(0., 1.);
    let flexible = if can_ron { 1. } else { 0.25 };
    narrow * (550. * time + 420. * pressure) * flexible / urgency
}

// The rollout stores scores in hundreds of points.
fn expected_reward(hundreds: f64) -> f64 {
    (hundreds * 100. / 2500.).clamp(0., 1.)
}

// Preserve alternatives for defense, hand improvement and scoring calls.
// Never authorize unsupported projections or change a locked declaration.
pub(super) fn confirm_alternative(
    o: &Observation,
    d: &CpuDecisionContext,
    rows: &[ActionEvaluation],
    shortlist: &mut Vec<usize>,
) {
    let me = o.player_id as usize;
    if o.riichi_declared[me] || is_immediate_post_riichi_discard(o) {
        return;
    }
    let Some(&first) = shortlist.first() else {
        return;
    };
    let table = Table::new(o, d);
    // When a narrow declaration is available, confirm one developing
    // alternative as well as the matching silent discard.
    if let Some(cut) = rows
        .iter()
        .find(|r| {
            r.action.action_type == ActionType::Riichi
                && r.projection.is_some_and(terminal_distribution_is_valid)
        })
        .and_then(|r| r.macro_discard)
    {
        let mut ready = o.hands[me].clone();
        remove_tile(&mut ready, cut);
        let visible = &d.public.visible_counts;
        if table.turns >= 5.
            && table.pressure < 0.4
            && effective_tile_metrics_with_visible(&ready, 0, visible).0 <= 4
        {
            let mut best = None;
            let mut score = 0.;
            for (i, r) in rows.iter().enumerate() {
                if r.action.action_type != ActionType::Discard
                    || !r.projection.is_some_and(terminal_distribution_is_valid)
                {
                    continue;
                }
                let Some(tile) = r.action.tile else { continue };
                if tile == cut && !shortlist.contains(&i) {
                    shortlist.push(i);
                }
                let mut h = o.hands[me].clone();
                remove_tile(&mut h, tile);
                if calculate_shanten(&h) != 1 {
                    continue;
                }
                let outs = effective_tile_metrics_with_visible(&h, 1, visible).0;
                if outs < 12 {
                    continue;
                }
                let value = f64::from(outs) * wide_routes(&h, visible);
                if value > score {
                    best = Some(i);
                    score = value;
                }
            }
            if let Some(i) = best
                && !shortlist.contains(&i)
            {
                shortlist.push(i);
            }
        }
    }
    if is_immediate_post_open_call(o) {
        let ready = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                r.action.action_type == ActionType::Discard
                    && r.projection.is_some_and(terminal_distribution_is_valid)
            })
            .filter_map(|(i, r)| Some((i, ready_quality(o, d, &table, r.action.tile?)?)))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = ready
            && !shortlist.contains(&i)
        {
            shortlist.push(i);
        }
    }
    let leader = &rows[first];
    if leader.action.action_type != ActionType::Discard {
        return;
    }
    let Some(lead) = leader.action.tile else {
        return;
    };
    let attacked = table.pressure > 0.28;
    let cost = |t: u8| {
        if attacked {
            table.risk(o, d, t)
        } else {
            table.release_cost((t / 4) as usize, 1, 0.)
        }
    };
    let initial = cost(lead);
    if initial <= 0. {
        return;
    }
    let mut hand = o.hands[me].clone();
    remove_tile(&mut hand, lead);
    let s = calculate_shanten(&hand);
    if s == 0 && !attacked {
        return;
    }
    let limit = if attacked { 1 } else { 0 };
    let alt = rows
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            if r.action.action_type != ActionType::Discard
                || !r.projection.is_some_and(terminal_distribution_is_valid)
            {
                return None;
            }
            let tile = r.action.tile?;
            let remaining = cost(tile);
            if remaining >= initial * 0.5 {
                return None;
            }
            let mut post = o.hands[me].clone();
            remove_tile(&mut post, tile);
            if calculate_shanten(&post) > s + limit {
                return None;
            }
            Some((
                i,
                r.total_utility - remaining * if attacked { 25. } else { 1. },
            ))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((i, _)) = alt
        && !shortlist.contains(&i)
    {
        shortlist.push(i)
    }
}

// The caller has already excluded kuikae. A fast route must be
// scoreable without riichi and have at least one unseen winning tile.
fn ready_quality(o: &Observation, d: &CpuDecisionContext, table: &Table, tile: u8) -> Option<f64> {
    let mut hand = o.hands[o.player_id as usize].clone();
    remove_tile(&mut hand, tile);
    if calculate_shanten(&hand) != 0 {
        return None;
    }
    let risk = table.risk(o, d, tile);
    if risk >= 30. {
        return None;
    }
    let (live, high) = scoring_wait(o, &hand, tile, &d.public.visible_counts);
    if live == 0 {
        return None;
    }
    let width = (f64::from(live) / 6.).min(1.);
    let value = (f64::from(high) / 5200.).min(1.);
    Some((0.35 + 0.4 * width + 0.25 * value) * (1. - risk / 30.))
}

pub(super) fn ready_after_call(
    o: &Observation,
    d: &CpuDecisionContext,
    candidates: &[(Action, DiscardEvaluation)],
) -> Option<usize> {
    let table = Table::new(o, d);
    candidates
        .iter()
        .enumerate()
        .filter_map(|(i, (action, _))| Some((i, ready_quality(o, d, &table, action.tile?)?)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|x| x.0)
}

// Separate concurrent threats from the cost of pushing a single hand.
// A narrow, cheap tenpai is less valuable when little time remains.
fn crossfire(risk: f64, second: f64, reward: f64, turns: f64, urgency: f64) -> f64 {
    let overlap = ((second - 0.30) / 0.40).clamp(0., 1.);
    let late = ((7. - turns) / 5.).clamp(0., 1.);
    let danger = ((risk - 40.) / 80.).clamp(0., 1.);
    3300. * overlap * late * danger * (1. - 0.4 * reward) / urgency
}

fn call_gain(
    o: &Observation,
    d: &CpuDecisionContext,
    row: &ActionEvaluation,
    before: i32,
    table: &Table,
) -> f64 {
    let urgency = table.urgency;
    let Some(tile) = row.macro_discard else {
        return 0.;
    };
    let Some(post) = observation_after_open_call(o, &row.action) else {
        return 0.;
    };
    let mut hand = post.hands[o.player_id as usize].clone();
    remove_tile(&mut hand, tile);
    let s = calculate_shanten(&hand);
    let risk = table.risk(o, d, tile);
    let route = call_yaku_path_penalty(o, &row.action);
    if route >= 1000. {
        return 0.;
    }
    // Opening a distant hand reduces defensive options, especially
    // when the call forces out a dangerous tile.
    if s >= 2 && table.turns > 2. {
        let exits = hand
            .iter()
            .filter(|t| table.covers((**t / 4) as usize) >= 2)
            .count();
        let cost = if exits == 0 { 380. } else { 170. };
        return -(cost + 7. * risk.min(60.)) / urgency;
    }
    if s >= before || risk >= 30. || !row.projection.is_some_and(|p| p.win() > 0.04) {
        return 0.;
    }
    if s == 0 {
        let Some(quality) = ready_quality(&post, d, table, tile) else {
            return 0.;
        };
        // Only discount the legacy cost of opening. Do not refund the
        // estimated loss from danger or a low scoring forecast.
        let discount = (-row.transition_regularization).clamp(0., 2600.);
        let confirmed = row.uncertainty_terms.structural_transition.clamp(0., 650.);
        // An already open hand has no remaining riichi option to give up.
        let opened = o.melds[o.player_id as usize].iter().any(|m| m.opened);
        let speed = if opened { 1500. } else { 700. };
        return (confirmed + discount + speed * urgency) * quality;
    }
    if s > 0
        && (route <= 0.
            || (route == 2.
                && hand
                    .iter()
                    .all(|t| (*t / 4) < 27 && (1..=7).contains(&((*t / 4) % 9)))))
    {
        return 160. * (1. - risk / 30.) * urgency;
    }
    0.
}

pub(super) fn select(
    o: &Observation,
    d: &CpuDecisionContext,
    rows: &[ActionEvaluation],
    baseline: usize,
) -> usize {
    let me = o.player_id as usize;
    if o.riichi_declared[me]
        || is_immediate_post_riichi_discard(o)
        || !matches!(
            rows[baseline].action.action_type,
            ActionType::Riichi
                | ActionType::Discard
                | ActionType::Pass
                | ActionType::Pon
                | ActionType::Chi
        )
    {
        return baseline;
    }
    let table = Table::new(o, d);
    let visible = &d.public.visible_counts;
    let before = calculate_shanten(&o.hands[me]);
    let mut best = baseline;
    let mut best_score = 0.;
    let mut base_adjustment = None;
    let mut shapes = [None; 34];
    let mut opponents = table.ready;
    opponents.sort_by(f64::total_cmp);
    let second = opponents[2];
    let after_call = is_immediate_post_open_call(o);
    let narrow = rows
        .iter()
        .filter(|r| r.action.action_type == ActionType::Riichi && r.eligible_for_selection)
        .filter_map(|r| r.macro_discard)
        .any(|tile| {
            let mut hand = o.hands[me].clone();
            remove_tile(&mut hand, tile);
            effective_tile_metrics_with_visible(&hand, 0, visible).0 <= 4
        });
    // Use the host's count at the time of each discard. Looking at
    // today's passed tiles would incorrectly mark every prior push safe.
    let defended =
        o.scene_post_threat_genbutsu_counts[me] > 0 && o.riichi_declared.iter().any(|&r| r);
    for (i, row) in rows.iter().enumerate() {
        if !row.eligible_for_selection || !row.total_utility.is_finite() {
            continue;
        }

        let adjustment = match row.action.action_type {
            ActionType::Pass => 0.,
            ActionType::Chi | ActionType::Pon => {
                if row.macro_discard.is_none() {
                    continue;
                }
                call_gain(o, d, row, before, &table)
            }
            ActionType::Discard | ActionType::Riichi => {
                let declare = row.action.action_type == ActionType::Riichi;
                let Some(tile) = (if declare {
                    row.macro_discard
                } else {
                    row.action.tile
                }) else {
                    continue;
                };
                let Some(p) = row.projection else { continue };
                let t = (tile / 4) as usize;
                let mut hand = o.hands[me].clone();
                remove_tile(&mut hand, tile);
                let s = calculate_shanten(&hand);
                let outs = effective_tile_metrics_with_visible(&hand, s, visible).0;
                let pace = p.tenpai_within_three_cycles.clamp(0., 1.);
                let cost = table.release_cost(t, s, pace);
                let mut value = -retention_value(o, rows, visible, &table, s, outs, cost);
                if after_call && s == 0 {
                    value += 750. * ready_quality(o, d, &table, tile).unwrap_or(0.);
                }
                if s == 1
                    && narrow
                    && table.turns >= 5.
                    && table.pressure < 0.4
                    && outs >= 12
                    && before == 0
                {
                    let wide = *shapes[t].get_or_insert_with(|| wide_routes(&hand, visible));
                    let commitment = rows
                        .iter()
                        .filter(|r| r.action.action_type == ActionType::Riichi)
                        .filter_map(|r| r.projection)
                        .map(|p| p.expected_win_value)
                        .fold(0., f64::max);
                    let retained = (p.expected_win_value / commitment.max(1.)).clamp(0., 1.);
                    value += recovery_value(outs, wide, table.turns, table.pressure, table.urgency)
                        * retained
                        * 1.9;
                }
                if s == 0 && declare && outs < 6 {
                    let change = wide_routes(&hand, visible);
                    value -=
                        (change * 2300.).min(420.) * (table.turns / 9.).min(1.) / table.urgency;
                    let (live, high) = scoring_wait(o, &hand, tile, visible);
                    if live > 0 && outs <= 4 {
                        let gain = (f64::from(high) / 7700.).min(1.);
                        value -= (300. + 600. * gain) * (table.turns / 5.).min(1.) / table.urgency;
                    }
                    value -= declaration_cost(
                        outs,
                        live > 0,
                        table.turns,
                        table.pressure,
                        table.urgency,
                    );
                }
                // Do not chase a narrow ready hand through multiple dangerous
                // discards. Strong, valuable, and placement-critical hands
                // retain their existing push incentive.
                if table.pressure > 0.28 {
                    let exposure = ((table.pressure - 0.28) / 0.72).clamp(0., 1.);
                    let quality = if s == 1 {
                        *shapes[t].get_or_insert_with(|| wide_routes(&hand, visible))
                    } else if s == 0 {
                        (f64::from(outs) / 6.).min(1.)
                    } else {
                        0.
                    };
                    let reward = expected_reward(p.expected_win_value);
                    let push = if s == 0 {
                        0.48 + 0.32 * quality
                    } else {
                        0.36 * pace + 0.30 * quality
                    };
                    let vulnerability = (1. - (push + 0.42 * reward) * table.urgency).clamp(0., 1.);
                    let risk = table.risk(o, d, tile);
                    // Even a fast one-shanten hand still has to survive this
                    // discard. Keep a floor on the immediate cost of pushing.
                    if s > 0 {
                        value -= exposure * risk * 5.;
                    }
                    // A prior genbutsu discard is evidence of
                    // a safe path, not a permanent commitment to fold.
                    if s > 0 || outs <= 5 {
                        value -= crossfire(risk, second, reward, table.turns, table.urgency);
                    }
                    if defended && (s > 0 || outs <= 5) {
                        let fragile = if s == 0 { 0.55 } else { 1. };
                        value -= exposure * fragile * (risk * 22.).min(900.) * (1. - 0.65 * reward)
                            / table.urgency;
                    }
                    if s > 0 && o.tiles_remaining < 4 {
                        value -= exposure * (risk * 35.).min(1500.);
                    }
                    value -= exposure * vulnerability * (risk * 32. + p.deal_in * 1200.).min(2100.);
                }
                value
            }
            _ => continue,
        };
        let cap = match row.action.action_type {
            ActionType::Chi | ActionType::Pon => 3600.,
            ActionType::Discard if narrow => 2300.,
            _ => 1100.,
        };
        let correction = adjustment.clamp(-3300., cap);
        if i == baseline {
            base_adjustment = Some(correction);
        } else {
            // Keep existing tie-breaks and policy guards. Only a positive
            // difference in the new terms can override a Level 6 selection.
            let deficit = (rows[baseline].total_utility - row.total_utility).max(0.);
            let gain = correction - deficit;
            if best == baseline || gain > best_score {
                best = i;
                best_score = gain;
            }
        }
    }
    if base_adjustment.is_some_and(|cost| best_score > cost + 1e-6) {
        best
    } else {
        baseline
    }
}

/// Report observable facts only. In particular, a saved tile need not have
/// decided the comparison and a safe tile for one seat can deal into another.
pub(in crate::cpu_ai) fn explanation(
    o: &Observation,
    action: &Action,
    d: &CpuDecisionContext,
) -> Vec<String> {
    let me = o.player_id as usize;
    if o.riichi_declared[me] || is_immediate_post_riichi_discard(o) {
        return vec![];
    }
    if matches!(action.action_type, ActionType::Chi | ActionType::Pon) {
        return vec![
            "鳴いた後の打牌まで調べ、役のある待ちに取れるか、危険牌を切らずに済むかを比較します。"
                .into(),
        ];
    }
    if action.action_type == ActionType::Riichi {
        return vec!["リーチで打牌の自由を失うため、ダマでロンできるか、待ちが広がるツモがあるかも比較します。".into()];
    }
    let Some(tile) = action
        .tile
        .filter(|_| action.action_type == ActionType::Discard)
    else {
        return vec![];
    };
    let table = Table::new(o, d);
    let mut hand = o.hands[me].clone();
    remove_tile(&mut hand, tile);
    let s = calculate_shanten(&hand);
    let mut lines = Vec::new();
    if o.tiles_remaining == 0 && s > 0 {
        lines.push("最後の打牌です。次のツモはなく、ノーテンのままなら受け入れを増やす価値はありません。各相手への放銃の危険を比べます。".into());
    }
    if table.ready.iter().filter(|&&p| p > 0.3).count() >= 2 {
        lines.push("複数の相手にテンパイの可能性があります。リーチ者以外にも、この牌が通るかを相手ごとに確認します。".into());
    }
    let targets = |t: usize| table.covers(t);
    let common = hand
        .iter()
        .filter(|&&t| targets((t / 4) as usize) >= 2)
        .count();
    if common > 0 || targets((tile / 4) as usize) >= 2 {
        lines.push(format!(
            "この打牌の後、相手2人以上の現物が手牌に{common}枚残ります。"
        ));
    }
    if s == 0
        && o.legal_actions_method()
            .iter()
            .any(|a| a.action_type == ActionType::Riichi)
    {
        lines.push("今回はリーチせずテンパイを保ちます。次のツモや他家の動きに応じて、待ち替えや撤退も選べます。".into());
    } else if s == 1
        && o.legal_actions_method()
            .iter()
            .any(|a| a.action_type == ActionType::Riichi)
    {
        lines.push("テンパイを外して一向聴に戻します。残りのツモと待ちを広げる手替わり、今切る牌の危険を比較します。".into());
    } else if s == 1 && table.pressure > 0.28 && o.tiles_remaining >= 4 {
        let wide = wide_routes(&hand, &d.public.visible_counts);
        lines.push(format!("見えていない有効牌のうち、形の上で待ちが5枚以上残るテンパイに進めるのは約{:.0}%です。役やフリテンはこの割合に含みません。",wide*100.));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DiscardPosition, discard_position};

    fn context(o: &Observation) -> CpuDecisionContext {
        CpuDecisionContext::new_with_capabilities(
            o,
            OpponentProfiles::product_defaults(),
            CpuCapabilities::resolve(CpuStrengthLevel::Level7),
        )
    }

    #[test]
    fn final_discard_ignores_unusable_outs_but_preserves_tenpai_choice() {
        let mut o = position("1m 3m 5m 7m 9m 2p 4p 6p 8p 1s 4s 7s E P");
        o.tiles_remaining = 0;
        o.riichi_declared[1] = true;
        o.discards[1] = vec![1]; // 1m is genbutsu.
        o.tsumogiri_flags[1] = vec![false];
        let actions = o.legal_actions_method();
        let d = context(&o);
        let chosen = last_discard(&o, &d, &actions).unwrap();
        assert_eq!(chosen.tile.unwrap() / 4, 0);
        assert_eq!(crate::choose(&o, 7).unwrap(), chosen);
        assert!(
            explanation(&o, &chosen, &d)
                .iter()
                .any(|s| s.contains("最後の打牌"))
        );
        o.tiles_remaining = 1;
        assert!(last_discard(&o, &context(&o), &actions).is_none());
        let mut ready = position("4m 4m 2p 3p 4p 4p 5pr 6p 4s 5s 6s 8s 8s 7p");
        ready.tiles_remaining = 0;
        assert!(last_discard(&ready, &context(&ready), &ready.legal_actions_method()).is_none());
    }

    #[test]
    fn costly_reserve_does_not_dominate_efficiency() {
        assert_eq!(reserve_factor(0, 12), 1.);
        assert!(reserve_factor(2, 12) > reserve_factor(2, 6));
        assert_eq!(reserve_factor(5, 12), 0.);
    }

    #[test]
    fn breaking_tenpai_requires_time_quality_and_low_pressure() {
        let strong = recovery_value(24, 0.85, 11., 0.05, 1.);
        assert!(strong > 0.);
        assert_eq!(recovery_value(24, 0.85, 4., 0.05, 1.), 0.);
        assert_eq!(recovery_value(24, 0.25, 11., 0.05, 1.), 0.);
        assert_eq!(recovery_value(24, 0.85, 11., 1., 1.), 0.);
    }

    #[test]
    fn late_push_cost_requires_another_threat_and_an_unsafe_tile() {
        let cost = crossfire(120., 0.8, 0.4, 2., 1.);
        assert!(cost > crossfire(120., 0.8, 1., 2., 1.));
        assert_eq!(crossfire(120., 0.1, 0.4, 2., 1.), 0.);
        assert_eq!(crossfire(0., 0.8, 0.4, 2., 1.), 0.);
        assert_eq!(crossfire(120., 0.8, 0.4, 10., 1.), 0.);
    }

    #[test]
    fn open_wait_requires_live_ron_yaku_after_the_cut() {
        let mut o = position("2m 3m 4m 2p 3p 4p 3s 4s 6s 6s 9m P P P");
        o.hands[0].truncate(11);
        o.drawn_tile = None;
        o.melds[0].push(Meld::new(
            MeldType::Pon,
            vec![124, 125, 126],
            true,
            1,
            Some(124),
        ));
        let cut = o.hands[0][10] as u8;
        let d = context(&o);
        assert!(ready_quality(&o, &d, &Table::new(&o, &d), cut).is_some());
        o.discards[0].push(76); // 2s makes the entire wait furiten.
        let d = context(&o);
        assert!(ready_quality(&o, &d, &Table::new(&o, &d), cut).is_none());
    }

    fn developing() -> Table {
        let mut t = Table {
            permanent: [[false; 34]; 4],
            remaining: [0; 4],
            common: 0,
            ready: [0.; 4],
            soon: [0.; 4],
            pressure: 0.18,
            turns: 10.,
            urgency: 1.,
        };
        t.remaining[1] = 1;
        t.permanent[1][30] = true;
        t.ready[1] = 0.18;
        t.soon[1] = 0.34;
        t
    }

    #[test]
    fn rollout_values_are_in_hundreds() {
        assert_eq!(expected_reward(12.5), 0.5);
        assert_eq!(expected_reward(25.), 1.);
    }

    #[test]
    fn last_shared_exit_matters_even_with_individual_backups() {
        let mut t = developing();
        t.remaining = [0, 2, 2, 0];
        t.permanent[2][30] = true;
        t.common = 1;
        assert!(t.release_cost(30, 2, 0.2) > 0.);
        t.common = 2;
        assert_eq!(t.release_cost(30, 2, 0.2), 0.);
    }

    #[test]
    fn spend_reserve_when_it_is_needed_or_replaceable() {
        let mut t = developing();
        let base = t.release_cost(30, 2, 0.2);
        assert!(base > 0.);
        assert_eq!(t.release_cost(29, 2, 0.2), 0.);
        t.remaining[1] = 2;
        assert_eq!(t.release_cost(30, 2, 0.2), 0.);
        t.remaining[1] = 1;
        t.soon[1] = 0.05;
        t.ready[1] = 0.01;
        t.pressure = 0.01;
        assert!(t.release_cost(30, 2, 0.2) < base);
        t.ready[1] = 1.;
        t.soon[1] = 1.;
        t.pressure = 1.;
        assert_eq!(t.release_cost(30, 2, 0.2), 0.);
    }

    #[test]
    fn overlap_progress_and_remaining_draws() {
        let mut t = developing();
        let one = t.release_cost(30, 2, 0.1);
        t.permanent[2][30] = true;
        t.remaining[2] = 1;
        t.ready[2] = 0.18;
        t.soon[2] = 0.34;
        let two = t.release_cost(30, 2, 0.1);
        assert!(two > 2. * one);
        assert!(t.release_cost(30, 1, 0.8) < one);
        assert_eq!(t.release_cost(30, 0, 0.1), 0.);
        t.turns = 2.;
        assert!(t.release_cost(30, 2, 0.1) < two);
        t.turns = 1.;
        assert_eq!(t.release_cost(30, 2, 0.1), 0.);
    }

    #[test]
    fn narrow_wait_dama_depends_on_yaku_and_time() {
        let narrow = declaration_cost(2, true, 10., 0., 1.);
        assert!(narrow > declaration_cost(2, false, 10., 0., 1.));
        assert!(narrow > declaration_cost(2, true, 2., 0., 1.));
        assert_eq!(declaration_cost(7, true, 10., 0.5, 1.), 0.);
        assert!(declaration_cost(2, true, 10., 0.9, 1.) > narrow);
    }

    fn position(s: &str) -> Observation {
        discard_position(&DiscardPosition::new(
            s.split_whitespace().map(str::to_string).collect(),
        ))
        .unwrap()
    }

    #[test]
    fn dama_must_win_without_riichi_and_not_be_furiten() {
        // All simples, double pair wait on 4m / 8s.
        let mut o = position("4m 4m 2p 3p 4p 4p 5pr 6p 4s 5s 6s 8s 8s 7p");
        let hand = o.hands[0][..13].to_vec();
        let cut = o.hands[0][13] as u8;
        let visible = public_visible_type_counts(&o);
        assert!(dama_ron(&o, &hand, cut, &visible));
        assert!(!dama_ron(&o, &hand, 12, &visible));
        assert!(!dama_ron(&o, &hand, cut, &[4; 34]));
        o.discards[0].push(15);
        assert!(!dama_ron(&o, &hand, cut, &visible));
        let no_yaku = position("2m 3m 4m 7m 7m 1p 2p 6p 7p 8p 3s 4s 5s 1p");
        assert!(!dama_ron(
            &no_yaku,
            &no_yaku.hands[0][..13],
            no_yaku.hands[0][13] as u8,
            &public_visible_type_counts(&no_yaku)
        ));
    }

    #[test]
    fn unseen_draw_to_two_sided_wait_counts_only_once() {
        let o = position("4m 4m 2p 3p 4p 4p 5pr 6p 4s 5s 6s 8s 8s 7p");
        let hand = &o.hands[0][..13];
        let visible = public_visible_type_counts(&o);
        let change = wide_routes(hand, &visible);
        assert!(change > 0. && change <= 1.);
        assert_eq!(wide_routes(hand, &[4; 34]), 0.);
    }
}
