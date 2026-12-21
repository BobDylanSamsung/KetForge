# KET-1.3 plan

Requirements and decisions are in `spec.md`. Test-first in every step: write tests and compiling stubs, show them failing, get review, then implement. Do not edit tests to pass.

- [x] S0 (GREEN, Python + docs): Make `statevector` a `Circuit` method and remove the module-level function. Satisfies R4, R5 (API).
  - **Status:** done; `DEC-006` recorded.
  - **Files:** `crates/ketforge-py/src/lib.rs` moves `statevector` into the `circuit_methods!` `#[pymethods]` block; `python/ketforge/_ketforge.pyi`, `__init__.py`, examples, tests, README, `ARCHITECTURE.md`, `LAYERS.md`, `IMPLEMENTATION_PLAN.md` and `DECISIONS.md` updated.
  - **Tests:** existing 126 Python cases pass with `circuit.statevector()`; `examples/hadamard.py` runs.

- [x] S1 (RED, Python): Tests plus stubs for `Circuit.add_gate` and `_ketforge.pyi`. Satisfies R1, R5.
  - **Status:** done; committed as `ket-1.3 test(python): add failing tests and stub for add_gate`.
  - **Files:**
    - `crates/ketforge-py/src/lib.rs`: add `add_gate` pymethod stub inside the existing `circuit_methods!` `#[pymethods]` block, signature `#[pyo3(signature = (matrix, target, *, controls = None))]`, accepting `matrix: &Bound<'py, PyAny>`, `target: isize`, `controls: Option<Vec<isize>>`, returning `PyResult<PyRefMut<'py, Self>>`; body `todo!()` after touching arguments.
    - `python/ketforge/_ketforge.pyi`: import `ArrayLike` via `numpy.typing`; add `def add_gate(self, matrix: npt.ArrayLike, target: int, *, controls: Sequence[int] | None = None) -> Circuit: ...`.
    - `tests/test_custom_gate.py` (new): valid matrix, array-like conversion, shape/conversion errors, non-finite, non-unitary, control and chaining cases.
  - **Tests:**
    - `test_add_gate_matches_qiskit`: parameterised over a complex unitary (real rotation-like matrix and non-symmetric matrix) on target qubits of 2 qubits after Hadamards, with and without one control; Qiskit reference uses `UnitaryGate(matrix)` and `.control(1, annotated=False)`, qargs `[control, target]`. Compares within 1e-12.
    - `test_add_gate_accepts_array_like_and_casts_to_complex128`: parameterised `[[0, -1], [1, 0]]` (nested list of ints), `np.array(..., dtype=np.complex64)` and `np.array(..., dtype=np.complex128)`; all produce same state as `Circuit.x(0)` or Qiskit. Catches conversion and copy path.
    - `test_add_gate_rejects_bad_shape_or_conversion`: parameterised 1D `[0, 1]`, 2D `(1, 4)`, 2D `(3, 3)`, 3D array, and non-numeric list; expects `ValueError` matching `2x2`/matrix message and leaves circuit state unchanged. Catches numpy extraction `TypeError` leaking.
    - `test_add_gate_rejects_non_finite_or_non_unitary_matrix`: one matrix with NaN entry, one non-unitary matrix; expects `ValueError` matching `finite` / `unitary` and unchanged circuit. One case per `Gate::new` branch; no duplicate tolerance tests.
    - `test_add_gate_validates_target_and_controls`: negative/out-of-range target or control raises `IndexError`; target equal control or duplicate controls raises `ValueError`; circuit unchanged. Catches missing reuse of `target_index`/`control_indices`.
    - `test_add_gate_returns_same_circuit_for_chaining`: `circuit.add_gate(matrix, 0) is circuit`.
  - **Gotchas:** stub accepts arbitrary `PyAny` so tests compile; existing tests must remain green. `PyArrayLike2` is only added in S2. Test matrices must be exactly unitary; check tolerance `1e-8`.
  - **Done when:** tests are reviewed, `just python` builds with new tests failing, ruff and mypy clean.

