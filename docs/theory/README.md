# Theory track

Original formal results about the categorical imperative. They go beyond the surveys in [`../research/`](../research/), which are inputs to be evaluated, not authorities.

Rules for this directory:
- Every claim is labelled with its status: `proof` (on paper), `lab` (checked by the untrusted prototype `crates/lab`), or `kernel` (machine-checked, from M6 on). Nothing is "established" until it is `kernel`.
- Generated tables (`*-results.md`) are written by `cargo run -q -p canon-lab --bin report` (T1) and `--bin report_t2` (T2). CI fails if they are stale.
- Premises are typed per [ADR 0009](../decisions/0009-premise-justification.md). There is no "intuitive" category.

| Doc | Topic |
|---|---|
| [T1-characterizing-the-ci.md](T1-characterizing-the-ci.md) | An axiomatic characterization of the universalizability test: which premises do the work, independence, the tension with imperfect duties, the reciprocity thesis |
| [T1-results.md](T1-results.md) | Generated lab output for T1 |
| [T2-tailoring.md](T2-tailoring.md) | Tailoring: Exhaustion + the bridge + redescription invariance is impossible; the canonical-description repair is unique, and its cost |
| [T2-results.md](T2-results.md) | Generated lab output for T2 |
| [T6-axiomatic-landscape.md](T6-axiomatic-landscape.md) | Exploratory SAT search over all principles; findings and why the track is parked |
