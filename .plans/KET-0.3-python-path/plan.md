# KET-0.3: Python path and correctness

Work package 0.3 of `docs/IMPLEMENTATION_PLAN.md`. Test-first: write the tests and compiling stubs, show them failing, get review, then implement. No separate spec: scope and decisions are below. `KET-0.3` is a local ID, as KET-0.1 and KET-0.2.

**Goal:** `Circuit(n)`, `circuit.h(q)` and `statevector(circuit)` work from Python and are verified analytically and against Qiskit.

**Non-goals:** NumPy Kronecker reference (Milestone 1, with random circuits), other gates (M1, `BL-002`), controls (`BL-001`), initial states, sampling (M2), `Circuit` being a Python-visible gate list, zero-copy arrays, GIL tuning beyond one `detach` call.

## Requirements

- R1: `statevector(Circuit(n))` with `h` calls shall return a 1-D `complex128` NumPy array of length 2^n, norm 1 within 1e-12, equal to the analytical result within 1e-12.
- R2: When `h(q)` is called with q outside `0..n`, `Circuit` shall raise `IndexError` on that call and leave the circuit unchanged. Negative q is out of range.
- R3: When `Circuit(n)` is called with n = 0 or n > 28, it shall raise `ValueError` naming the limit.
- R4: Results shall match Qiskit `Statevector` (little-endian) within 1e-12 for an asymmetric multi-qubit circuit that exposes a bit-order error.
- R5: The README example shall run from a clean checkout and the README shall explain the call path.
- R6: `_ketforge.pyi` shall match the exposed functions; `just check` shall pass.

## Decisions

- D1: Chose a `Circuit` in `ketforge-core` (private ops `Vec<(Gate, usize)>`, `h` validates, `statevector()` runs) with the PyO3 `Circuit` wrapping it, over circuit logic in the bindings. Matches `LAYERS.md` (core owns validation, bindings own no maths) and gives Rust tests for R2/R3. `BL-001` will change the op type; the field is private. Record as `DEC-002`.
- D2: Chose one mapping function: `IndexError` for an out-of-range qubit (Python convention for a bad index), `ValueError` for other core errors, over custom exceptions. A `KetForgeError(ValueError)` hierarchy can wait until errors multiply.
- D3: Negative qubit index is handled in the binding (`isize` argument, rejected with the same message) so Python never sees PyO3's `OverflowError`.
- D4: `statevector` is a module function taking `&Circuit`, per `ARCHITECTURE.md` 4.4; it runs under `py.detach`.

## Steps

- [x] S1 (RED, core): Tests plus compiling stubs. Satisfies R2, R3. Done when the tests are reviewed and `cargo test -p ketforge-core` compiles with the new tests failing.
  - **Files:** `crates/ketforge-core/src/circuit.rs` (new, `todo!()` stubs), `lib.rs` (`mod circuit; pub use circuit::Circuit;`), `crates/ketforge-core/tests/circuit.rs` (new, public API only, `rstest`).
  - **Stub signatures:** `Circuit::new(n) -> Result<Circuit, Error>`; `h(&mut self, target) -> Result<(), Error>`; `n_qubits()`; `statevector(&self) -> StateVector`.
  - **Tests:** `h` out of range errs with `QubitOutOfRange` and leaves `statevector` unchanged (R2); n=0 and n=29 rejected, message names 28 (R3); `h(0)` on 1 qubit gives [1/√2, 1/√2]; `h(1)` on 3 qubits is nonzero only at indices 0 and 2; two `h` on the same qubit give back the zero state.
- [x] S2 (GREEN, core): Implement. Satisfies R2, R3. Done when `just rust` passes and `cargo tree -p ketforge-core -e normal | grep -Ei 'pyo3|numpy'` is empty.
  - Private `ops: Vec<(Gate, usize)>`; `new` validates the count by reusing the `StateVector::zero` limit logic (no duplicate constant, no allocation); `h` checks range before pushing; `statevector` builds the zero state and applies each op, with an `expect` stating the validated-input invariant. Do not edit tests to pass.
- [x] S3 (RED, Python): Tests plus compiling stubs. Satisfies R1-R4, R6. Done when the tests are reviewed and `just python` builds, with the new tests failing and ruff/mypy clean.
  - **Files:** `crates/ketforge-py/Cargo.toml` (+`numpy` crate; check the release supporting pyo3 0.30 and Python 3.14, else stop and log), `crates/ketforge-py/src/lib.rs` (`#[pyclass] Circuit`, `statevector`, `todo!()` bodies), `python/ketforge/{__init__.py,_ketforge.pyi}` (final signatures, hand-written), `pyproject.toml` (dev group +`qiskit`; `uv lock`), `tests/test_circuit.py`, `tests/test_statevector.py`.
  - **`test_circuit.py`:** invalid and negative targets raise `IndexError`; n=29 raises `ValueError`, and the circuit stays usable afterwards (R2, R3). Do not assert on `Circuit(-1)`.
  - **`test_statevector.py`:** `Circuit(1).h(0)` value, dtype `complex128`, shape (R1); analytical `h(2)` on 3 qubits is nonzero only at indices 0 and 4, and `h(0), h(1)` on 2 qubits gives all 1/2 (R1, R4); vs `qiskit.quantum_info.Statevector(QuantumCircuit)` for n in 1..4 and every non-empty subset of H targets, tolerance 1e-12 (R4); norm 1.
  - **Gotchas:** Qiskit may lack Python 3.14 wheels. If `uv add --dev qiskit` fails, stop and ask: options are a pinned older dev Python, or `pytest.importorskip` (weakens R4, needs user approval). mypy strict may need `ignore_missing_imports` for qiskit only. Keep Qiskit imports in one module (slow).
- [x] S4 (GREEN, Python): Implement bindings. Satisfies R1-R3, R6. Done when `just check` passes.
  - `Circuit.new(n_qubits: usize)`, `h(&mut self, target: isize)` (negative rejected in the binding, D3); `statevector` runs under `py.detach` and returns a `complex128` array; one `to_py_err(Error) -> PyErr` mapping per D2. Do not edit tests to pass.
  - **Gotchas:** `Circuit(-1)` raises PyO3's `OverflowError`; accepted. Rebuild with `just setup` before pytest.
- [x] S5: Example, docs, decision. Satisfies R5. Done when the clean-checkout check passes: `git clone . $SCRATCH/ketforge-clean && cd $SCRATCH/ketforge-clean && just setup && uv run python examples/hadamard.py` prints the expected amplitudes, then `just check` passes in the repo.
  - **Files:** `examples/hadamard.py` (new: the snippet from `IMPLEMENTATION_PLAN.md` section 3 plus a 3-qubit asymmetric case with printed basis-state labels), `README.md`, `docs/LAYERS.md`, `docs/DECISIONS.md`.
  - **Changes:** README drops "tooling stage", shows the example, adds a short call-path section (`Circuit.h` -> PyO3 -> core `Circuit::h` validates; `statevector` -> one call -> core runs -> NumPy array). `LAYERS.md`: remove the "only contains the skeleton" sentence. `DECISIONS.md`: append `DEC-002` (D1, D2).
  - **Gotchas:** the clean clone has only committed files, so commit S1-S4 first; `just setup` there builds from scratch (slow).
