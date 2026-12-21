# KET-1.3: Custom gates, entanglement examples and randomised checks

Ticket: `KET-1.3` (local ID). Work package 1.3 of Milestone 1. Roadmap: `.plans/KET-1.1-named-gates/spec.md`.

**Status:** Refined after KET-1.2; decisions agreed before S1.

## Goal

Let Python supply a custom 2x2 unitary (validated), then demonstrate and verify the whole of Milestone 1 with SWAP, Bell and GHZ examples and randomised small-circuit comparisons against Qiskit.

## Non-goals

- Multi-target unitaries (`BL-004`); SWAP is three CNOTs.
- A NumPy Kronecker-product reference (dropped from Milestone 1, `DEC-003`); Qiskit is the oracle.
- Initial states and sampling (Milestone 2).

## Requirements

- R1: `Circuit.add_gate(matrix, target, *, controls=None)` shall accept array-like input NumPy can convert to `complex128`, and append that 2x2 gate. A wrong shape or dimensionality, conversion failure, non-finite entry or non-unitary matrix (tolerance `1e-8`, `ARCHITECTURE.md` 4.6) shall raise `ValueError` on that call and leave the circuit unchanged. Input is never rescaled. Invalid target or control qubits follow KET-1.2 mapping.
- R2: SWAP shall be available as a core `Circuit` method and a Python `Circuit` method, built from three CNOTs; Bell and GHZ shall be runnable examples.
- R3: Seeded random circuits of 1 to 4 qubits mixing named, parametrised, custom and controlled gates shall match Qiskit `Statevector` within 1e-12. At least 12 fixed circuits cover three seeds for each qubit count.
- R4: Bell and GHZ examples shall print the expected amplitudes with qubit 0 as the least-significant bit; README call path covers the new API.
- R5: `python/ketforge/_ketforge.pyi` shall match the exposed API; `just check` shall pass.

## Decisions

- D1: Reuse the validating `Gate::new` from KET-1.1 (`DEC-003`); bindings only convert the array and map errors; they contain no maths.
- D2: Accept any array-like NumPy can convert to `complex128` (lists, real arrays, `complex64` or `complex128` ndarrays), copy four entries into `[[Complex64; 2]; 2]`, and never rescale. Wrong shape, wrong dimensionality and conversion errors raise `ValueError` and leave the circuit unchanged. `conversion errors` includes NumPy extraction `TypeError` for non-2D input; map it to `ValueError` through an extraction helper taking `&Bound<PyAny>`.
- D3: Rename core `Circuit::apply(GateOperation)` to `Circuit::add_gate(GateOperation)`. Python custom matrix method is `Circuit.add_gate(matrix, target, *, controls=None)`, implemented in bindings over `Gate::new`, `GateOperation::new`/`controlled`, and core `add_gate`; there is no separate core matrix-taking method. Named gate methods and wrappers keep their names and signatures.
- D4: Add core `Circuit::swap(target1, target2) -> Result<(), Error>` composed of `cx(target1, target2)`, `cx(target2, target1)`, `cx(target1, target2)`; bind `Circuit.swap(target1, target2) -> Circuit` returning `self`. No new gate matrix or kernel.
- D5: Keep PyO3 on one `#[pymethods] impl Circuit` block inside `circuit_methods!`; add `add_gate` and `swap` alongside the existing wrappers there. Do not enable PyO3 `multiple-pymethods`.
- D6: Randomised tests live in `tests/test_random_circuits.py`, use stdlib `random.Random` with fixed seeds, 12 circuits (three per qubit count 1 to 4), five operations per circuit covering named, parametrised, custom and, when qubit count allows, controlled gates generated through `controls=`. The controlled gate methods `cx`, `cz`, `cp` and `ccx` are equivalent to controlled single-qubit gates, are already covered by `tests/test_controls.py`, and are not a separate generator category. Custom matrices use a deterministic closed-form SU(2) parameterisation. The Qiskit reference uses the same matrices through `UnitaryGate` and `.control(k, annotated=False)` to avoid Qiskit's deprecation warning.
- D7: Record this package's outcomes as `DEC-007`; no backlog entry is closed (`BL-004` remains unscheduled).
- D8: `Circuit.statevector()` is a method on the Python `Circuit`, replacing the module-level `statevector(circuit)` function; future execution methods such as `sample` follow the same pattern. Recorded as `DEC-006`.

## Design

**Custom matrix binding.** `extract_2x2(matrix: &Bound<PyAny>)` in `ketforge-py` extracts `PyArrayLike2<Complex64, AllowTypeChange>`, maps extraction errors to `ValueError`, checks shape `(2, 2)`, and copies entries into `[[Complex64; 2]; 2]`. `Circuit.add_gate` calls `Gate::new` for finite/unitary validation, converts target and controls with `target_index` and `control_indices`, builds `GateOperation::new` when controls are empty or `GateOperation::controlled` otherwise, calls core `Circuit::add_gate`, and returns `PyRefMut<Self>`. Existing `to_py_err` maps `QubitOutOfRange` to `IndexError`, and `DuplicateQubit`, `NonFiniteValue`, `NotUnitary` and matrix conversion errors to `ValueError`.

**Core rename.** `Circuit::add_gate(&mut self, operation: GateOperation) -> Result<(), Error>` keeps the KET-1.2 behavior: validate operation against circuit size, append to `ops`, return `Result`. All core gate methods, wrappers, bindings, tests and live docs use `add_gate` instead of `apply`. `GateOperation::apply(&mut StateVector)` remains the execution method. `DEC-006` records the rename and supersedes the name in `DEC-005`.

**SWAP.** `Circuit::swap` calls `cx` three times. First CNOT validates both qubits; if it fails, circuit unchanged. Later calls use same valid qubits. `swap(a, a)` fails with `DuplicateQubit`; out-of-range or negative Python qubits map to `IndexError` through existing conversion.

**Python boundary.** New methods live in the existing single `#[pymethods]` block generated by `circuit_methods!`, next to wrappers `cx`, `cz`, `cp`, `ccx`. `statevector()` is already a method there (`DEC-006`); the module-level function is removed. `_ketforge.pyi` adds `add_gate(matrix: npt.ArrayLike, target: int, *, controls: Sequence[int] | None = None) -> Circuit` and `swap(target1: int, target2: int) -> Circuit`, and declares `statevector(self) -> npt.NDArray[np.complex128]`.

**Randomised checks.** Test-only generator builds matching KetForge and Qiskit circuits for fixed `(n_qubits, seed)` cases. Palette: fixed named gates `h/x/y/z/s/t`, parametrised `phase/rx/ry/rz` with random angles, custom 2x2 unitaries from deterministic SU(2) angles, and controlled gates through `controls=`. Compare complex amplitudes directly with `atol=1e-12`; no global phase adjustment.

**Examples.** `examples/bell.py` builds `Circuit(2).h(0).cx(0, 1)`; `examples/ghz.py` builds `Circuit(3).h(0).cx(0, 1).cx(1, 2)`. Each prints nonzero amplitudes with qubit 0 rightmost, matching `examples/hadamard.py`.

## Open questions / risks

None open. Qiskit `.control(k)` on some standard gates warns about `annotated=None`; tests must pass `annotated=False` or use dedicated classes. Numpy extraction errors must be mapped to `ValueError` through the helper to satisfy R1.
