# KET-1.2 plan

Requirements and decisions are in `spec.md`. Test-first in every step: write the tests and compiling stubs, show them failing, get review, then implement. Do not edit tests to pass.

- [ ] S1 (RED, core): Tests plus compiling stubs for `GateOperation`, `Circuit::apply`, the controlled wrappers and `Error::DuplicateQubit`. Satisfies R1, R2, R4.
  - **Status:** reworked after S1 feedback; not started.
  - **Files:**
    - `crates/ketforge-core/src/error.rs`: add `DuplicateQubit { qubit: usize }` and its `Display` arm (`qubit {qubit} appears more than once`).
    - `crates/ketforge-core/src/gate_operation.rs` (new; add `mod gate_operation; pub use gate_operation::GateOperation;` in `lib.rs`): define public `GateOperation` with private fields (`gate: Gate`, `target: usize`, `controls: Vec<usize>`; S2 adds the mask) and stubs for `pub fn new(n_qubits: usize, gate: Gate, target: usize, controls: &[usize]) -> Result<GateOperation, Error>` and `pub fn apply(&self, state: &mut StateVector) -> Result<(), Error>`, both `todo!()`.
    - `crates/ketforge-core/src/circuit.rs`: restore the ten gate methods to their KET-1.1 signatures and bodies (no `controls` argument); add `pub fn apply(&mut self, _operation: GateOperation) -> Result<(), Error>` stub; add `cx`, `cz`, `cp`, `ccx` stubs, all `todo!()`. Keep the current `(Gate, Target)` storage until S2.
    - `crates/ketforge-core/src/state_vector.rs`: remove the `apply_controlled` stub added in the discarded S1 attempt; restore KET-1.1 `apply`.
    - `crates/ketforge-core/tests/circuit.rs`, `tests/gates.rs`: restore KET-1.1 call sites (`circuit.h(0)`, no `&[]`) and old function-pointer types.
    - `crates/ketforge-core/tests/kernel.rs`: remove the controlled tests added in the discarded S1 attempt.
    - `crates/ketforge-core/tests/controls.rs` (new): gate-operation kernel, validation, cross-size, wrapper and apply tests.
  - **Tests:**
    - `controls.rs` — `gate_operation_flips_target_only_when_all_controls_are_one`: rstest cases on `test_state`: `(2, target 0, controls [1])` control above target, `(2, target 1, controls [0])` control below target, `(3, target 1, controls [0, 2])` two controls on both sides. Construct `GateOperation::new(n_qubits, Gate::x(), target, controls)`, apply to state, compare to expected array where `(index & mask) == mask` maps `input[index ^ (1 << target)]`. Catches mask bit position relative to stride and multi-control AND.
    - `controls.rs` — `gate_operation_rejects_invalid_qubits`: rstest cases on 3 qubits: target out of range (`target 3, controls [1]`), control out of range (`target 0, controls [3]`), control equals target (`target 0, controls [0]`), duplicate controls (`target 0, controls [1, 1]`). Calls `GateOperation::new`; asserts exact error. One case per validation branch.
    - `controls.rs` — `gate_operation_apply_rejects_a_state_too_small_for_its_qubits_and_leaves_it_unchanged`: build a 3-qubit gate operation on target 0 with control 2; apply to `StateVector::zero(2)`; expect `QubitOutOfRange { qubit: 2, n_qubits: 2 }` and unchanged state. Catches missing state-size validation in `GateOperation::apply`.
    - `controls.rs` — `controlled_wrappers_match_gate_operations`: rstest cases `cx`, `cz`, `cp`, `ccx` from a 3-qubit Hadamard state. Actual circuit calls `circuit.cx(2, 0)` etc.; expected circuit calls `circuit.apply(GateOperation::new(3, gate, target, controls).unwrap())` with `Gate::x`, `Gate::z`, `Gate::phase(ANGLE)`, `Gate::x` with two controls. Compares state vectors. Catches miswired wrapper arguments, `cp` angle position and `Circuit::apply`.
    - `controls.rs` — `circuit_apply_rejects_a_gate_operation_for_a_larger_circuit_and_leaves_circuit_unchanged`: build a 3-qubit gate operation with control 2; apply to `Circuit(2)` after `h(0)`; expect `QubitOutOfRange { qubit: 2, n_qubits: 2 }` and unchanged statevector. Catches missing size validation in `Circuit::apply`.
    - `controls.rs` — `controlled_wrapper_rejects_duplicate_qubits_and_leaves_circuit_unchanged`: `Circuit(2).cx(0, 0)` returns `DuplicateQubit { qubit: 0 }`; state unchanged. Catches a wrapper bypassing shared placement validation.
    - `controls.rs` — `core_gate_qubit_errors_precede_non_finite_angle`: `Circuit(2).phase(2, NaN)` returns `QubitOutOfRange { qubit: 2, n_qubits: 2 }`; `Circuit(2).cp(0, 0, NaN)` returns `DuplicateQubit { qubit: 0 }`. Guards D3 precedence for existing methods and the new `cp` wrapper.
    - Existing test suites remain the R4 regression check; no new no-controls test.
  - **Gotchas:** `GateOperation` tests use the public constructor/apply; do not expose internal fields. Existing tests must stay green in RED; only the new tests fail.
  - **Done when:** tests are reviewed and `cargo test -p ketforge-core` compiles with the new tests failing and existing tests passing.

