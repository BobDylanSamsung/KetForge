# KET-1.1 plan

Requirements and decisions are in `spec.md`. Test-first in every step: write the tests and compiling stubs, show them failing, get review, then implement. Do not edit tests to pass.

- [x] S1 (RED, core, gates): Tests plus compiling stubs. Satisfies R1, R2, R3. Done when tests are reviewed and `cargo test -p ketforge-core` compiles with the new tests failing.
  - **Status:** committed in `e58f433`.
  - **Files:** `crates/ketforge-core/src/gate.rs` (`x, y, z, s, t, phase(theta), rx, ry, rz`, `todo!()`), `circuit.rs` (matching methods, `todo!()`), `error.rs` (`NonFiniteValue`, see `log.md`), `tests/gates.rs` (new; shared helpers in `tests/common/mod.rs`), `tests/circuit.rs` (gate tests moved out).
  - **Tests:** Y, Z, S, T on `|+>` against known states; `x(1)` on 3 qubits gives index 2; `phase(0.7)` on `|+>`; Rx and Ry on `|0>` and `|+>`, Rz on `|+>`, against closed forms at theta 0.7; `y(2)` on 2 qubits gives `QubitOutOfRange` and leaves the state unchanged; NaN theta gives `NonFiniteValue` for each of phase, rx, ry, rz.
- [x] S2 (GREEN, core): Implement. Satisfies R1-R3. Done when `just rust` passes and `cargo tree -p ketforge-core -e normal | grep -Ei 'pyo3|numpy'` is empty.
  - Matrices with `Complex64::from_polar`; rename the `_`-prefixed stub parameters; add private `Circuit::push` (range check) and move `h`'s check into it; theta finiteness check shared by the four parametrised methods.
  - **Status:** implemented; `just rust` passes; deviations recorded in `log.md`.
- [x] S3 (RED+GREEN, core, validation and move): Satisfies R6, R7. Done when `just rust` passes after the tests are reviewed.
  - **Tests:** `Gate::new` rejects a non-unitary matrix and a NaN/inf entry, and accepts X within 1e-8 (one case per branch); `into_amplitudes` returns the amplitudes.
  - **Changes:** `Gate::new` validates (D3); `pub(crate)` unchecked constructor for named gates; add `Error::NotUnitary` with `Display` (`NonFiniteValue` exists from S1); adapt `tests/kernel.rs:160,177`; add `StateVector::into_amplitudes`.
  - **Status:** implemented; `just rust` passes; `Matrix` type and deviations recorded in `log.md`.
- [x] S4 (RED, Python): Tests plus stubs. Satisfies R3-R5, R8. Done when tests are reviewed and `just python` builds with the new tests failing, ruff and mypy clean.
  - **Files:** `crates/ketforge-py/src/lib.rs` (`todo!()`), `python/ketforge/_ketforge.pyi`, `tests/test_circuit.py`, `tests/test_statevector.py`.
  - **Tests:** Qiskit comparison over gate name x target on 3 qubits after `h` on all qubits, and over several angles for the parametrised gates (R5); one parameterised negative-index `IndexError` test over gate names (R3); one non-finite theta `ValueError`; `Circuit(2).h(0).x(1)` returns the same object (R4). Extend the existing `build` helper rather than adding a second one.
  - **Status:** done; 65 new tests failed before S5, `ruff` and `mypy` clean.
- [x] S5 (GREEN, Python): Implement bindings. Satisfies R3-R5, R7, R8. Done when `just check` passes.
  - Shared `target_index(isize) -> usize` helper (negative becomes `usize::MAX`); all gate methods return `PyRefMut<Self>`, via `macro_rules!` for the named gates; `statevector` moves the `Vec` with `into_amplitudes`. Rebuild with `just setup` before pytest.
  - **Status:** implemented; `just check` passes (85 pytest cases).
- [x] S6: Docs. Done when `just check` passes and:
  - `docs/DECISIONS.md` has `DEC-003` (M1 split, Kronecker dropped, D3, D4, D5);
  - `docs/IMPLEMENTATION_PLAN.md` M1 bullets match the split (Kronecker bullet removed);
  - `docs/BACKLOG.md`: `BL-001` names KET-1.2 and `BL-002` is removed (decided in D3);
  - `docs/ARCHITECTURE.md` 4.4 says the core owns `Circuit` and the Python `Circuit` wraps it (`DEC-002`), and 4.3/4.6 note that `from_amplitudes` does not yet enforce `MAX_QUBITS` (`BL-003`);
  - the README lists the available gates.
  - **Status:** done; `just check` passes.