- [x] S2 (GREEN, Python + core rename): Rename core `Circuit::apply` to `add_gate`, implement `add_gate` binding and array extraction. Satisfies R1, R5.
  - **Status:** done; `just check` passes (151 pytest cases); pyo3 `num-complex` feature enabled in `ketforge-py` for `PyArrayLike2<Complex64>` extraction.
  - **Files:**
    - `crates/ketforge-core/src/circuit.rs`: rename `pub fn apply(&mut self, operation: GateOperation)` to `pub fn add_gate`; update all internal calls. Update doc comment to add an operation for later execution.
    - `crates/ketforge-core/tests/controls.rs`: update `circuit.apply(` to `circuit.add_gate(`; rename `circuit_apply_rejects...` to `circuit_add_gate_rejects...` where present.
    - `crates/ketforge-py/src/lib.rs`: import `AllowTypeChange, PyArrayLike2` and `PyValueError`; add helper `extract_2x2(matrix: &Bound<PyAny>) -> PyResult<[[Complex64; 2]; 2]>` extracting `PyArrayLike2<Complex64, AllowTypeChange>`, mapping extraction errors and shape != `(2, 2)` to `PyValueError` with message `"gate matrix must be a 2x2 complex array"`, copying entries. Replace controlled-branch `slf.inner.apply` with `slf.inner.add_gate`. Implement `add_gate`: extract matrix, `Gate::new`, convert target/controls, build `GateOperation::new` or `controlled`, call `slf.inner.add_gate`, return `slf`.
    - `python/ketforge/_ketforge.pyi`: verify `add_gate` signature from S1.
  - **Gotchas:** matrix extraction and `Gate::new` errors must map through `to_py_err`/`PyValueError`; conversion errors before qubit validation is acceptable. No array math in bindings; just copy four entries. `Gate::new` handles finite-before-unitary order. `PyArrayLike2` `DimensionalityError` is `TypeError` and must be mapped to `ValueError` by the helper.
  - **Done when:** `just check` passes and `tests/test_custom_gate.py` passes.

- [x] S3 (RED, core): Tests plus stub for `Circuit::swap`. Satisfies R2.
  - **Status:** done; `swap.rs` covers basis, asymmetric superposition and invalid placement.
  - **Files:**
    - `crates/ketforge-core/src/circuit.rs`: add `pub fn swap(&mut self, _target1: usize, _target2: usize) -> Result<(), Error>` stub (`todo!()`).
    - `crates/ketforge-core/tests/swap.rs` (new): basis, superposition, invalid placement tests.
  - **Tests:**
    - `swap_moves_a_basis_state_between_qubits`: `Circuit(2)` with `x(0)` gives basis index 1; `swap(0, 1)` gives basis index 2. Catches argument order and qubit-index mapping.
    - `swap_exchanges_asymmetric_superposition_amplitudes`: `Circuit(2)` with `h(0)`, `x(1)`, `phase(0, ANGLE)`; swap maps amplitudes at indices 2 and 3 to expected values at 1 and 3 with phase preserved on `|11>`. Uses `common::assert_amplitudes`; catches swapping values without preserving amplitudes.
    - `swap_rejects_out_of_range_or_duplicate_qubits_and_leaves_circuit_unchanged`: rstest cases `(0, 2)` -> `QubitOutOfRange { qubit: 2, n_qubits: 2 }`, `(0, 0)` -> `DuplicateQubit { qubit: 0 }`, on a circuit with `h(0)`; exact error and unchanged state.
  - **Gotchas:** tests compile against stub; existing suite green in RED.
  - **Done when:** tests reviewed and `cargo test -p ketforge-core` compiles with new `swap` tests failing and existing tests passing.

- [x] S4 (GREEN, core + Python): Implement core `Circuit::swap`, PyO3 `swap`, pyi and Python Qiskit tests. Satisfies R2, R5.
  - **Status:** done; `just check` passes.
  - **Files:**
    - `crates/ketforge-core/src/circuit.rs`: implement `swap` as `self.cx(target1, target2)?; self.cx(target2, target1)?; self.cx(target1, target2)`.
    - `crates/ketforge-py/src/lib.rs`: add `swap` pymethod in same `#[pymethods]` block: `target1: isize, target2: isize`, calls `slf.inner.swap(target_index(target1), target_index(target2))`, returns `PyRefMut<Self>`.
    - `python/ketforge/_ketforge.pyi`: add `def swap(self, target1: int, target2: int) -> Circuit: ...`.
    - `tests/test_swap.py` (new): Qiskit comparison, errors, chaining.
  - **Tests:**
    - `test_swap_matches_qiskit_for_every_pair_of_three_qubits`: parameterised `(0, 1)`, `(0, 2)`, `(1, 2)` from 3-qubit Hadamard state; Qiskit `reference.swap(target1, target2)`; compares within 1e-12. Catches bit-order and pair wiring.
    - `test_swap_rejects_invalid_qubits`: negative/out-of-range target raises `IndexError`; `swap(0, 0)` raises `ValueError` matching `appears more than once`; circuit unchanged maybe core covers; binding mapping only, one case per exception.
    - `test_swap_returns_same_circuit_for_chaining`: `circuit.swap(0, 1) is circuit`.
  - **Gotchas:** `swap` composes existing `cx`; first `cx` failure leaves circuit unchanged; no new gate kernel. Binding uses existing `target_index`.
  - **Done when:** `just check` passes.

