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
    for level in 1..=7 {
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
    for level in [0, 8] {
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
    assert_eq!(choose(&obs, 7).unwrap(), ron);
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
    assert_eq!(rows.len(), 3);
    assert!(rows[0]["error"].is_string());
    assert_eq!(rows[1]["tile"], "5s");
    assert_eq!(rows[2]["action"], rows[1]["action"]);
    let candidates = rows[2]["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 14);
    for (id, count) in [(76, 7), (89, 3)] {
        let candidate = candidates
            .iter()
            .find(|c| c["action"]["tile"] == id)
            .unwrap();
        assert_eq!(candidate["shantenAfter"], 0);
        assert_eq!(candidate["effectiveTiles"], count);
    }
    assert!(
        !rows[2]["explanation"]["handReasons"]
            .as_array()
            .unwrap()
            .is_empty()
    );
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

#[test]
fn level_seven_advice_uses_the_same_policy_and_rejects_hidden_hands() {
    let mut obs = discard_position(&hand()).unwrap();
    let advice = analyze_with_level(&obs, 7).unwrap();
    assert_eq!(advice.action, choose(&obs, 7).unwrap());
    assert_eq!(advice.explanation["policyId"], "orbit-level7");
    assert!(
        advice
            .candidates
            .iter()
            .any(|c| c.action == advice.action && c.score == 100)
    );
    assert!(analyze_with_level(&obs, 5).is_err());
    obs.hands[2].push(88);
    assert!(choose(&obs, 7).is_err());
    assert!(analyze_with_level(&obs, 7).is_err());
}

#[test]
fn level_seven_example_and_japanese_explanation() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_orbit-ai"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(include_bytes!("../examples/level7.jsonl"))
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let lines: Vec<serde_json::Value> = std::str::from_utf8(&out.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0]["tile"], "1s");
    assert_eq!(lines[1]["tile"], "8s");
    assert_eq!(lines[1]["action"], lines[2]["action"]);
    let explanation = &lines[2]["explanation"];
    assert_eq!(explanation["policyId"], "orbit-level7");
    assert!(
        explanation["policyReasons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|reason| reason.as_str().unwrap().contains("現物が手牌に1枚"))
    );
    for tile in [72, 100] {
        let candidate = lines[2]["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["action"]["tile"] == tile)
            .unwrap();
        assert_eq!(candidate["shantenAfter"], 2);
        assert_eq!(candidate["effectiveTiles"], 14);
    }
}
