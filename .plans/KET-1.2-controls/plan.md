# KET-1.2 plan

Requirements and decisions are in `spec.md`. Test-first in every step: write the tests and compiling stubs, show them failing, get review, then implement. Do not edit tests to pass.

- [ ] S1 (RED, core): Tests plus compiling stubs for controls on all core gate methods, wrappers, `StateVector::apply_controlled` and `Error::DuplicateQubit`. Satisfies R1, R2, R4.
  - **Status:** not started.
  - **Files:**
    - `crates/ketforge-core/src/error.rs`: add `DuplicateQubit { qubit: usize }` and its `Display` arm (`qubit {qubit} appears more than once`).
    - `crates/ketforge-core/src/circuit.rs`: add `controls: &[usize]` to all ten gate methods; add `cx(control, target)`, `cz(control, target)`, `cp(control, target, theta)` and `ccx(control1, control2, target)` stubs. Stub bodies keep the empty-controls path working so existing tests stay green, and `todo!()` when controls are non-empty; wrappers are `todo!()`.
    - `crates/ketforge-core/src/state_vector.rs`: add `apply_controlled(&mut self, gate: &Gate, target: usize, controls: &[usize]) -> Result<(), Error>` stub (`todo!()`); leave the current `apply` body in place for now.
    - `crates/ketforge-core/tests/circuit.rs`, `tests/gates.rs`: update every gate call to pass `&[]` and update `FixedGate`/`RotationGate` function-pointer types and `plus_circuit`; assertions unchanged.
    - `crates/ketforge-core/tests/kernel.rs`: add controlled kernel and validation tests.
    - `crates/ketforge-core/tests/controls.rs` (new): add circuit forwarding, wrapper, rejection and error-precedence tests.
  - **Tests:**
    - `kernel.rs` — `controlled_x_flips_target_only_when_all_controls_are_one`: rstest cases on `test_state`: `(2, target 0, controls [1])` control above target, `(2, target 1, controls [0])` control below target, `(3, target 1, controls [0, 2])` two controls on both sides. Expected array maps `input[index ^ (1 << target)]` when `(index & mask) == mask`, otherwise `input[index]`. Catches mask bit position relative to stride and multi-control AND.
    - `kernel.rs` — `controlled_gate_rejects_invalid_placement_and_leaves_state_unchanged`: rstest cases on `test_state(3)`: target out of range (`target 3, controls [1]`), control out of range (`target 0, controls [3]`), control equals target (`target 0, controls [0]`), duplicate controls (`target 0, controls [1, 1]`). One case per validation branch; asserts exact error and unchanged state.
    - `controls.rs` — `controlled_gate_method_forwards_controls`: rstest over all ten gate methods (fixed and angle) on 2 qubits from uniform `[0.5; 4]`, target 0, control 1. Expected built with `StateVector::apply_controlled` using the matching `Gate::*` constructor. Catches any method dropping or misplacing controls.
    - `controls.rs` — `controlled_wrappers_match_their_gate_methods`: rstest cases `cx` vs `x`, `cz` vs `z`, `cp` vs `phase`, `ccx` vs `x` with two controls, from a superposition state. Catches miswired wrapper arguments, including `cp` angle position.
    - `controls.rs` — `invalid_placement_is_rejected_at_add_time_and_leaves_circuit_unchanged`: rstest cases on a 3-qubit circuit for control out of range (`target 0, controls [3]`), control equals target (`0, [0]`), duplicate controls (`0, [1, 1]`). Asserts exact `Error` and unchanged statevector.
    - `controls.rs` — `invalid_placement_wins_over_non_finite_angle`: `phase(0, NaN, &[2])` on a 2-qubit circuit returns `QubitOutOfRange { qubit: 2, n_qubits: 2 }`. Locks the D3 precedence; existing non-finite angle test keeps the valid-placement case.
  - **Gotchas:** do not add a new no-controls test; the existing suite is the R4 regression check.
  - **Done when:** tests are reviewed and `cargo test -p ketforge-core` compiles with the new tests failing and existing tests passing.

- [ ] S2 (GREEN, core): Control-mask kernel, shared placement validation, `PlacedGate` storage and wrappers. Satisfies R1, R2, R4.
  - **Status:** not started.
  - **Files:**
    - `crates/ketforge-core/src/placement.rs` (new; add `mod placement;` in `lib.rs`): crate-private `Target(usize)` with `index()`, `Placement { target: Target, controls: Vec<Target> }`, `Placement::new(n_qubits, target, controls) -> Result<Placement, Error>` and `control_mask() -> usize`. Implement the D4 order: target range, then each control in caller order with range check before duplicate check against target and earlier controls. A private `check_qubit` returns `QubitOutOfRange`.
    - `crates/ketforge-core/src/circuit.rs`: remove the local `Target`; store `ops: Vec<PlacedGate>` with private `PlacedGate { gate, target: Target, controls: Vec<Target> }`. Each gate method calls `Placement::new` before constructing any parameterised `Gate`, then pushes `PlacedGate`; delete `validate_target`. Wrappers delegate (`cx` calls `x(target, &[control])`, `cz` calls `z`, `cp` calls `phase(target, theta, &[control])`, `ccx` calls `x(target, &[control1, control2])`). `statevector` applies each placed gate through the validated kernel path; no `.expect` panic on placement.
    - `crates/ketforge-core/src/state_vector.rs`: implement `apply_controlled` (validate, build mask, run masked loop), make `apply` delegate with `&[]`, and add crate-private `apply_masked(gate, target, control_mask)` holding the stride loop with `if i & control_mask != control_mask { continue; }` before reading the pair. Keep `apply` validation behaviour identical.
  - **Gotchas:** check the mask on the lower index of each target pair; target not being in the mask makes this sufficient. `Placement::new` must run before `Gate::phase(theta)?` to preserve D3 precedence. `control_mask == 0` must run the unchanged loop path.
  - **Done when:** `just rust` passes and `cargo tree -p ketforge-core -e normal | grep -Ei 'pyo3|numpy'` is empty.

