# Log

## 2026-12-19
- Deviation: replaced D4/D5 (bare `Vec` state, `Gate::apply(&mut [Complex64])`) with an owning `StateVector` and `StateVector::apply(&mut self, &Gate)`. Spec updated (D4, D5, R7). Reason: invariants enforced by construction; clearer subject; matches `ARCHITECTURE.md` diagram.
- Tests moved to `rstest` with a shared `rstest_reuse` template; redundant tests dropped (12 -> 9 functions, plus 2 for `from_amplitudes`).
- `Error` marked `#[non_exhaustive]` so later milestones can add variants without breaking callers.

- Deviation: `Gate` is matrix-only; the target moved to `StateVector::apply(&gate, target)` (D1, R3-R5, design block updated; tests and `ARCHITECTURE.md` §4.3, `LAYERS.md` updated). Reason: a gate is independent of the qubit it acts on; controls and a placed-gate type come in Milestone 1.

- Resolved the follow-ups: added a `StateVector` section to `ARCHITECTURE.md` §4.3; the dependency check uses `cargo tree -e normal` so dev-dependencies are excluded; added a 10-qubit norm-preservation test.
