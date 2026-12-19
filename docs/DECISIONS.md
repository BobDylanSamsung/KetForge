# Decisions

Decisions that outlive a work package. Add entries; do not edit old ones, supersede them. Deferred work goes in `BACKLOG.md`.

## DEC-001: Matrix-only `Gate` (2026-12-19, KET-0.2)

`Gate` holds only the 2x2 matrix; `StateVector::apply(&gate, target)` takes the target. This departs from the architecture's `Gate { matrix, target, controls }` because a gate is independent of the qubit it acts on. Multi-qubit gates are controlled single-qubit gates, so the kernel stays 2x2.

See `BL-001` (controls) and `BL-004` (multi-target unitaries).

## DEC-002: `Circuit` lives in the core; Python error mapping (2026-12-20, KET-0.3)

The circuit representation and its validation are in `ketforge-core`; the PyO3 `Circuit` only wraps it, so the bindings contain no checks or maths. Core errors map to Python exceptions through one function in `ketforge-py`: an out-of-range qubit is `IndexError`, everything else `ValueError`; a dedicated exception hierarchy waits until errors multiply. Circuit ops are stored privately as `(Gate, target)`; `BL-001` may change that form.