- [ ] S2 (GREEN, core): `GateOperation` validation and application, `Circuit` gate-operation storage and application, masked kernel. Satisfies R1, R2, R4.
  - **Status:** not started.
  - **Files:**
    - `crates/ketforge-core/src/gate_operation.rs`: implement `GateOperation` fields (`gate`, `target`, `controls`, `control_mask`), `new` using one private placement validator in D4 order (target range, each control in caller order: range then duplicate against target and earlier controls), caller control order, mask OR of `1 << control`. Add `pub(crate) fn validate_for(&self, n_qubits: usize) -> Result<(), Error>` using the same validator; `pub fn apply(&self, state: &mut StateVector) -> Result<(), Error>` validates against `state.n_qubits()` then calls `apply_unchecked`; `pub(crate) fn apply_unchecked(&self, state: &mut StateVector)` calls the masked kernel. Expose the validator as `pub(crate) fn validate_qubits(n_qubits, target, controls) -> Result<(), Error>` for `Circuit` precedence checks.
    - `crates/ketforge-core/src/circuit.rs`: remove `Target`; store `ops: Vec<GateOperation>`. Restore ten gate methods; fixed gates build `GateOperation::new(self.n_qubits, Gate::..., target, &[])?` and call `Circuit::apply`; parameterised gates call `GateOperation::validate_qubits(self.n_qubits, target, &[])?` before `Gate::phase/rx/ry/rz(theta)?`, then construct the operation and call `Circuit::apply`. `pub fn apply(&mut self, operation: GateOperation) -> Result<(), Error>` calls `operation.validate_for(self.n_qubits)?` then stores it. No `push`, `append` or `place` helper. Wrappers `cx/cz/cp/ccx` construct the appropriate gate operation and call `Circuit::apply`; `cp` calls `validate_qubits` before `Gate::phase(theta)?`. `statevector` calls `apply_unchecked` for each op.
    - `crates/ketforge-core/src/state_vector.rs`: refactor `apply` to validate target then call new `pub(crate) fn apply_masked(&mut self, gate: &Gate, target: usize, control_mask: usize)`; move the stride loop there and add `if i & control_mask != control_mask { continue; }` before reading the pair. Masked kernel assumes target/mask validated by caller.
  - **Gotchas:** mask check on lower index of pair is valid because target is not in the mask. `GateOperation` fields private; `GateOperation::apply` and `Circuit::apply` must leave state/circuit unchanged on error. Placement validation before angle construction preserves D3 precedence. Mask 0 must run the unchanged loop path.
  - **Done when:** `just rust` passes and `cargo tree -p ketforge-core -e normal | grep -Ei 'pyo3|numpy'` is empty.

