use super::*;
use riichienv_core::parser::mjai_to_tid;
use serde::Deserialize;

/// Closed-hand discard exercise. All seats are closed, no riichi or calls.
/// Tiles use MJAI spelling. The last of the 14 tiles is the draw.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DiscardPosition {
    pub hand: Vec<String>,
    #[serde(default)]
    pub player: u8,
    #[serde(default)]
    pub dealer: u8,
    #[serde(default)]
    pub round_wind: u8,
    #[serde(default)]
    pub hand_index: u8,
    #[serde(default = "starting_scores")]
    pub scores: [i32; 4],
    #[serde(default)]
    pub rivers: [Vec<String>; 4],
    #[serde(default)]
    pub dora_indicator: Option<String>,
}
fn starting_scores() -> [i32; 4] {
    [25000; 4]
}
impl DiscardPosition {
    pub fn new(hand: Vec<String>) -> Self {
        Self {
            hand,
            player: 0,
            dealer: 0,
            round_wind: 0,
            hand_index: 0,
            scores: starting_scores(),
            rivers: Default::default(),
            dora_indicator: None,
        }
    }
}

/// Construct a discard-only observation with one red five per suit.
/// This exercise intentionally excludes win declarations, riichi and kan.
///
/// ```
/// let hand = ["1m","2m","3m","4p","5pr","6p","2s","3s","4s","7s","8s","E","E","9p"];
/// let obs = orbit_ai::discard_position(&orbit_ai::DiscardPosition::new(hand.map(String::from).to_vec()))?;
/// let action = orbit_ai::choose(&obs, 3)?;
/// assert!(obs.legal_actions_method().contains(&action));
/// # Ok::<(),orbit_ai::Error>(())
/// ```
pub fn discard_position(p: &DiscardPosition) -> Result<Observation, Error> {
    if p.player >= 4 || p.hand.len() != 14 {
        return Err(Error("expected player 0..3 and 14 tiles"));
    }
    let count: usize = p.rivers.iter().map(Vec::len).sum();
    if count > 69 || p.rivers.iter().any(|v| v.len() > 18) {
        return Err(Error("too many discards"));
    }
    let mut used = [false; 136];
    let mut take = |s: &String| -> Result<u8, Error> {
        let id = mjai_to_tid(s)
            .filter(|&t| t < 136 && tile_name(t) == *s)
            .ok_or(Error("invalid MJAI tile"))?;
        let t = (id..id / 4 * 4 + 4)
            .find(|&i| !used[i as usize] && tile_name(i) == *s)
            .ok_or(Error("too many copies of a tile or red five"))?;
        used[t as usize] = true;
        Ok(t)
    };
    let mut hands: [Vec<u8>; 4] = Default::default();
    let seat = p.player as usize;
    hands[seat] = p.hand.iter().map(&mut take).collect::<Result<_, _>>()?;
    let draw = hands[seat].last().copied();
    let mut discards: [Vec<u8>; 4] = Default::default();
    for (river, tiles) in discards.iter_mut().zip(&p.rivers) {
        *river = tiles.iter().map(&mut take).collect::<Result<_, _>>()?;
    }
    let indicators = p
        .dora_indicator
        .iter()
        .map(take)
        .collect::<Result<_, _>>()?;
    let actions = hands[seat]
        .iter()
        .map(|&id| Action::new(ActionType::Discard, Some(id), vec![], Some(p.player)))
        .collect();
    let mut obs = Observation::new(
        p.player,
        hands,
        Default::default(),
        discards,
        indicators,
        p.scores,
        [false; 4],
        actions,
        vec![],
        0,
        0,
        p.round_wind,
        p.dealer,
        p.hand_index,
        vec![],
        false,
        [None; 4],
        [None; 4],
        None,
        draw,
    );
    obs.tiles_remaining = 69 - count as u8;
    validate(&obs)?;
    Ok(obs)
}

