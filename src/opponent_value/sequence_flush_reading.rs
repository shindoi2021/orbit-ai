//! Level 6 research hypothesis from CASE24: a river's order and
//! tedashi/tsumogiri distinction carry information that a suit count loses.
//! V3 retains the frozen count prior unless off-suit retention and a scarce-honor tedashi provide
//! context. The broad V1 terminal/tsumogiri reweighting failed diagnostics.
//! These are soft likelihood weights, not proofs that a flush is impossible.
//! The existing posterior allocation owns copy conservation and legal waits.

use super::HandReadEvidence;

pub(super) fn flush_rejection_evidence(evidence: &HandReadEvidence, suit: u8) -> f64 {
    let legacy = evidence
        .discards
        .iter()
        .filter(|&&tile| tile < 27 && tile / 9 == suit)
        .count()
        .min(5) as f64;
    // Do not infer hand changes from absent flags or move this open-hand
    // hypothesis into declared riichi/closed play. Old observations stay valid.
    if suit >= 3
        || evidence.meld_count < 2
        || evidence.riichi_discard_index.is_some()
        || evidence.tsumogiri_flags.len() != evidence.discards.len()
    {
        return legacy;
    }

    let mut released_terminals = [[false; 2]; 3];
    let mut order_evidence: f64 = 0.0;
    for (index, (&tile, &tsumogiri)) in evidence
        .discards
        .iter()
        .zip(&evidence.tsumogiri_flags)
        .enumerate()
    {
        if tsumogiri || tile >= 27 || tile / 9 == suit {
            continue;
        }
        let rank = tile % 9;
        let discarded_suit = tile / 9;
        if rank == 0 || rank == 8 {
            if index < 3 {
                released_terminals[usize::from(discarded_suit)][usize::from(rank == 8)] = true;
            }
        } else {
            // Off-suit 9 -> later 2/3 (or 1 -> later 7/8) suggests a retained
            // block outside the called suit. A flush can still retain a floater,
            // so strengthen this only as those terminals become scarce.
            let terminal = match rank {
                1 | 2 if released_terminals[usize::from(discarded_suit)][1] => {
                    Some(discarded_suit * 9 + 8)
                }
                6 | 7 if released_terminals[usize::from(discarded_suit)][0] => {
                    Some(discarded_suit * 9)
                }
                _ => None,
            };
            let preceding_scarce_honor = index > 0
                && evidence.discards[index - 1] >= 27
                && !evidence.tsumogiri_flags[index - 1]
                && evidence.table_available[usize::from(evidence.discards[index - 1])] <= 1;
            if let Some(terminal) = terminal.filter(|_| preceding_scarce_honor) {
                let available = evidence.available[usize::from(terminal)];
                // Current public capacity does not establish the historical
                // capacity when the honor was discarded. This is weak evidence.
                let weight = if available >= 2 { 0.25 } else { 0.5 };
                order_evidence = order_evidence.max(weight);
            }
        }
    }
    // At most one extra event: repeated adjacent releases are correlated.
    // Coefficients are hypotheses awaiting a held-out benchmark/calibration.
    (legacy + order_evidence).min(5.0)
}