- [ ] S3 (RED, Python): Tests plus stubs for `controls=` on every gate method and the wrappers. Satisfies R1, R2, R3, R5, R6.
  - **Status:** not started.
  - **Files:**
    - `python/ketforge/_ketforge.pyi`: import `Sequence` from `collections.abc`; add keyword-only `controls: Sequence[int] | None = None` to all ten methods; add `cx(control, target)`, `cz(control, target)`, `cp(control, target, theta)` and `ccx(control1, control2, target)` returning `Circuit`.
    - `crates/ketforge-py/src/lib.rs`: add `control_indices(Option<Vec<isize>>) -> Vec<usize>` stub returning empty for `None` and `todo!()` for `Some`; add `#[pyo3(signature = (target, *, controls = None))]` and `controls: Option<Vec<isize>>` to the macro's fixed and angle methods, passing `&control_indices(controls)` to the core; add four wrapper pymethod stubs with `todo!()`.
    - `tests/test_controls.py` (new): controls Qiskit comparisons, error mapping, chaining and `None` handling.
  - **Tests:**
    - `test_controlled_wrappers_match_qiskit_for_every_3_qubit_arrangement`: 21 cases from `h(0)`, `h(1)`, `h(2)`: 6 ordered control/target pairs each for `cx`, `cz`, `cp` (angle 0.7) and 3 target choices for `ccx`. Qiskit reference calls `reference.cx(control, target)`, `cz(control, target)`, `cp(0.7, control, target)` and `ccx(control1, control2, target)`; KetForge calls `cp(control, target, 0.7)`. Covers R3 including controls above and below the target.
    - `test_controls_keyword_matches_qiskit_for_every_gate_method`: ten cases; 3 qubits after Hadamards, target 0 controlled by qubit 2. Qiskit reference appends the matching gate object (`XGate()`, `PhaseGate(0.7)`, `RXGate(0.7)`, etc.) with `.control(1)` and qargs `[control, target]`. Covers R5 and each binding method's forwarding.
    - `test_out_of_range_control_raises_index_error`: cases control `2` on 2 qubits and control `-1`; calls `circuit.x(0, controls=[control])`; expects `IndexError` matching `out of range`. Negative catches missing `target_index` conversion; positive catches range mapping.
    - `test_duplicate_qubit_raises_value_error`: cases `circuit.x(0, controls=[0])` (control equals target) and `circuit.x(0, controls=[1, 1])` on 2 qubits; expects `ValueError` matching `appears more than once`.
    - `test_controlled_calls_return_the_same_circuit_for_chaining`: `circuit.x(0, controls=[1])`, `circuit.cx(1, 0)` and `circuit.cp(1, 0, 0.5)` on 2 qubits each return the circuit itself. Catches wrapper bindings forgetting `PyRefMut` return.
    - `test_controls_none_and_empty_list_match_omitted_controls`: parameterised `[None, []]`; `Circuit(1).x(0, controls=controls)` matches `Circuit(1).x(0)`. Catches the `Option` empty branch.
  - **Gotchas:** verify the `#[pyo3(signature = ...)]` attribute emitted inside `circuit_methods!` builds for both macro arms. Do not convert controls to `Vec<usize>` in the binding; negative indices must flow through `target_index` to the core `IndexError`. Qiskit `cp` takes theta first; translation belongs in the test helper only.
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
    - `docs/DECISIONS.md`: append `DEC-005` (date, KET-1.2) recording D1 to D4 and that it supersedes `(Gate, Target)` storage in `DEC-002`; close `BL-001`.
    - `docs/BACKLOG.md`: remove `BL-001` and the empty Milestone 1 heading.
    - `docs/ARCHITECTURE.md`: section 4.3 states the chosen `PlacedGate { gate, target, controls }` form, `StateVector::apply_controlled`, control-mask kernel and shared validation; section 4.6 notes out-of-range and duplicate qubits are rejected when added. Replace the "either an extra argument or a placed-gate type" wording.
    - `docs/LAYERS.md`: update current support to include controls; layer 1 owns controls supplied with placement, remove "later controls"; layer 3 notes the `controls=` keyword and wrappers.
    - `README.md`: update current capabilities and gate list; show `controls=` on gate methods and the `cx`, `cz`, `cp`, `ccx` wrappers; document `IndexError` for out-of-range qubits and `ValueError` for duplicate qubits.
  - **Done when:** `just check` passes, `docs/DECISIONS.md` has `DEC-005`, `docs/BACKLOG.md` no longer lists `BL-001`, and `docs/ARCHITECTURE.md`, `docs/LAYERS.md` and `README.md` describe controls accurately.
