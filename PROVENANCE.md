# Policy provenance

This four-player snapshot uses ordinary public play and the acting player's own hand. During evaluation it generates hypothetical continuations locally. It has no runtime dependency on Mortal. Historical policy distillation experiments were rejected for this decision path. Evaluation and calibration involved games against Mortal, and differences in decisions informed hand-designed hypotheses.

| Component | Evidence and limitations |
| --- | --- |
| Decision policy | Explicit strategy, shape search, terminal utility and risk comparisons. The production selector does not query teacher actions or Q values. |
| Opponent tenpai | Ordered discards and public response rules in src/river_read.rs adjust empirical prior odds. Handwritten rules were refined using retrospective match statistics. The fitted H116 estimator is excluded. |
| Empirical priors | Version 0.1.2 uses the Orbit-only estimates in [self_play.rs](src/self_play.rs) for tenpai, discard availability, hand endings, wait types and transfers. See the sample definition below. |
| Bundled binary data | Five deterministic shanten lookup tables from RiichiEnv/Nyanten. See THIRD_PARTY_NOTICES.md for hashes and licenses. |
| Examples | The CLI demo uses a synthetic hand. The README illustrates two decisions from evaluation matches against Mortal using public table information and the acting player’s hand. Full match logs are excluded. |

These figures describe historical development records. This package does not reproduce model fitting or provide evidence of playing strength against humans. Redistribution of the historical inputs is outside its scope.

## Level 7 development

Comparisons with Miai C and Mortal informed the hand-written rules for Level 7. The empirical priors in `src/self_play.rs` remain unchanged. The engine runs locally without either opponent. Their model files, outputs and full match logs are excluded from the distribution. See the [evaluation summary](docs/LEVEL7.md#対戦による評価) for the tested opponents and limitations.

## Version 0.1.2 calibration

All four seats ran the frozen Orbit AI 0.1.1 Level 2 policy with default profiles. We used 2,048 simulated full matches (seeds 202612179000 through 202612181047), 24,527 hands and 1,268,382 discard windows. The next 128 seeds were held out. Each seat received only its own hand and public observations. The simulator recorded hidden information separately to label outcomes. No Mortal log, decision, weight or human game record entered the fit. The generating policy predates the recalibration and inherits historical design choices. Results can differ against opponents with other play styles.

The tenpai table uses four meld-count groups (0, 1, 2, 3+) and discard counts 1–5, 6–8, 9–11 and 12+. Other tables use counts 1–4, 5–8, 9–12 and 13+. Windows close on the next draw, call by the same seat, or hand end. Call inputs measure the frequency of discards per unseen copy. The ron table measures the chance of seeing a wait tile before the window closes, conditional on structural tenpai without own-discard furiten. The engine evaluates legality separately. The wait means use publicly live types and copies for riichi hands. Transfer means exclude table deposits and are rounded to 100 points. We pool sparse bins within the same row, using 32 observations for tenpai and opponent wins and 64 for ron opportunities. The shrinkage weights are design choices.

Training corpus fingerprint (SHA-256 of concatenated raw per-game SHA-256 digests in seed order): `b1c97efa87cf7f8cc89ee87a9d4edbfb1d6ca33aa081147c4787a90b31c0e0e9`. Only aggregate coefficients are distributed. The host simulator and private game logs are outside this library.
