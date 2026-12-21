# KET-2.1 plan

Requirements and decisions are in `spec.md`. Test-first in every step: write the tests and compiling stubs, show them failing, get review, then implement. Do not edit tests to pass.

- [ ] S1 (RED, core): Tests plus compiling stubs. Satisfies R1, R2, R3.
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

- [ ] S2 (GREEN, core): Implement R1 to R3 and D3. Satisfies R1, R2, R3.
  - `from_amplitudes`: length, then `is_finite` on each entry, then `|Σ|a|² − 1| > INPUT_TOLERANCE`.
  - `run_on`: check the qubit count, then `apply_unchecked` each op. `statevector()` is renamed `run()` and calls `run_on` on the zero state.
  - Move `UNITARY_TOLERANCE` from `matrix.rs` to `INPUT_TOLERANCE` in `limits.rs`.
  - **Done when:** `just rust` passes.

- [ ] S3 (RED, Python): Stubs and tests. Satisfies R4.
  - **Files:** `crates/ketforge-py/src/lib.rs` adds the signature `(*, initial_state = None)` to `statevector` and a stubbed `probabilities`. `python/ketforge/_ketforge.pyi` is updated. New `tests/test_initial_state.py`.
  - **Tests:**
    - `test_statevector_from_initial_state_matches_qiskit`: an asymmetric 2-qubit state, then `h(0)` and `cx(0, 1)`, compared with `Statevector(initial).evolve(qc)` within 1e-12.
    - `test_initial_state_accepts_array_like`: the list `[0, 1]` on `Circuit(1)` gives `[0, 1]`.
    - `test_invalid_initial_state_raises_value_error`: a 2-D array (conversion path) and the unnormalised `[1, 1]` (core error mapping).
    - `test_probabilities_equal_squared_statevector`: runs with and without `initial_state`. Checks dtype `float64`, shape, and values equal to `abs(statevector)**2`.
  - **Done when:** `just python` builds with the new tests failing, and ruff and mypy are clean.

- [ ] S4 (GREEN, Python): Implement `extract_state`, `statevector(initial_state=)` and `probabilities` inside `circuit_methods!`. Satisfies R4.
  - **Done when:** `just check` passes.

- [ ] S5 (docs): Satisfies R5.
  - README (API and example), `ARCHITECTURE.md` §4.3/4.4/4.6 (D2, `Circuit::run`/`run_on`, `probabilities()`, the `circuit.sample` signature), `LAYERS.md`, `IMPLEMENTATION_PLAN.md` §5 (method form and the KET-2.1/2.2 split), `DECISIONS.md` `DEC-008`, and removal of `BL-003`/`BL-005` from `BACKLOG.md`.
  - **Done when:** `just check` passes and `grep -rn "sample(circuit" docs README.md` returns nothing.
