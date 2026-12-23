# KET-3.0 log

## 2026-12-23: S1 deviates from spec D1

- `Gate` stores `matrix` and `kind` rather than computing the matrix from `Gate(GateKind)`. Every constructor sets both; the fields are crate-private.
- `==` is by exact matrix, not structural: `s() == phase(π/2)`. Tolerant comparison is the explicit `UnitaryMatrix::approx_eq` / `Gate::approx_eq`, because a tolerant `PartialEq` is not transitive.
- `Gate::new` recognises H, X, Y, Z, S and T within `INPUT_TOLERANCE` and reports that kind; the stored matrix is the one supplied, so execution is unchanged. `phase(π/2)` and `phase(π/4)` report `S` and `T`.
- Rust `Gate::kind()` and Python `Operation.name` stay as distinct names.
- Plan S1 test bullets for equality and the `Custom` constructor case are superseded by `tests/gates.rs` and `tests/operations.rs`; spec D1 and the S1 gotcha on `gate_new_accepts_unitary_matrices` need rewording.

## 2026-12-23: S2 deviations

- `draw.layout(circuit)` returns a `Layout(columns, legend)` dataclass, not `list[list[Cell]]`, so custom-gate labels carry their matrices to every renderer.
- There is no public `draw` function. `ketforge.Circuit` is a Python subclass of the native class whose `__str__` calls `draw.render`, so the native module never imports Python code (spec D4, `DEC-010` D4).
- Custom gates are labelled `U1`, `U2` … with a legend (spec R2); `format_complex` and `matrix_text` moved from S3 to S2.
- Follow-ups: `BL-013` (named custom gates), `BL-014` (`explain` and `plot` as methods).