pub(super) fn validate(o: &Observation) -> Result<(), Error> {
    let p = o.player_id as usize;
    if p >= 4
        || o.oya >= 4
        || o.kyoku_index >= 4
        || o.round_wind >= 4
        || o.tiles_remaining > 70
        || o.riichi_sticks > 100
        || o.scores
            .iter()
            .any(|x| !(-1_000_000..=1_000_000).contains(x))
    {
        return Err(Error("invalid seat, round, score or wall"));
    }
    if o.hands
        .iter()
        .enumerate()
        .any(|(i, h)| i != p && !h.is_empty())
    {
        return Err(Error("opponents' concealed hands must be empty"));
    }
    if o.barrier_armed_players.contains(&true)
        || o.barrier_protected_discards.iter().any(|x| !x.is_empty())
    {
        return Err(Error("equipment is unsupported"));
    }
    if o.melds.iter().any(|m| m.len() > 4)
        || o.discards.iter().any(|d| d.len() > 70)
        || o.dora_indicators.len() > 5
        || o.last_discard_player.is_some_and(|i| i >= 4)
        || o.last_discard.is_some_and(|t| t >= 136)
        || o.riichi_sutehais
            .iter()
            .chain(&o.last_tedashis)
            .flatten()
            .any(|&t| t >= 136)
        || o.drawn_tile
            .is_some_and(|t| !o.hands[p].contains(&u32::from(t)) || t >= 136)
        || o.waits.iter().any(|&t| t >= 34)
        || o.riichi_passed_tile_types
            .iter()
            .flatten()
            .flatten()
            .any(|&t| t >= 34)
    {
        return Err(Error("invalid public tile or table size"));
    }
    for raw in o.all_events() {
        let event: serde_json::Value =
            serde_json::from_str(raw).map_err(|_| Error("invalid MJAI event"))?;
        if event["type"] == "tsumo"
            && event["actor"].as_u64() != Some(p as u64)
            && !event["pai"].is_null()
            && event["pai"] != "?"
        {
            return Err(Error("private opponent draw"));
        }
        if let Some(hands) = event.get("tehais") {
            let seats = hands.as_array().ok_or(Error("invalid initial hands"))?;
            if seats.len() != 4
                || seats
                    .iter()
                    .enumerate()
                    .any(|(i, h)| i != p && h.as_array().is_none_or(|a| a.iter().any(|t| t != "?")))
            {
                return Err(Error("private initial hands"));
            }
        }
    }
    let mut seen = [false; 136];
    for &tile in o.hands[p]
        .iter()
        .chain(&o.dora_indicators)
        .chain(o.discards.iter().flatten())
    {
        if tile >= 136 || std::mem::replace(&mut seen[tile as usize], true) {
            return Err(Error("invalid or repeated physical tile"));
        }
    }
    let mut meld_seen = [false; 136];
    for m in o.melds.iter().flatten() {
        let n = match m.meld_type {
            MeldType::Chi | MeldType::Pon => 3,
            _ => 4,
        };
        if m.tiles.len() != n
            || !(-1..=3).contains(&m.from_who)
            || m.called_tile.is_some_and(|id| !m.tiles.contains(&id))
        {
            return Err(Error("invalid meld"));
        }
        for &t in &m.tiles {
            if t >= 136
                || std::mem::replace(&mut meld_seen[t as usize], true)
                || (seen[t as usize]
                    && !(Some(t) == m.called_tile
                        && o.discards.iter().any(|r| r.contains(&u32::from(t)))))
            {
                return Err(Error("invalid meld tile"));
            }
            seen[t as usize] = true;
        }
    }
    let legal = o.legal_actions_method();
    if legal.is_empty() || legal.len() > 128 {
        return Err(Error("expected 1..128 legal actions"));
    }
    let hand = &o.hands[p];
    let held = |t: u8| hand.contains(&u32::from(t));
    for a in legal {
        use ActionType::*;
        let response = matches!(a.action_type, Chi | Pon | Daiminkan | Ron | Pass);
        let required = match a.action_type {
            Chi | Pon => 2,
            Daiminkan | Kakan => 3,
            Ankan => 4,
            _ => 0,
        };
        if hand.len() + o.melds[p].len() * 3 != if response { 13 } else { 14 }
            || a.actor != Some(o.player_id)
            || a.action_type == Kita
            || a.tile.is_some_and(|t| t >= 136)
            || a.consume_tiles.len() != required
            || a.consume_tiles
                .iter()
                .enumerate()
                .any(|(i, t)| a.consume_tiles[..i].contains(t))
            || (a.action_type == Kakan
                && !o.melds[p].iter().any(|m| {
                    m.meld_type == MeldType::Pon
                        && m.tiles.iter().all(|t| a.consume_tiles.contains(t))
                }))
            || a.consume_tiles
                .iter()
                .any(|&t| t >= 136 || (a.action_type != Kakan && !held(t)))
            || (!matches!(a.action_type, Pass | Riichi | KyushuKyuhai) && a.tile.is_none())
            || (matches!(a.action_type, Discard | Tsumo | Ankan | Kakan)
                && !a.tile.is_some_and(held))
        {
            return Err(Error("inconsistent legal action or hand size"));
        }
    }
    Ok(())
}
