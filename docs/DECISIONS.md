# Decisions

Decisions that outlive a work package. Add entries; do not edit old ones, supersede them. Deferred work goes in `BACKLOG.md`.

## DEC-001: Matrix-only `Gate` (2026-12-19, KET-0.2)

`Gate` holds only the 2x2 matrix; `StateVector::apply(&gate, target)` takes the target. This departs from the architecture's `Gate { matrix, target, controls }` because a gate is independent of the qubit it acts on. Multi-qubit gates are controlled single-qubit gates, so the kernel stays 2x2.

See `BL-001` (controls) and `BL-004` (multi-target unitaries).
