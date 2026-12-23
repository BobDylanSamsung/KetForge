# KET-3.0 log

## 2026-12-23: S1 deviates from spec D1

- `Gate` stores `matrix` and `kind` rather than computing the matrix from `Gate(GateKind)`. Every constructor sets both; the fields are crate-private.
- `==` is by exact matrix, not structural: `s() == phase(π/2)`. Tolerant comparison is the explicit `UnitaryMatrix::approx_eq` / `Gate::approx_eq`, because a tolerant `PartialEq` is not transitive.
- `Gate::new` recognises H, X, Y, Z, S and T within `INPUT_TOLERANCE` and reports that kind; the stored matrix is the one supplied, so execution is unchanged. `phase(π/2)` and `phase(π/4)` report `S` and `T`.
- Rust `Gate::kind()` and Python `Operation.name` stay as distinct names.
- Plan S1 test bullets for equality and the `Custom` constructor case are superseded by `tests/gates.rs` and `tests/operations.rs`; spec D1 and the S1 gotcha on `gate_new_accepts_unitary_matrices` need rewording.
