use crate::river_read::*;
use crate::{DiscardPosition, Meld, MeldType, discard_position};
use riichienv_core::{observation::Observation, parser::tid_to_mjai};

fn table() -> Observation {
    let tiles = [
        "1m", "2m", "3m", "4p", "5pr", "6p", "2s", "3s", "4s", "7s", "8s", "E", "E", "9p",
    ];
    let mut o = discard_position(&DiscardPosition::new(tiles.map(String::from).to_vec())).unwrap();
    o.discards[1] = vec![112, 116, 120, 124, 128, 32, 17, 40, 44];
    o.tsumogiri_flags[1] = vec![false, false, false, false, false, false, false, true, true];
    o
}
#[test]
fn order_changes_read() {
    let mut o = table();
    let locked = read(&o, 1, 0.3);
    assert!(locked.probability > 0.3);
    assert_eq!(locked.last_change, Some((7, 17, 2)));
    o.discards[1].swap(5, 6);
    assert_eq!(read(&o, 1, 0.3).probability, 0.3);
    o.tsumogiri_flags[1].pop();
    assert_eq!(read(&o, 1, 0.3).probability, 0.3);
}
#[test]
fn defense_overrides_lock() {
    let mut o = table();
    o.riichi_declared[2] = true;
    o.scene_post_threat_discard_counts[1] = 3;
    o.scene_post_threat_genbutsu_counts[1] = 3;
    o.scene_post_threat_tsumogiri_counts[1] = 2;
    assert!(read(&o, 1, 0.3).probability < 0.3);
    o.riichi_declared[1] = true;
    assert_eq!(read(&o, 1, 0.3).probability, 1.);
}
#[test]
fn call_resets_history() {
    let mut o = table();
    o.melds[1].push(Meld {
        meld_type: MeldType::Pon,
        tiles: vec![132, 133, 134],
        opened: true,
        from_who: 3,
        called_tile: Some(132),
    });
    assert_eq!(read(&o, 1, 0.3).probability, 0.3);
    o.scene_has_called[1] = true;
    o.scene_discards_since_last_call[1] = 1;
    o.tsumogiri_flags[1][8] = false;
    o.discards[1][8] = 104;
    assert!(read(&o, 1, 0.3).probability < 0.3);
    let outer = read(&o, 1, 0.3).probability;
    o.discards[1][8] = 44;
    assert!(read(&o, 1, 0.3).probability > outer);
}

fn history(follow: bool) -> Observation {
    let mut o = table();
    o.riichi_declared[2] = true;
    o.discards = [vec![], vec![40, 20], vec![116, 32, 56], vec![41]];
    o.tsumogiri_flags = [
        vec![],
        vec![false, false],
        vec![false, false, true],
        vec![true],
    ];
    let mut events = vec![r#"{"type":"start_kyoku"}"#.to_owned()];
    let sequence = if follow {
        vec![2, 2, 3, 1, 2, 1]
    } else {
        vec![2, 2, 1, 3, 2, 1]
    };
    let mut pos = [0; 4];
    for i in sequence {
        let j = pos[i];
        if i == 2 && j == 1 {
            events.push(r#"{"type":"reach","actor":2}"#.into());
        }
        events.push(serde_json::json!({"type":"dahai","actor":i,"pai":tid_to_mjai(o.discards[i][j] as u8),"tsumogiri":o.tsumogiri_flags[i][j]}).to_string());
        pos[i] += 1;
    }
    o.clone().with_decision(o.legal_actions_method(), events)
}
#[test]
fn future_safety_is_not_retroactive() {
    let a = history(true);
    let b = history(false);
    assert_eq!(a.discards, b.discards);
    let x = timeline(&a).unwrap()[1];
    let y = timeline(&b).unwrap()[1];
    assert_eq!((x.follow, x.safe_hand, y.follow, y.safe_hand), (1, 1, 0, 0));
    assert!(x.skipped & bit(29) != 0);
    assert_eq!(y.skipped, 0);
    assert!(read(&a, 1, 0.4).probability < read(&b, 1, 0.4).probability);
    let incomplete = a
        .clone()
        .with_decision(a.legal_actions_method(), a.public_events()[1..].to_vec());
    assert!(timeline(&incomplete).is_none());
}
#[test]
fn reflection_conserves_physical_tiles() {
    use crate::opponent_value::{
        OpponentProfiles, opponent_belief_snapshot_with_sequence_reading as snapshot,
        public_visible_type_counts,
    };
    let o = history(true);
    let off = snapshot(&o, OpponentProfiles::product_defaults(), false, false);
    let on = snapshot(&o, OpponentProfiles::product_defaults(), false, true);
    assert!(on.joint_opponent_counts[1][29] > 0.);
    assert!(on.joint_opponent_counts[1][29] < off.joint_opponent_counts[1][29]);
    assert!(on.joint_opponent_counts[3][29] > off.joint_opponent_counts[3][29]);
    for (k, count) in public_visible_type_counts(&o).into_iter().enumerate() {
        let total = count as f64
            + on.joint_opponent_counts
                .iter()
                .map(|seat| seat[k])
                .sum::<f64>()
            + on.drawable_copies[k]
            + on.dead_wall_copies[k];
        assert!((total - 4.).abs() < 1e-6);
    }
}
