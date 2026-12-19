# KET-1.2 plan

**Draft outline.** Refine into detailed steps (files, signatures, tests, gotchas) at the start of the package, after reading `spec.md` and the state of KET-1.1. Requirements and decisions are in `spec.md`. Test-first in every step.

- [ ] S1 (RED, core): Tests plus compiling stubs for `PlacedGate`, `StateVector::apply_controlled` and the new errors. Satisfies R1, R2, R4.
- [ ] S2 (GREEN, core): Control-mask kernel, `Circuit` stores `PlacedGate`, validation of distinct and in-range qubits in `push`. Satisfies R1, R2, R4.
- [ ] S3 (RED, Python): Tests plus stubs for `controls=` on every gate method and the wrappers; Qiskit comparison on 3 qubits. Satisfies R2, R3, R5.
- [ ] S4 (GREEN, Python): Bindings (`controls` conversion, wrappers). Satisfies R2, R3, R5.
- [ ] S5: Docs: `DEC-004`, close `BL-001`, README and `LAYERS.md`.
