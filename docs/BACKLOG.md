# Backlog

Deferred work, grouped by the milestone that triggers it. Every entry needs an ID, a trigger and a one-line description. Decided questions go in `DECISIONS.md`.

## Milestone 1

- **BL-001: Controls representation (KET-1.2).** Decide whether controls are an extra `apply` argument or a placed-gate type `{ gate, target, controls }` that circuits store. Keep `Op` for the enum in `ARCHITECTURE.md` §4.3.

## Milestone 2

- **BL-003: Qubit limit for `StateVector::from_amplitudes`.** `StateVector::zero` checks `MAX_QUBITS` before allocating; `from_amplitudes` does not. Decide whether to enforce the limit or document it.

## Unscheduled

- **BL-004: Multi-target unitaries.** Trigger: first need for a non-controlled two-qubit gate. `apply(&gate, targets: &[usize])` with a 2^k x 2^k matrix. Needs a dynamically sized `Gate` matrix (the const-generic `UnitaryMatrix<N>` fixes the size at compile time), a gather/scatter kernel with the single-target stride loop kept as a fast path, and `DuplicateTarget` and matrix-size errors. Not in the architecture.