- [x] S5: Randomised Qiskit comparison suite. Satisfies R3.
  - **Status:** done; 12 cases match Qiskit; `unitary_2x2` helper shared via `tests/common.py`; wrapper category removed, controlled gates generated through `controls=`.
  - **Files:**
    - `tests/test_random_circuits.py` (new): generator, builders, parameterised test.
  - **Design:**
    - 12 parameter cases: `(n_qubits, seed)` for `n_qubits` in `1..4`, three fixed seeds per n (e.g. `10 * n + i` for `i` in `0..2`), readable pytest IDs.
    - Each circuit has five operations chosen with `random.Random(seed)`, guaranteeing at least one fixed named gate, one parametrised gate, one custom matrix gate; for `n_qubits > 1`, two controlled gates (random family, through `controls=`). Shuffle order with same RNG.
    - Controls chosen from other qubits, one or two, distinct; for `n=1` none. Targets and controls valid.
    - Custom matrix: deterministic SU(2) from three random angles, e.g. `[[cos(theta/2), -exp(i*lambda)*sin(theta/2)], [exp(i*phi)*sin(theta/2), exp(i*(phi+lambda))*cos(theta/2)]]`; pass same `np.complex128` matrix to KetForge `add_gate` and Qiskit `UnitaryGate`.
    - Qiskit mapping: fixed/parametrised gates via library objects and `.control(k, annotated=False)` when controlled; custom via `UnitaryGate`; qargs `[...controls, target]`.
    - Compare `circuit.statevector()` to `Statevector(reference).data` with `np.testing.assert_allclose(..., atol=1e-12)`.
  - **Gotchas:** same RNG draws for both libraries or construct once as `(name, args, matrix)` specs before building circuits; avoid Qiskit deprecation warnings with `annotated=False`; no global phase adjustment; keep test runtime low.
  - **Done when:** `just check` passes and random suite covers all four qubit counts.

- [x] S6: Examples and docs. Satisfies R4, R5.
  - **Status:** done; both examples run with expected amplitudes; `DEC-007` recorded.
  - **Files:**
    - `examples/bell.py`: `Circuit(2)`, `h(0)`, `cx(0, 1)`, print nonzero amplitudes with qubit 0 rightmost. Expected `|00>` and `|11>` amplitudes `1/sqrt(2)` (little-endian labels).
    - `examples/ghz.py`: `Circuit(3)`, `h(0)`, `cx(0, 1)`, `cx(1, 2)`, same output style; expected `|000>` and `|111>` amplitudes `1/sqrt(2)`.
    - `README.md`: add example run commands, `add_gate` and `swap` API, custom gate validation errors, update current capabilities.
    - `docs/LAYERS.md`: current support includes custom matrices, SWAP and Bell/GHZ examples; layer notes for `add_gate`, SWAP.
    - `docs/ARCHITECTURE.md`: rename `Circuit::apply` to `Circuit::add_gate`; mention custom matrix validation via `Gate::new` and SWAP composed from three CNOTs.
    - `docs/DECISIONS.md`: append `DEC-007` recording D1 to D6, including `Circuit::apply` rename superseding `DEC-005` naming; `DEC-006` already records D8; do not edit old entries.
    - Update stale `Circuit::apply` references in `.plans/KET-1.2-controls/` and live docs where needed.
  - **Gotchas:** run both examples from repo root; check printed amplitudes and bit order; `just check` does not run examples.
  - **Done when:** `just check` passes and both example commands run with expected output.
