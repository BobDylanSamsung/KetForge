# KET-1.3 plan

**Draft outline.** Refine into detailed steps (files, signatures, tests, gotchas) at the start of the package. Requirements and decisions are in `spec.md`. Test-first in every step.

- [ ] S1 (RED, Python): Tests plus stubs for `Circuit.unitary` (valid, wrong shape, non-finite, non-unitary, controlled). Satisfies R1, R5.
- [ ] S2 (GREEN, Python): Array conversion and error mapping over the core `Gate::new`. Satisfies R1, R5.
- [ ] S3 (RED+GREEN): SWAP from three CNOTs, with core or Python tests as decided. Satisfies R2.
- [ ] S4: Randomised comparison against Qiskit. Satisfies R3.
- [ ] S5: `examples/` Bell and GHZ, README and `LAYERS.md` updates. Satisfies R4.
