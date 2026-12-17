use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};

use riichienv_core::action::{Action, ActionType};
use riichienv_core::hand_evaluator::HandEvaluator;
use riichienv_core::observation::Observation;
use riichienv_core::types::{Meld, MeldType};
use serde::Serialize;

use super::{
    AgariEaseProjection, CpuDecisionContext, is_value_honor_for, next_dora_type,
    projected_win_result_for_hand,
};

/// A yaku route is deliberately separate from the five candidate-performance
/// axes. `route_score` is a 0...100 structural viability index, not a claimed
/// probability. Only `projected_win_percent`, which is available for an exact
/// tenpai wait calculation, is presented as an eventual hand-win probability.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct YakuPlanSnapshot {
    pub name: String,
    pub role: &'static str,
    pub route_score: u8,
    pub projected_win_percent: Option<u8>,
    pub closed_han: Option<u8>,
    pub open_han: Option<u8>,
    pub is_yakuman: bool,
    pub evidence: String,
    pub tradeoff: String,
}

#[derive(Clone, Debug)]
struct RouteCandidate {
    name: String,
    route_score: f64,
    projected_win_percent: Option<u8>,
    closed_han: Option<u8>,
    open_han: Option<u8>,
    is_yakuman: bool,
    evidence: String,
    tradeoff: String,
    priority: f64,
    fixed_role: Option<&'static str>,
}

pub(super) fn yaku_plan_snapshots(
    observation: &Observation,
    action: &Action,
    shanten_after: Option<i32>,
    agari_ease: Option<AgariEaseProjection>,
    decision: &CpuDecisionContext,
) -> Vec<YakuPlanSnapshot> {
    if matches!(action.action_type, ActionType::Ron | ActionType::Tsumo) {
        return Vec::new();
    }
    let Some((concealed, melds)) = hand_state_after_action(observation, action) else {
        return Vec::new();
    };
    let shanten =
        shanten_after.unwrap_or_else(|| riichienv_core::shanten::calculate_shanten(&concealed));

    let mut routes = if action.action_type == ActionType::Discard && shanten == 0 {
        exact_tenpai_routes(observation, &concealed, &melds, agari_ease, decision)
    } else {
        structural_routes(observation, &concealed, &melds, shanten, decision)
    };
    append_dora_material(observation, &concealed, &melds, &mut routes);
    append_riichi_fallback(observation, &melds, shanten, &mut routes);

    routes.sort_by(|left, right| {
        right
            .priority
            .partial_cmp(&left.priority)
            .unwrap_or(Ordering::Equal)
            .then_with(|| left.name.cmp(&right.name))
    });
    let mut names = HashSet::new();
    let routes = routes
        .into_iter()
        .filter(|route| names.insert(route.name.clone()))
        .take(3)
        .collect::<Vec<_>>();

    routes
        .into_iter()
        .enumerate()
        .map(|(index, route)| {
            let role = route.fixed_role.unwrap_or_else(|| {
                if route.is_yakuman && route.route_score < 88.0 {
                    "possibility"
                } else if index == 0 {
                    "main"
                } else {
                    "secondary"
                }
            });
            YakuPlanSnapshot {
                name: route.name,
                role,
                route_score: route.route_score.round().clamp(0.0, 100.0) as u8,
                projected_win_percent: route.projected_win_percent,
                closed_han: route.closed_han,
                open_han: route.open_han,
                is_yakuman: route.is_yakuman,
                evidence: route.evidence,
                tradeoff: route.tradeoff,
            }
        })
        .collect()
}

