# KET-2.1 plan

Requirements and decisions are in `spec.md`. Test-first in every step: write the tests and compiling stubs, show them failing, get review, then implement. Do not edit tests to pass.

- [x] S1 (RED, core): Tests plus compiling stubs. Satisfies R1, R2, R3.
  - **Files:**
    - `crates/ketforge-core/src/error.rs`: add `NotNormalised` and `StateSizeMismatch { expected, actual }` with messages. Generalise the `NonFiniteValue` message to "input values must be finite".
    - `crates/ketforge-core/src/state_vector.rs`: stub `pub fn probabilities(&self) -> Vec<f64>` (`todo!()`).
    - `crates/ketforge-core/src/circuit.rs`: stub `pub fn run_on(&self, state: &mut StateVector) -> Result<(), Error>` (`todo!()`).
  - **Tests:**
    - `tests/kernel.rs`: `state_from_amplitudes_keeps_the_amplitudes_and_infers_the_qubit_count` uses normalised input, because it currently passes an unnormalised `[1.0; 2^n]`.
    - `tests/kernel.rs`: `state_from_amplitudes_rejects_a_non_finite_amplitude`. A NaN entry gives `NonFiniteValue`. Catches a missing finite check, because NaN would otherwise surface as the wrong error.
    - `tests/kernel.rs`: `state_from_amplitudes_checks_the_norm_at_the_tolerance`. `1 + 0.5e-8` is accepted and `1 + 2e-8` gives `NotNormalised`.
    - `tests/kernel.rs`: `probabilities_are_squared_magnitudes_in_basis_order`, using `normalized_state(3)`. Catches an index permutation.
    - `tests/circuit.rs`: `run_on_applies_gates_to_the_given_state`. `x(1)` on `basis_state(2, 1)` leaves the state at index 3. Catches ignoring the initial state.
    - `tests/circuit.rs`: `run_on_applies_gates_to_a_superposition_with_complex_amplitudes`. `h(0)` on `normalized_state(2)` equals the hand-computed butterfly of its amplitudes. Catches a `run_on` that only handles basis states or mishandles complex amplitudes.
    - `tests/circuit.rs`: `run_on_rejects_a_state_with_a_different_qubit_count`. A 1-qubit state on a 2-qubit circuit gives `StateSizeMismatch { expected: 2, actual: 1 }`.
  - **Done when:** the tests are reviewed and `cargo test -p ketforge-core` compiles, with the new tests failing and the existing ones passing.

- [x] S2 (GREEN, core): Implement R1 to R3 and D3. Satisfies R1, R2, R3.
  - `from_amplitudes`: length, then `is_finite` on each entry, then `|Σ|a|² − 1| > INPUT_TOLERANCE`.
  - `run_on`: check the qubit count, then `apply_unchecked` each op. `statevector()` is renamed `run()` and calls `run_on` on the zero state.
  - Move `UNITARY_TOLERANCE` from `matrix.rs` to `INPUT_TOLERANCE` in `limits.rs`.
  - **Done when:** `just rust` passes.


- [x] S3 (RED, Python): `StateVector` class stubs and tests. Satisfies R4.
  - **Files:** `crates/ketforge-py/src/` adds a `StateVector` pyclass with `todo!()` bodies and registers it in `lib.rs`; `python/ketforge/__init__.py` exports it; `_ketforge.pyi` declares it. New `tests/test_state_vector.py`.
  - **Tests:**
    - `test_constructor_round_trips_amplitudes_and_reports_qubit_count`: a list input gives the same amplitudes and `n_qubits`. Catches wrong conversion or qubit inference.
    - `test_zero_builds_the_all_zeros_basis_state`: `StateVector.zero(2).amplitudes()` is `[1, 0, 0, 0]`. Catches a wrong factory.
    - `test_np_asarray_returns_the_amplitudes`: `np.asarray(state)` equals `state.amplitudes()` and `len(state)` is `2^n`. Catches a missing or wrongly shaped `__array__`.
    - `test_probabilities_are_float64_squared_magnitudes`: dtype, length and values for a complex state. Catches a wrong dtype or returning amplitudes.
    - `test_invalid_amplitudes_raise_value_error`: a 2-D array (conversion path) and the unnormalised `[1, 1]` (core error mapping).
  - **Done when:** `just python` builds, the new tests fail, the existing tests pass, and ruff and mypy are clean.

- [x] S4 (GREEN, Python): Implement `extract_state` and the `StateVector` class. Satisfies R4.
  - **Done when:** `tests/test_state_vector.py` passes and `just check` passes.

- [ ] S5 (RED, Python): `Circuit.run` stub and tests. Satisfies R4.
  - **Files:** `Circuit.run(*, initial_state=None)` stub in the bindings and `_ketforge.pyi`. New `tests/test_run.py`. `statevector()` stays for now.
  - **Tests:**
    - `test_run_defaults_to_the_zero_state`: `Circuit(1).h(0).run()` equals `[1/√2, 1/√2]`.
    - `test_run_from_initial_state_matches_qiskit`: an asymmetric 2-qubit array, then `h(0)` and `cx(0, 1)`, compared with `Statevector(initial).evolve(qc)` within 1e-12.
    - `test_run_accepts_a_state_vector_as_initial_state`: running `c2` on `c1.run()` equals one circuit with both gate lists. Catches an unsupported `StateVector` input.
    - `test_run_leaves_the_initial_state_unchanged`: the supplied `StateVector` has the same amplitudes after `run`. Catches in-place mutation of a shared state.
    - `test_run_rejects_invalid_initial_state`: unnormalised `[1, 1]` and a one-qubit state on a two-qubit circuit both give `ValueError`. Catches a missing error mapping for `NotNormalised` and `StateSizeMismatch`.
  - **Done when:** the new tests fail, the existing tests pass, and ruff and mypy are clean.

- [ ] S6 (GREEN, Python): Implement `Circuit.run`. Satisfies R4.
  - **Done when:** `tests/test_run.py` passes and `just check` passes.

- [ ] S7 (Python, migration): Remove `Circuit.statevector()` and change every call site to pass `circuit.run()` straight to NumPy (`np.testing.assert_allclose(circuit.run(), expected)`) or `np.asarray(circuit.run())` in `tests/`, `examples/`, README, `_ketforge.pyi` and the bindings. Satisfies R4.
  - **Done when:** `grep -rn "\.statevector(" tests examples README.md python crates` returns nothing and `just check` passes.

- [ ] S8 (docs): Satisfies R5.
  - README (API and example), `ARCHITECTURE.md` §4.3/4.4/4.6 and the sampling flow (`StateVector.sample`), `LAYERS.md`, `IMPLEMENTATION_PLAN.md` §5, `DECISIONS.md` `DEC-008` (add the Python decisions D7 to D10, superseding the method list in `DEC-006`).
  - **Done when:** `just check` passes and `grep -rn "sample(circuit\|circuit.sample" docs README.md` returns nothing.
