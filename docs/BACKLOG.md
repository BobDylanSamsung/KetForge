# Backlog

Deferred work, grouped by the milestone that triggers it. Every entry needs an ID, a trigger and a one-line description. Decided questions go in `DECISIONS.md`.

## Unscheduled

- **BL-004: Multi-target unitaries.** Trigger: first need for a non-controlled two-qubit gate. `apply(&gate, targets: &[usize])` with a 2^k x 2^k matrix. Needs a dynamically sized `Gate` matrix (the const-generic `UnitaryMatrix<N>` fixes the size at compile time), a gather/scatter kernel with the single-target stride loop kept as a fast path, and `DuplicateTarget` and matrix-size errors. Not in the architecture.
- **BL-006: `StateVector` equality, hashing and pickling.** Trigger: first need to compare, key or ship states between processes, for example parallel work in Milestone 5. Python `StateVector` has no `__eq__`, `__hash__` or pickle support; decide a tolerance policy for equality first.