fn hand_state_after_action(
    observation: &Observation,
    action: &Action,
) -> Option<(Vec<u32>, Vec<Meld>)> {
    let player = observation.player_id as usize;
    let mut concealed = observation.hands[player].clone();
    let mut melds = observation.melds[player].clone();
    match action.action_type {
        ActionType::Discard => remove_tile(&mut concealed, action.tile?),
        ActionType::Chi
        | ActionType::Pon
        | ActionType::Daiminkan
        | ActionType::Ankan
        | ActionType::Kakan => {
            for &tile in &action.consume_tiles {
                remove_tile(&mut concealed, tile);
            }
            if action.action_type == ActionType::Kakan {
                let added = action
                    .tile
                    .or_else(|| action.consume_tiles.first().copied());
                if let Some(added) = added
                    && let Some(existing) = melds.iter_mut().find(|meld| {
                        meld.meld_type == MeldType::Pon
                            && meld.tiles.first().is_some_and(|tile| tile / 4 == added / 4)
                    })
                {
                    existing.meld_type = MeldType::Kakan;
                    if !existing.tiles.contains(&added) {
                        existing.tiles.push(added);
                    }
                    return Some((concealed, melds));
                }
            }
            let meld_type = match action.action_type {
                ActionType::Chi => MeldType::Chi,
                ActionType::Pon => MeldType::Pon,
                ActionType::Daiminkan => MeldType::Daiminkan,
                ActionType::Ankan => MeldType::Ankan,
                ActionType::Kakan => MeldType::Kakan,
                _ => unreachable!(),
            };
            let mut tiles = action.consume_tiles.clone();
            if let Some(tile) = action.tile {
                tiles.push(tile);
            }
            melds.push(Meld::new(
                meld_type,
                tiles,
                action.action_type != ActionType::Ankan,
                -1,
                action.tile,
            ));
        }
        _ => {}
    }
    Some((concealed, melds))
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

fn exact_tenpai_routes(
    observation: &Observation,
    concealed: &[u32],
    melds: &[Meld],
    agari_ease: Option<AgariEaseProjection>,
    decision: &CpuDecisionContext,
) -> Vec<RouteCandidate> {
    let concealed_u8 = concealed
        .iter()
        .filter_map(|&tile| u8::try_from(tile).ok())
        .collect::<Vec<_>>();
    let evaluator = HandEvaluator::new(concealed_u8.clone(), melds.to_vec());
    let waits = evaluator.get_waits_u8();
    let closed = melds.iter().all(|meld| !meld.opened);
    let mut yaku_mass = BTreeMap::<u32, f64>::new();
    let mut total_mass = 0.0;
    let (ron_weight, tsumo_weight) = agari_ease
        .filter(|ease| ease.ron_by_wall + ease.tsumo_by_wall > 1.0e-9)
        .map(|ease| {
            let win = ease.ron_by_wall + ease.tsumo_by_wall;
            (ease.ron_by_wall / win, ease.tsumo_by_wall / win)
        })
        .unwrap_or((0.65, 0.35));

    for &wait in &waits {
        let live = decision.attack_live_copies(usize::from(wait));
        if live <= 0.01 {
            continue;
        }
        let win_tile = wait.saturating_mul(4);
        for (action_type, mode_weight) in [
            (ActionType::Ron, ron_weight),
            (ActionType::Tsumo, tsumo_weight),
        ] {
            let Some(result) = projected_win_result_for_hand(
                observation,
                concealed_u8.clone(),
                melds.to_vec(),
                win_tile,
                action_type,
                closed,
            ) else {
                continue;
            };
            let mass = live * mode_weight;
            total_mass += mass;
            for id in result.yaku.into_iter().filter(|id| is_target_yaku(*id)) {
                *yaku_mass.entry(id).or_default() += mass;
            }
        }
    }
    if total_mass <= 0.01 {
        return Vec::new();
    }

    yaku_mass
        .into_iter()
        .filter_map(|(id, mass)| {
            let share = (mass / total_mass).clamp(0.0, 1.0);
            let score = share * 100.0;
            (score >= 12.0).then(|| {
                let (closed_han, open_han) = yaku_han(id);
                let is_yakuman = id >= 35;
                let projected_win_percent = agari_ease
                    .map(|ease| (ease.win_by_wall * share * 100.0).round().clamp(0.0, 100.0) as u8);
                RouteCandidate {
                    name: yaku_name(id),
                    route_score: score,
                    projected_win_percent,
                    closed_han,
                    open_han,
                    is_yakuman,
                    evidence: format!(
                        "現待ち{}種を残り牌で重み付けし、正式な和了判定で{}%に含まれます。",
                        waits.len(),
                        score.round() as u8
                    ),
                    tradeoff: if share >= 0.85 {
                        "現在の主要な待ちと両立しています。".to_string()
                    } else {
                        "待ちによって成立しないため、役より局内和了率を先に比較します。".to_string()
                    },
                    priority: score + f64::from(closed_han.unwrap_or(13).min(6)) * 2.0,
                    fixed_role: None,
                }
            })
        })
        .collect()
}

fn structural_routes(
    observation: &Observation,
    concealed: &[u32],
    melds: &[Meld],
    shanten: i32,
    decision: &CpuDecisionContext,
) -> Vec<RouteCandidate> {
    let counts = all_counts(concealed, melds);
    let total = counts
        .iter()
        .map(|&count| usize::from(count))
        .sum::<usize>()
        .max(1);
    let closed = melds.iter().all(|meld| !meld.opened);
    let mut routes = Vec::new();

    append_value_honors(observation, &counts, shanten, decision, &mut routes);
    append_tanyao(&counts, melds, total, shanten, &mut routes);
    append_flushes(&counts, melds, total, shanten, &mut routes);
    append_pairs_and_triplets(&counts, melds, closed, shanten, &mut routes);
    append_sequence_routes(observation, &counts, melds, closed, shanten, &mut routes);
    append_terminal_routes(&counts, melds, closed, shanten, &mut routes);
    append_yakuman_routes(&counts, melds, closed, shanten, &mut routes);
    routes
}

fn all_counts(concealed: &[u32], melds: &[Meld]) -> [u8; 34] {
    let mut counts = [0u8; 34];
    for &tile in concealed {
        counts[(tile / 4) as usize] = counts[(tile / 4) as usize].saturating_add(1);
    }
    for meld in melds {
        for &tile in &meld.tiles {
            counts[(tile / 4) as usize] = counts[(tile / 4) as usize].saturating_add(1);
        }
    }
    counts
}

fn append_value_honors(
    observation: &Observation,
    counts: &[u8; 34],
    shanten: i32,
    decision: &CpuDecisionContext,
    routes: &mut Vec<RouteCandidate>,
) {
    let player = observation.player_id as usize;
    let seat_wind = 27 + (observation.player_id + 4 - observation.oya) % 4;
    let round_wind = 27 + observation.round_wind;
    let mut values = vec![(31u8, "白"), (32, "發"), (33, "中")];
    if seat_wind == round_wind {
        values.push((seat_wind, "連風牌"));
    } else {
        values.push((seat_wind, "自風"));
        values.push((round_wind, "場風"));
    }
    for (tile_type, name) in values {
        debug_assert!(is_value_honor_for(observation, player, tile_type));
        let held = counts[usize::from(tile_type)];
        let live = decision.attack_live_copies(usize::from(tile_type));
        let score = match held {
            3.. => 100.0,
            2 => 67.0 + live.min(2.0) * 12.0,
            1 if shanten >= 2 && live >= 2.0 => 24.0 + live * 5.0,
            _ => 0.0,
        };
        if score < 42.0 {
            continue;
        }
        routes.push(RouteCandidate {
            name: format!("役牌・{name}"),
            route_score: score.min(100.0),
            projected_win_percent: None,
            closed_han: Some(if seat_wind == round_wind && tile_type == seat_wind {
                2
            } else {
                1
            }),
            open_han: Some(if seat_wind == round_wind && tile_type == seat_wind {
                2
            } else {
                1
            }),
            is_yakuman: false,
            evidence: format!("{name}を{held}枚保持し、推定残りは約{live:.1}枚です。"),
            tradeoff: "鳴いても役が確定するため、門前打点と速度を比較します。".to_string(),
            priority: score + 8.0,
            fixed_role: None,
        });
    }
}

fn append_tanyao(
    counts: &[u8; 34],
    melds: &[Meld],
    total: usize,
    shanten: i32,
    routes: &mut Vec<RouteCandidate>,
) {
    let fixed_blocker = melds.iter().filter(|meld| meld.opened).any(|meld| {
        meld.tiles.iter().any(|tile| {
            let kind = tile / 4;
            kind >= 27 || matches!(kind % 9, 0 | 8)
        })
    });
    if fixed_blocker {
        return;
    }
    let simple = (0..27)
        .filter(|kind| !matches!(kind % 9, 0 | 8))
        .map(|kind| usize::from(counts[kind]))
        .sum::<usize>();
    let blockers = total.saturating_sub(simple);
    if simple < 8 || blockers > 4 {
        return;
    }
    let score = (96.0 - blockers as f64 * 17.0 - f64::from(shanten.max(0)) * 2.0).clamp(35.0, 96.0);
    routes.push(RouteCandidate {
        name: "タンヤオ".to_string(),
        route_score: score,
        projected_win_percent: None,
        closed_han: Some(1),
        open_han: Some(1),
        is_yakuman: false,
        evidence: format!("中張牌が{simple}枚、整理が必要な么九牌は{blockers}枚です。"),
        tradeoff: "鳴いても残りますが、仕掛け後の和了率と打点低下を比較します。".to_string(),
        priority: score + 5.0,
        fixed_role: None,
    });
}

fn append_flushes(
    counts: &[u8; 34],
    melds: &[Meld],
    total: usize,
    shanten: i32,
    routes: &mut Vec<RouteCandidate>,
) {
    let suit_counts = std::array::from_fn::<_, 3, _>(|suit| {
        counts[suit * 9..suit * 9 + 9]
            .iter()
            .map(|&count| usize::from(count))
            .sum::<usize>()
    });
    let honors = counts[27..]
        .iter()
        .map(|&count| usize::from(count))
        .sum::<usize>();
    let (suit, suited) = suit_counts
        .iter()
        .copied()
        .enumerate()
        .max_by_key(|(_, count)| *count)
        .unwrap_or((0, 0));
    let off_suit = suit_counts.iter().sum::<usize>().saturating_sub(suited);
    let fixed_off_suit = melds.iter().any(|meld| {
        meld.tiles.iter().any(|tile| {
            let kind = usize::from(tile / 4);
            kind < 27 && kind / 9 != suit
        })
    });
    if fixed_off_suit || suited < 7 {
        return;
    }
    let suit_name = ["萬子", "筒子", "索子"][suit];
    if off_suit <= 4 {
        let relevant = suited + honors;
        let score = (34.0 + relevant as f64 / total as f64 * 66.0
            - off_suit as f64 * 9.0
            - f64::from(shanten.max(0)))
        .clamp(35.0, 98.0);
        if score >= 45.0 {
            routes.push(RouteCandidate {
                name: format!("混一色・{suit_name}"),
                route_score: score,
                projected_win_percent: None,
                closed_han: Some(3),
                open_han: Some(2),
                is_yakuman: false,
                evidence: format!(
                    "{suit_name}{suited}枚・字牌{honors}枚で、他色は{off_suit}枚です。"
                ),
                tradeoff: "鳴くと1翻下がるため、速度上昇が打点低下に見合うか確認します。"
                    .to_string(),
                priority: score + 10.0,
                fixed_role: None,
            });
        }
    }
    let chinitsu_blockers = off_suit + honors;
    if chinitsu_blockers <= 4 {
        let score = (30.0 + suited as f64 / total as f64 * 70.0 - chinitsu_blockers as f64 * 10.0)
            .clamp(30.0, 97.0);
        if score >= 48.0 {
            routes.push(RouteCandidate {
                name: format!("清一色・{suit_name}"),
                route_score: score,
                projected_win_percent: None,
                closed_han: Some(6),
                open_han: Some(5),
                is_yakuman: false,
                evidence: format!(
                    "{suit_name}{suited}枚に対し、字牌・他色の整理は{chinitsu_blockers}枚です。"
                ),
                tradeoff: "高打点ですが、混一色で止める経路より局内和了率を落としやすい形です。"
                    .to_string(),
                priority: score + 7.0,
                fixed_role: None,
            });
        }
    }
}

fn append_pairs_and_triplets(
    counts: &[u8; 34],
    melds: &[Meld],
    closed: bool,
    shanten: i32,
    routes: &mut Vec<RouteCandidate>,
) {
    let pairs = counts.iter().filter(|&&count| count >= 2).count();
    let triplets = counts.iter().filter(|&&count| count >= 3).count();
    let unique = counts.iter().filter(|&&count| count > 0).count();
    if closed && melds.is_empty() {
        let chiitoi_shanten = 6i32 - pairs as i32 + (7i32 - unique as i32).max(0);
        if chiitoi_shanten <= 3 && pairs >= 3 {
            let score = (100.0 - f64::from(chiitoi_shanten.max(0)) * 19.0).clamp(43.0, 100.0);
            routes.push(RouteCandidate {
                name: "七対子".to_string(),
                route_score: score,
                projected_win_percent: None,
                closed_han: Some(2),
                open_han: None,
                is_yakuman: false,
                evidence: format!(
                    "対子が{pairs}組あり、七対子の専用距離は{chiitoi_shanten}シャンテンです。"
                ),
                tradeoff: "門前限定です。通常形の受け入れが広い場合は固定しません。".to_string(),
                priority: score + 6.0,
                fixed_role: None,
            });
        }
    }
    let has_chi = melds.iter().any(|meld| meld.meld_type == MeldType::Chi);
    if !has_chi && (triplets >= 2 || (triplets >= 1 && pairs >= 4)) {
        let score = (triplets as f64 * 22.0 + pairs.saturating_sub(triplets) as f64 * 10.0
            - f64::from(shanten.max(0)) * 2.0)
            .clamp(40.0, 96.0);
        routes.push(RouteCandidate {
            name: "対々和".to_string(),
            route_score: score,
            projected_win_percent: None,
            closed_han: Some(2),
            open_han: Some(2),
            is_yakuman: false,
            evidence: format!(
                "刻子候補{triplets}組・対子候補{pairs}組で、順子の固定副露はありません。"
            ),
            tradeoff: "ポンで速くできますが、対子を守りすぎて通常形を遅らせないよう比較します。"
                .to_string(),
            priority: score + 7.0,
            fixed_role: None,
        });
    }
}

fn append_sequence_routes(
    observation: &Observation,
    counts: &[u8; 34],
    melds: &[Meld],
    closed: bool,
    shanten: i32,
    routes: &mut Vec<RouteCandidate>,
) {
    if closed && !melds.iter().any(|meld| meld.meld_type != MeldType::Chi) {
        let links = sequence_link_count(counts);
        let seat_wind = usize::from(27 + (observation.player_id + 4 - observation.oya) % 4);
        let round_wind = usize::from(27 + observation.round_wind);
        let value_pair = [31usize, 32, 33, seat_wind, round_wind]
            .into_iter()
            .any(|kind| counts[kind] >= 2);
        if links >= 5 && shanten <= 3 && !value_pair {
            let score =
                (34.0 + links as f64 * 7.0 - f64::from(shanten.max(0)) * 5.0).clamp(42.0, 92.0);
            routes.push(RouteCandidate {
                name: "平和".to_string(),
                route_score: score,
                projected_win_percent: None,
                closed_han: Some(1),
                open_han: None,
                is_yakuman: false,
                evidence: format!(
                    "順子・両面へつながる隣接形が{links}あり、役牌対子はありません。"
                ),
                tradeoff: "門前と両面待ちが必要です。形の悪化を伴うなら役より和了率を優先します。"
                    .to_string(),
                priority: score + 4.0,
                fixed_role: None,
            });
        }
    }

    let mut best_sanshoku = (0usize, 0usize);
    for start in 0..=6 {
        let per_suit = std::array::from_fn::<_, 3, _>(|suit| {
            (0..3)
                .filter(|offset| counts[suit * 9 + start + offset] > 0)
                .count()
        });
        let coverage = per_suit.iter().sum();
        if per_suit.iter().all(|&value| value >= 1) && coverage > best_sanshoku.1 {
            best_sanshoku = (start, coverage);
        }
    }
    if best_sanshoku.1 >= 6 {
        let score = (best_sanshoku.1 as f64 / 9.0 * 100.0 - f64::from(shanten.max(0)) * 2.0)
            .clamp(40.0, 96.0);
        routes.push(RouteCandidate {
            name: "三色同順".to_string(),
            route_score: score,
            projected_win_percent: None,
            closed_han: Some(2),
            open_han: Some(1),
            is_yakuman: false,
            evidence: format!(
                "{}{}{}の三色候補で、必要9種中{}種を保持しています。",
                best_sanshoku.0 + 1,
                best_sanshoku.0 + 2,
                best_sanshoku.0 + 3,
                best_sanshoku.1
            ),
            tradeoff: "鳴くと1翻下がります。三色を残すための受け入れ減少と比較します。".to_string(),
            priority: score + 6.0,
            fixed_role: None,
        });
    }

    let (ittsu_suit, ittsu_coverage) = (0..3)
        .map(|suit| {
            let coverage = (0..9).filter(|rank| counts[suit * 9 + rank] > 0).count();
            (suit, coverage)
        })
        .max_by_key(|(_, coverage)| *coverage)
        .unwrap_or((0, 0));
    let thirds_present = [0usize, 3, 6]
        .into_iter()
        .all(|start| (start..start + 3).any(|rank| counts[ittsu_suit * 9 + rank] > 0));
    if ittsu_coverage >= 6 && thirds_present {
        let score = (ittsu_coverage as f64 / 9.0 * 100.0 - f64::from(shanten.max(0)) * 2.0)
            .clamp(40.0, 96.0);
        routes.push(RouteCandidate {
            name: "一気通貫".to_string(),
            route_score: score,
            projected_win_percent: None,
            closed_han: Some(2),
            open_han: Some(1),
            is_yakuman: false,
            evidence: format!(
                "{}の123・456・789すべてに材料があり、9種中{ittsu_coverage}種を保持しています。",
                ["萬子", "筒子", "索子"][ittsu_suit]
            ),
            tradeoff: "鳴くと1翻下がります。中央のくっつきや両面を壊してまで固定しません。"
                .to_string(),
            priority: score + 5.0,
            fixed_role: None,
        });
    }

    if closed {
        let best_double_sequence = (0..3)
            .flat_map(|suit| (0..=6).map(move |start| (suit, start)))
            .map(|(suit, start)| {
                (0..3)
                    .map(|offset| usize::from(counts[suit * 9 + start + offset].min(2)))
                    .sum::<usize>()
            })
            .max()
            .unwrap_or(0);
        if best_double_sequence >= 5 && shanten <= 3 {
            let score = (best_double_sequence as f64 / 6.0 * 100.0
                - f64::from(shanten.max(0)) * 3.0)
                .clamp(42.0, 94.0);
            routes.push(RouteCandidate {
                name: "一盃口".to_string(),
                route_score: score,
                projected_win_percent: None,
                closed_han: Some(1),
                open_han: None,
                is_yakuman: false,
                evidence: format!(
                    "同一順子2組の必要6枚中{best_double_sequence}枚分がそろっています。"
                ),
                tradeoff: "門前限定です。同じ牌を重ねるために良形変化を狭めない範囲で残します。"
                    .to_string(),
                priority: score + 2.0,
                fixed_role: None,
            });
        }
    }
}

fn sequence_link_count(counts: &[u8; 34]) -> usize {
    (0..3)
        .map(|suit| {
            let base = suit * 9;
            let adjacent = (0..8)
                .filter(|rank| counts[base + rank] > 0 && counts[base + rank + 1] > 0)
                .count();
            let gap = (0..7)
                .filter(|rank| counts[base + rank] > 0 && counts[base + rank + 2] > 0)
                .count();
            adjacent + gap
        })
        .sum()
}

fn append_terminal_routes(
    counts: &[u8; 34],
    melds: &[Meld],
    _closed: bool,
    shanten: i32,
    routes: &mut Vec<RouteCandidate>,
) {
    let terminal_honors = (0..34)
        .filter(|kind| *kind >= 27 || matches!(kind % 9, 0 | 8))
        .map(|kind| usize::from(counts[kind]))
        .sum::<usize>();
    let edge_support = (0..27)
        .filter(|kind| matches!(kind % 9, 1 | 7))
        .map(|kind| usize::from(counts[kind]))
        .sum::<usize>();
    let fixed_chanta = melds.iter().all(|meld| {
        meld.tiles.iter().any(|tile| {
            let kind = tile / 4;
            kind >= 27 || matches!(kind % 9, 0 | 8)
        })
    });
    if fixed_chanta && terminal_honors >= 4 && terminal_honors + edge_support >= 7 {
        let score = (terminal_honors as f64 * 7.0 + edge_support as f64 * 4.0
            - f64::from(shanten.max(0)) * 2.0)
            .clamp(40.0, 90.0);
        routes.push(RouteCandidate {
            name: "チャンタ".to_string(),
            route_score: score,
            projected_win_percent: None,
            closed_han: Some(2),
            open_han: Some(1),
            is_yakuman: false,
            evidence: format!(
                "么九牌{terminal_honors}枚と端の順子材料{edge_support}枚があります。"
            ),
            tradeoff: "鳴くと1翻下がり、中央牌の良形を使いにくくなるため和了率と比較します。"
                .to_string(),
            priority: score,
            fixed_role: None,
        });
    }
    let honors = counts[27..]
        .iter()
        .map(|&count| usize::from(count))
        .sum::<usize>();
    if honors == 0 && fixed_chanta && terminal_honors >= 5 && terminal_honors + edge_support >= 8 {
        let score = (terminal_honors as f64 * 7.0 + edge_support as f64 * 4.0
            - f64::from(shanten.max(0)))
        .clamp(45.0, 92.0);
        routes.push(RouteCandidate {
            name: "純チャン".to_string(),
            route_score: score,
            projected_win_percent: None,
            closed_han: Some(3),
            open_han: Some(2),
            is_yakuman: false,
            evidence: format!(
                "字牌がなく、老頭牌{terminal_honors}枚と端の順子材料{edge_support}枚があります。"
            ),
            tradeoff: "中央の良形と交換しやすい高打点経路なので、必要打点がある局面で強めます。"
                .to_string(),
            priority: score + 4.0,
            fixed_role: None,
        });
    }
}

fn append_yakuman_routes(
    counts: &[u8; 34],
    melds: &[Meld],
    closed: bool,
    _shanten: i32,
    routes: &mut Vec<RouteCandidate>,
) {
    let terminal_honor_types = [0usize, 8, 9, 17, 18, 26, 27, 28, 29, 30, 31, 32, 33];
    let kokushi_unique = terminal_honor_types
        .iter()
        .filter(|&&kind| counts[kind] > 0)
        .count();
    let kokushi_pair = terminal_honor_types.iter().any(|&kind| counts[kind] >= 2);
    if closed && melds.is_empty() && kokushi_unique >= 9 {
        let score = (kokushi_unique as f64 / 13.0 * 88.0 + f64::from(kokushi_pair) * 12.0)
            .clamp(60.0, 100.0);
        routes.push(yakuman_candidate(
            "国士無双",
            score,
            format!(
                "么九牌13種中{kokushi_unique}種を持ち、対子は{}。",
                if kokushi_pair { "あり" } else { "なし" }
            ),
            "通常形の和了率を大きく失うため、配牌級の距離でだけ候補に残します。",
            false,
        ));
    }

    let dragon_support = (31..=33)
        .map(|kind| usize::from(counts[kind].min(3)))
        .sum::<usize>();
    if dragon_support >= 6 {
        routes.push(yakuman_candidate(
            "大三元",
            (dragon_support as f64 / 9.0 * 100.0).clamp(66.0, 100.0),
            format!("三元牌の必要9枚中{dragon_support}枚分を保持しています。"),
            "三元牌を絞られる前に、通常の役牌和了との両方を残します。",
            true,
        ));
    }

    let wind_support = (27..=30)
        .map(|kind| usize::from(counts[kind].min(3)))
        .sum::<usize>();
    if wind_support >= 8 {
        routes.push(yakuman_candidate(
            "四喜和",
            (wind_support as f64 / 12.0 * 100.0).clamp(66.0, 100.0),
            format!("風牌の刻子材料12枚中{wind_support}枚分を保持しています。"),
            "小四喜・大四喜の両方を残しますが、場に出た風牌枚数で早めに撤退します。",
            true,
        ));
    }

    let triplets = counts.iter().filter(|&&count| count >= 3).count();
    let pairs = counts.iter().filter(|&&count| count >= 2).count();
    if closed && triplets >= 3 && pairs >= 4 {
        let score = (triplets as f64 * 22.0 + pairs as f64 * 5.0).clamp(70.0, 100.0);
        routes.push(yakuman_candidate(
            "四暗刻",
            score,
            format!("暗刻候補{triplets}組・対子候補{pairs}組です。"),
            "ポンすると消えるため、対々和で速度を取る分岐と比較します。",
            false,
        ));
    }

    let all_tiles = counts
        .iter()
        .map(|&count| usize::from(count))
        .sum::<usize>()
        .max(1);
    let honors = counts[27..]
        .iter()
        .map(|&count| usize::from(count))
        .sum::<usize>();
    if honors >= 9 && all_tiles - honors <= 2 {
        routes.push(yakuman_candidate(
            "字一色",
            (honors as f64 / all_tiles as f64 * 100.0).clamp(68.0, 100.0),
            format!("字牌が{honors}枚で、数牌は{}枚です。", all_tiles - honors),
            "役牌・対々和・混一色の現実的な和了経路も同時に残します。",
            true,
        ));
    }

    let green_types = [19usize, 20, 21, 23, 25, 32];
    let green = green_types
        .iter()
        .map(|&kind| usize::from(counts[kind]))
        .sum::<usize>();
    if green >= 9 && all_tiles - green <= 2 {
        routes.push(yakuman_candidate(
            "緑一色",
            (green as f64 / all_tiles as f64 * 100.0).clamp(68.0, 100.0),
            format!(
                "緑一色に使える牌が{green}枚で、非対応牌は{}枚です。",
                all_tiles - green
            ),
            "索子の通常形や發の役牌和了を壊さない範囲で追います。",
            true,
        ));
    }
}

fn yakuman_candidate(
    name: &str,
    score: f64,
    evidence: String,
    tradeoff: &str,
    open_allowed: bool,
) -> RouteCandidate {
    RouteCandidate {
        name: name.to_string(),
        route_score: score,
        projected_win_percent: None,
        closed_han: None,
        open_han: open_allowed.then_some(13),
        is_yakuman: true,
        evidence,
        tradeoff: tradeoff.to_string(),
        priority: score - if score < 88.0 { 18.0 } else { 0.0 },
        fixed_role: (score < 88.0).then_some("possibility"),
    }
}

fn append_dora_material(
    observation: &Observation,
    concealed: &[u32],
    melds: &[Meld],
    routes: &mut Vec<RouteCandidate>,
) {
    let counts = all_counts(concealed, melds);
    let dora_types = observation
        .dora_indicators
        .iter()
        .map(|tile| next_dora_type((tile / 4) as u8))
        .collect::<Vec<_>>();
    let dora = dora_types
        .iter()
        .map(|&kind| counts[usize::from(kind)])
        .sum::<u8>();
    // Meld tile references have a different integer width, so count their red
    // fives separately instead of exposing representation details to callers.
    let meld_red = melds
        .iter()
        .flat_map(|meld| meld.tiles.iter())
        .filter(|&&tile| matches!(tile, 16 | 52 | 88))
        .count();
    let red = concealed
        .iter()
        .filter(|&&tile| matches!(tile, 16 | 52 | 88))
        .count()
        + meld_red;
    if dora == 0 && red == 0 {
        return;
    }
    let total = usize::from(dora) + red;
    routes.push(RouteCandidate {
        name: "ドラ材料".to_string(),
        route_score: 100.0,
        projected_win_percent: None,
        closed_han: Some(total.min(u8::MAX as usize) as u8),
        open_han: Some(total.min(u8::MAX as usize) as u8),
        is_yakuman: false,
        evidence: format!("ドラ{dora}枚・赤ドラ{red}枚を保持しています。"),
        tradeoff: "ドラは役ではないため、鳴く前に成立役を別に確保します。".to_string(),
        priority: 30.0 + total as f64 * 3.0,
        fixed_role: Some("bonus"),
    });
}

fn append_riichi_fallback(
    observation: &Observation,
    melds: &[Meld],
    shanten: i32,
    routes: &mut Vec<RouteCandidate>,
) {
    if melds.iter().any(|meld| meld.opened) {
        return;
    }
    let already_declared = observation.riichi_declared[observation.player_id as usize];
    let score = if already_declared {
        100.0
    } else {
        (86.0 - f64::from(shanten.max(0)) * 12.0).clamp(38.0, 86.0)
    };
    routes.push(RouteCandidate {
        name: "門前リーチ".to_string(),
        route_score: score,
        projected_win_percent: None,
        closed_han: Some(1),
        open_han: None,
        is_yakuman: false,
        evidence: if already_declared {
            "リーチ済みで、現在の待ちと打点に含まれています。".to_string()
        } else {
            "門前を維持しており、固有役がなくてもテンパイ時に役を確保できます。".to_string()
        },
        tradeoff: "鳴くと消えるため、仕掛けによる和了率上昇と比較します。".to_string(),
        priority: 28.0 + f64::from(shanten <= 1) * 8.0,
        fixed_role: Some("fallback"),
    });
}

fn is_target_yaku(id: u32) -> bool {
    !matches!(id, 1..=6 | 18 | 30..=34)
}

fn yaku_name(id: u32) -> String {
    match id {
        7 => "役牌・白".to_string(),
        8 => "役牌・發".to_string(),
        9 => "役牌・中".to_string(),
        10 => "役牌・自風".to_string(),
        11 => "役牌・場風".to_string(),
        12 => "タンヤオ".to_string(),
        13 => "一盃口".to_string(),
        14 => "平和".to_string(),
        15 => "チャンタ".to_string(),
        21 => "対々和".to_string(),
        25 => "七対子".to_string(),
        26 => "純チャン".to_string(),
        42 | 49 => "国士無双".to_string(),
        43 | 50 => "四喜和".to_string(),
        other => riichienv_core::yaku::get_yaku_by_id(other)
            .map(|yaku| yaku.name)
            .unwrap_or_else(|| format!("役{other}")),
    }
}

fn yaku_han(id: u32) -> (Option<u8>, Option<u8>) {
    match id {
        7..=12 | 19..=24 => (
            Some(if id == 19 || (20..=25).contains(&id) {
                2
            } else {
                1
            }),
            Some(if id == 19 || (20..=24).contains(&id) {
                2
            } else {
                1
            }),
        ),
        13 | 14 => (Some(1), None),
        15..=17 => (Some(2), Some(1)),
        25 => (Some(2), None),
        26 | 27 => (Some(3), Some(2)),
        28 => (Some(3), None),
        29 => (Some(6), Some(5)),
        35.. => (None, yakuman_open_allowed(id).then_some(13)),
        _ => (Some(1), Some(1)),
    }
}

fn yakuman_open_allowed(id: u32) -> bool {
    matches!(id, 37 | 39..=41 | 43 | 44 | 50)
}
