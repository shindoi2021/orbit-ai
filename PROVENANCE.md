# Policy provenance

This four-player snapshot uses ordinary public play and the acting player's own hand. During evaluation it generates hypothetical continuations locally. It has no runtime dependency on Mortal. Historical policy distillation experiments were rejected for this decision path. Evaluation and calibration involved games against Mortal, and differences in decisions informed hand-designed hypotheses.

| Component | Evidence and limitations |
| --- | --- |
| Decision policy | Explicit strategy, shape search, terminal utility and risk comparisons. The production selector does not query teacher actions or Q values. |
| Opponent tenpai | Ordered discards and public response rules in src/river_read.rs adjust empirical prior odds. Handwritten rules were refined using retrospective match statistics. The fitted H116 estimator is excluded. |
| Empirical priors | Turn and meld tenpai frequencies, completion rates, calls and wait estimates use historical simulation statistics. Exact source manifests for all historical constants have not been recovered. |
| Bundled binary data | Five deterministic shanten lookup tables from RiichiEnv/Nyanten. See THIRD_PARTY_NOTICES.md for hashes and licenses. |
| Examples | Handwritten synthetic hands only. No private comparison positions or replay corpus included. |

These figures describe historical development records. This package does not reproduce model fitting or provide evidence of playing strength against humans. Redistribution of the historical inputs is outside its scope.