- [ ] S3 (RED, Python): Tests plus stubs for `controls=` on every gate method and the wrappers. Satisfies R1, R2, R3, R5, R6.
  - **Status:** not started.
  - **Files:**
    - `python/ketforge/_ketforge.pyi`: import `Sequence` from `collections.abc`; add keyword-only `controls: Sequence[int] | None = None` to all ten methods; add `cx(control, target)`, `cz(control, target)`, `cp(control, target, theta)` and `ccx(control1, control2, target)` returning `Circuit`.
    - `crates/ketforge-py/src/lib.rs`: import `Gate`, `GateOperation`; add `control_indices(Option<Vec<isize>>) -> Vec<usize>` stub returning empty for `None` and `todo!()` for `Some`. Extend `circuit_methods!` to take each gate's core method and `Gate` constructor mapping in both fixed and angle arms; add `#[pyo3(signature = (target, *, controls = None))]`, `controls: Option<Vec<isize>>`, and the branch: empty controls calls the existing core method; non-empty builds the matching `Gate`, `GateOperation::new(slf.inner.n_qubits(), gate, target, &controls)`, and `slf.inner.apply(operation)`. Add four wrapper pymethod stubs with `todo!()`.
    - `tests/test_controls.py` (new): controls Qiskit comparisons, error mapping, chaining and `None` handling.
  - **Tests:**
    - `test_controlled_wrappers_match_qiskit_for_every_3_qubit_arrangement`: 21 cases from `h(0)`, `h(1)`, `h(2)`: 6 ordered control/target pairs each for `cx`, `cz`, `cp` (angle 0.7) and 3 target choices for `ccx`. Qiskit reference calls `reference.cx(control, target)`, `cz(control, target)`, `cp(0.7, control, target)` and `ccx(control1, control2, target)`; KetForge calls `cp(control, target, 0.7)`. Covers R3 including controls above and below the target.
    - `test_controls_keyword_matches_qiskit_for_every_gate_method`: ten cases; 3 qubits after Hadamards, target 0 controlled by qubit 2. Qiskit reference appends the matching gate object (`XGate()`, `PhaseGate(0.7)`, `RXGate(0.7)`, etc.) with `.control(1)` and qargs `[control, target]`. Covers R5 and each binding method's forwarding.
    - `test_out_of_range_control_raises_index_error`: cases control `2` on 2 qubits and control `-1`; calls `circuit.x(0, controls=[control])`; expects `IndexError` matching `out of range`. Negative catches missing `target_index` conversion; positive catches range mapping.
    - `test_duplicate_qubit_raises_value_error`: cases `circuit.x(0, controls=[0])` (control equals target) and `circuit.x(0, controls=[1, 1])` on 2 qubits; expects `ValueError` matching `appears more than once`.
    - `test_controlled_calls_return_the_same_circuit_for_chaining`: `circuit.x(0, controls=[1])`, `circuit.cx(1, 0)` and `circuit.cp(1, 0, 0.5)` on 2 qubits each return the circuit itself. Catches wrapper and controlled binding paths forgetting `PyRefMut` return.
    - `test_controls_none_and_empty_list_match_omitted_controls`: parameterised `[None, []]`; `Circuit(1).x(0, controls=controls)` matches `Circuit(1).x(0)`. Catches the `Option` empty branch.
  - **Gotchas:** verify the `#[pyo3(signature = ...)]` attribute and `Gate` constructor mapping emitted inside `circuit_methods!` build for both macro arms. Do not convert controls to `Vec<usize>` in the binding; negative indices must flow through `target_index` to the core `IndexError`. Qiskit `cp` takes theta first; translation belongs in the test helper only. Controlled bindings build `Gate` before `GateOperation`, so mixed non-finite-angle and invalid-placement errors report angle first; uncontrolled calls keep KET-1.1 precedence.
  - **Done when:** tests are reviewed, `just python` builds with the new tests failing, and ruff and mypy are clean.

- [ ] S4 (GREEN, Python): Implement the bindings for `controls=` and wrappers. Satisfies R1, R2, R3, R5, R6.
  - **Status:** not started.
  - **Files:**
    - `crates/ketforge-py/src/lib.rs`: `control_indices` maps `controls.unwrap_or_default()` entries through `target_index`; remove the `todo!()` paths; wrappers `cx`, `cz`, `cp`, `ccx` convert qubit arguments with `target_index` and call `slf.inner.cx/cz/cp/ccx`, returning `slf`. Keep `to_py_err` unchanged: `DuplicateQubit` falls through to `ValueError`.
    - Verify `python/ketforge/_ketforge.pyi` from S3 matches the implemented signatures.
  - **Gotchas:** rebuild with `just setup` before pytest if running pytest alone; `just python` runs the build. All checks and maths stay in the core.
  - **Done when:** `just check` passes.

- [ ] S5 (docs): Record decisions, update architecture and user docs. Satisfies R6.
  - **Status:** not started.
  - **Files:**
    - `docs/DECISIONS.md`: append `DEC-005` (date, KET-1.2) recording D1 to D4: `GateOperation` public type owning placement validation and application, `Circuit::apply`, unchanged ten core gate method signatures, masked kernel, `DuplicateQubit` and Python contract; note it supersedes `(Gate, Target)` storage in `DEC-002`; close `BL-001`.
    - `docs/BACKLOG.md`: remove `BL-001` and the empty Milestone 1 heading.
    - `docs/ARCHITECTURE.md`: section 4.3 states `GateOperation { gate, target, controls }` owns validation and application, `Circuit` stores gate operations and exposes `Circuit::apply`, the ten core gate methods stay target-only, `Gate` remains placement-free, and `StateVector` uses one masked kernel with unchanged `apply`. Replace the old "either an extra argument or a placed-gate type" wording and remove any `apply_controlled` mention. Section 4.6 notes out-of-range and duplicate qubits are rejected when added.
    - `docs/LAYERS.md`: update current support to include controls and wrappers; layer 1 owns gate operations and controls; layer 3 notes the `controls=` keyword and wrappers.
    - `README.md`: update current capabilities and gate list; show `controls=` on gate methods and the `cx`, `cz`, `cp`, `ccx` wrappers; document `IndexError` for out-of-range qubits and `ValueError` for duplicate qubits.
  - **Done when:** `just check` passes, `docs/DECISIONS.md` has `DEC-005`, `docs/BACKLOG.md` no longer lists `BL-001`, and `docs/ARCHITECTURE.md`, `docs/LAYERS.md` and `README.md` describe controls accurately.
