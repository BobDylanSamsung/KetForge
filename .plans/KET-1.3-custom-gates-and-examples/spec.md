# KET-1.3: Custom gates, entanglement examples and randomised checks

Ticket: `KET-1.3` (local ID). Work package 1.3 of Milestone 1. **Draft**: refine at the start of the package, after KET-1.1 and KET-1.2. Roadmap: `.plans/KET-1.1-named-gates/spec.md`.

## Goal

Let Python supply a custom 2x2 unitary (validated), then demonstrate and verify the whole of Milestone 1 with SWAP, Bell and GHZ examples and randomised small-circuit comparisons against Qiskit.

## Non-goals

- Multi-target unitaries (`BL-004`).
- A NumPy Kronecker-product reference (dropped from Milestone 1, `DEC-003`); Qiskit is the oracle.
- Initial states and sampling (Milestone 2).

## Requirements (draft)

- R1: `Circuit.unitary(matrix, target, controls=...)` shall accept a 2x2 complex array and append that gate; a wrong shape, non-finite entries or a non-unitary matrix (tolerance 1e-8, `ARCHITECTURE.md` 4.6) shall raise `ValueError` on that call and leave the circuit unchanged. Input is never rescaled.
- R2: SWAP shall be available as a circuit method built from three CNOTs, and Bell and GHZ shall be runnable examples.
- R3: Randomised small circuits (seeded, mixed named, parametrised, custom and controlled gates, 1 to 4 qubits) shall match Qiskit within 1e-12.
- R4: Bell and GHZ examples shall print the expected amplitudes with qubit 0 as the least-significant bit; README call path covers the new API.
- R5: `_ketforge.pyi` shall match the exposed API; `just check` shall pass.

## Decisions

- D1: Reuse the validating `Gate::new` from KET-1.1 (`DEC-003`); the bindings only convert the array and map errors, they contain no maths.
- D2: Custom gates take `controls=` like every other gate (KET-1.2 D1).

## Open questions

- Array conversion: accept any object `numpy` can view as `complex128` (copy on a wrong dtype) or require `complex128` exactly.
- Exception for a wrong shape: `ValueError` (lean) vs `TypeError`.
- Where the random-circuit generator lives (a test helper) and how many circuits and seeds keep the suite fast, given Qiskit's cost.
- Whether SWAP is a `Circuit` method or only an example helper.
- Whether non-unitary and non-finite are one error or two on the Python side (both `ValueError`).
