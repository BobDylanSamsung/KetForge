# KET-1.2: Controls

Ticket: `KET-1.2` (local ID). Work package 1.2 of Milestone 1. **Draft**: written before KET-1.1 is implemented; refine at the start of the package. Resolves `BL-001`. Roadmap: `.plans/KET-1.1-named-gates/spec.md`.

## Goal

Zero or more controls on any single-qubit gate, with CNOT, CZ, controlled-phase and Toffoli (multi-controlled) built on them, from the core through to Python.

## Non-goals

- Multi-target unitaries such as a native SWAP matrix (`BL-004`); SWAP is three CNOTs and arrives in KET-1.3.
- Control on a non-computational basis (negative controls); add to the backlog if needed.
- Performance tuning of the control loop (Milestone 5).

## Requirements (draft)

- R1: Any gate method shall accept zero or more controls; the gate is applied to the target only on basis states where every control bit is 1.
- R2: When a control or target is out of range, or any two of the control and target qubits coincide, then the circuit shall reject the call on that line and leave the circuit unchanged (`ARCHITECTURE.md` section 6: qubits distinct).
- R3: Results shall match Qiskit `Statevector` within 1e-12 for CNOT, CZ, controlled-phase and Toffoli on every control/target arrangement of 3 qubits, including controls above and below the target.
- R4: With no controls, behaviour shall be identical to KET-1.1.
- R5: `_ketforge.pyi` shall match the exposed API; `just check` shall pass.

## Decisions

- D1 (from KET-1.1 D6): Chose a `controls=` keyword on every Python gate method, with common controlled gates (`cx`, `cz`, `ccx`, ...) as thin wrappers over it, over named methods alone, which grow with every gate and control count.
- D2: Chose one kernel with a control mask (apply to a pair only when `index & mask == mask`; uncontrolled is mask 0) over a specialised second loop. Milestone 5 can optimise with measurements.
- D3: Chose a named `PlacedGate { gate, target, controls }` stored by `Circuit` over the tuple `(Gate, usize)`, per `ARCHITECTURE.md` 4.3. `StateVector::apply(&gate, target)` keeps its signature and gains `apply_controlled(&gate, target, &controls)`.
- Record the outcome as `DEC-004` and close `BL-001`.

## Open questions

- Exact error variants (a `DuplicateQubit` or similar) and their Python mapping: likely `ValueError`.
- Which wrappers to ship (`cx`, `cz`, `ccx`, `cp`?) and their argument order; Qiskit order is control first, then target.
- How Python passes controls (`Sequence[int]`) and how negative control indices are handled (same rule as targets: out of range).
- Whether `controls` is stored sorted, and whether duplicate controls are an error or ignored (lean: error).
