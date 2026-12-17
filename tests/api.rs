use orbit_ai::*;
use std::{
    io::Write,
    process::{Command, Stdio},
};
fn hand() -> DiscardPosition {
    DiscardPosition::new(
        [
            "1m", "2m", "3m", "4p", "5pr", "6p", "2s", "3s", "4s", "7s", "8s", "E", "E", "9p",
        ]
        .map(String::from)
        .to_vec(),
    )
}
#[test]
fn decision_and_advice() {
    let obs = discard_position(&hand()).unwrap();
    for level in 1..=6 {
        assert!(
            obs.legal_actions_method()
                .contains(&choose(&obs, level).unwrap())
        );
    }
    let advice = analyze(&obs).unwrap();
    assert_eq!(advice.action, choose(&obs, 6).unwrap());
    assert_eq!(advice.candidates.len(), 14);
    assert!(advice.candidates.iter().any(|c| c.action == advice.action));
    assert!(advice.explanation.is_object());
    assert_eq!(
        advice.explanation["opponentReads"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}
#[test]
fn bad_input() {
    let mut p = hand();
    let mut obs = discard_position(&p).unwrap();
    for level in [0, 7] {
        assert!(choose(&obs, level).is_err());
    }
    obs.hands[1].push(35);
    assert!(analyze(&obs).is_err());
    for bad in ["5pr", "9z", "🀄", "0s"] {
        p.dora_indicator = Some(bad.into());
        assert!(discard_position(&p).is_err());
    }
    p.dora_indicator = None;
    p.hand.pop();
    assert!(discard_position(&p).is_err());
}
#[test]
fn response() {
    let mut o = discard_position(&hand()).unwrap();
    o.hands[0].pop();
    o.drawn_tile = None;
    o.last_discard = Some(92);
    o.last_discard_player = Some(3);
    o.discards[3].push(92);
    let ron = Action::new(ActionType::Ron, Some(92), vec![], Some(0));
    let obs = o.with_decision(
        vec![
            ron.clone(),
            Action::new(ActionType::Pass, None, vec![], Some(0)),
        ],
        vec![],
    );
    assert_eq!(choose(&obs, 6).unwrap(), ron);
}
#[test]
fn cli_recovers() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_orbit-ai"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(
        child.stdin.take().unwrap(),
        "bad\n{}",
        include_str!("../examples/hands.jsonl").trim()
    )
    .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let rows: Vec<serde_json::Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(rows.len(), 5);
    assert!(rows[0]["error"].is_string());
    for (pair, tile) in rows[1..].chunks_exact(2).zip(["3s", "7s"]) {
        assert_eq!(pair[0]["tile"], tile);
        assert_eq!(pair[1]["action"], pair[0]["action"]);
        assert_eq!(pair[1]["candidates"].as_array().unwrap().len(), 14);
    }
}

#[test]
fn hidden_events() {
    let o = discard_position(&hand()).unwrap();
    for raw in [
        r#"{"type":"tsumo","actor":1,"pai":"C"}"#,
        r#"{"type":"start_kyoku","tehais":[[],["C"],[],[]]}"#,
    ] {
        let private = o
            .clone()
            .with_decision(o.legal_actions_method(), vec![raw.into()]);
        assert!(choose(&private, 1).is_err());
        let mut value = serde_json::to_value(&private).unwrap();
        value["river_events"] = serde_json::json!([r#"{"type":"start_kyoku"}"#]);
        let both: Observation = serde_json::from_value(value).unwrap();
        assert!(choose(&both, 1).is_err());
    }
}
