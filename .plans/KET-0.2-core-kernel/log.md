# Log

## 2026-12-19
- Deviation: replaced D4/D5 (bare `Vec` state, `Gate::apply(&mut [Complex64])`) with an owning `StateVector` and `StateVector::apply(&mut self, &Gate)`. Spec updated (D4, D5, R7). Reason: invariants enforced by construction; clearer subject; matches `ARCHITECTURE.md` diagram.
- Tests moved to `rstest` with a shared `rstest_reuse` template; redundant tests dropped (12 -> 9 functions, plus 2 for `from_amplitudes`).
- `Error` marked `#[non_exhaustive]` so later milestones can add variants without breaking callers.

## Open follow-ups for KET-0.2 (not decided; revisit at the trigger)
Milestone 1 and 2 items are in `docs/NOTES.md`.
- **`StateVector` in `ARCHITECTURE.md`** (trigger: after S2). The architecture diagram names `StateVector` but section 4.3 only describes `Gate`. Decide wording for a short `StateVector` section.
- **Dependency check command** (trigger: S2). `cargo tree -p ketforge-core` includes dev-dependencies; decide whether the check should use `-e normal`.
- **Large-n kernel test** (trigger: S2 review, or M5). Tests stop at 4 qubits, so a bug that only shows at larger n would pass. Decide whether to add a cheap norm-preservation test at around 10 qubits.
