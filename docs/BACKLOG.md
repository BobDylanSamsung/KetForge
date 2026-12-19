# Backlog

Deferred work, grouped by the milestone that triggers it. Every entry needs an ID, a trigger and a one-line description. Decided questions go in `DECISIONS.md`.

## Milestone 1

- **BL-001: Controls representation.** Decide whether controls are an extra `apply` argument or a placed-gate type `{ gate, target, controls }` that circuits store. Keep `Op` for the enum in `ARCHITECTURE.md` §4.3.
- **BL-002: Gate validation API.** The architecture says invalid gates are rejected when added, so `Gate::new` may need to return `Result`, which breaks callers. Decide whether `new` validates or a separate `try_new` does.

## Milestone 2

- **BL-003: Qubit limit for `StateVector::from_amplitudes`.** `StateVector::zero` checks `MAX_QUBITS` before allocating; `from_amplitudes` does not. Decide whether to enforce the limit or document it.

## Unscheduled

- **BL-004: Multi-target unitaries.** Trigger: first need for a non-controlled two-qubit gate. `apply(&gate, targets: &[usize])` with a 2^k x 2^k matrix. Needs a dynamically sized `Gate` matrix, a gather/scatter kernel with the single-target stride loop kept as a fast path, and `DuplicateTarget` and matrix-size errors. Not in the architecture.
