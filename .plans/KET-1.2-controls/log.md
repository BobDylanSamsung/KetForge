# KET-1.2 log

## 2026-12-20

- Naming and API changes during S1 review: `PlacedGate` became `GateOperation`; `Circuit::push` became `Circuit::add_gate`; private `place`/`append` helpers removed; `GateOperation::new` is uncontrolled with no empty-slice argument, `GateOperation::controlled` takes controls.
- Deviation (S2): `StateVector::apply` was deleted as dead production code; kernel tests moved to `GateOperation::new(...).apply(&mut state)`. `StateVector::apply_masked` stays crate-private. Recorded in D2.
- Tests added after review: controlled Ry matrix orientation, non-adjacent duplicate and validation-order cases, and custom mixed-circuit Qiskit comparisons requested during S4.
- Closeout: S1 to S5 complete; `just check` passes with 126 pytest cases; `DEC-005` recorded, `BL-001` closed; no follow-ups.
