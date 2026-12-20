# KET-1.2: Controls

Ticket: `KET-1.2` (local ID). Work package 1.2 of Milestone 1. Resolves `BL-001`. Roadmap: `.plans/KET-1.1-named-gates/spec.md`.

**Status:** Refined after KET-1.1; decisions agreed before S1. Revised after S1 feedback to use a gate-operation type that owns placement validation and application.

## Goal

Zero or more controls on any single-qubit gate, with CNOT, CZ, controlled-phase and Toffoli (multi-controlled) built on them, from the core through to Python.

## Non-goals

- Multi-target unitaries such as a native SWAP matrix (`BL-004`); SWAP is three CNOTs and arrives in KET-1.3.
- Open controls (control on the `|0>` state); add to the backlog if needed.
- Custom matrices from Python (KET-1.3).
- Performance tuning of the control loop (Milestone 5).

## Requirements

- R1: The circuit shall accept zero or more controls on every Python gate method and controlled wrapper: `h`, `x`, `y`, `z`, `s`, `t`, `phase`, `rx`, `ry` and `rz` in Python, plus `cx`, `cz`, `cp` and `ccx` in the core and Python. The gate shall apply to the target only on basis states where every control bit is 1; with no controls it applies to every basis state.
- R2: If a target or control is outside `0..n` (negative included in Python), or if any two of the target and controls coincide, then the call shall fail on that line and leave the circuit unchanged. In Python an out-of-range qubit raises `IndexError` and a duplicate qubit raises `ValueError`.
- R3: Results for CNOT (`cx`), CZ (`cz`), controlled-phase (`cp`) and Toffoli (`ccx`) shall match Qiskit `Statevector` within 1e-12 on every control/target arrangement of 3 qubits, including controls above and below the target.
- R4: With no controls, behaviour shall be identical to KET-1.1, including core `Circuit` call syntax; existing core call sites do not pass an empty controls argument.
- R5: Each of the ten Python gate methods, called with `controls=` and one control, shall match the equivalent Qiskit controlled gate within 1e-12.
- R6: `python/ketforge/_ketforge.pyi` shall match the exposed API; `just check` shall pass.

## Decisions

- D1: Chose a `controls=` keyword on every Python gate method, with `cx(control, target)`, `cz(control, target)`, `cp(control, target, theta)` and `ccx(control1, control2, target)` as thin wrappers over it, over named controlled methods for every gate (carried from KET-1.1 D6). Wrappers are core `Circuit` methods returning `Result<(), Error>` and bindings returning `self`. `cp` takes the angle last to match `phase(target, theta)`; control precedes target as in Qiskit.
- D2: Chose one masked kernel in `StateVector` that applies a pair only when `(index & mask) == mask`, over a separate controlled loop. Uncontrolled is mask 0. `StateVector::apply` is deleted: production execution goes through `GateOperation`, and only old kernel tests called the raw state apply. Public application paths are `GateOperation::new`/`controlled` followed by `GateOperation::apply` or `Circuit::apply`; `StateVector::apply_masked` stays crate-private.
- D3: Chose a public operation type `GateOperation { gate, target, controls }` that owns placement validation and control-mask application, over a `ControlledGate` that lacks the target, over putting controls into `Gate`, and over changing the ten core gate method signatures to take `controls`. `GateOperation::new(n_qubits, gate, target)` builds an uncontrolled operation after validating the target range; `GateOperation::controlled(n_qubits, gate, target, controls)` adds validation of each control in caller order (range check, then duplicate check), keeps caller order and precomputes the control mask. `Circuit` stores `Vec<GateOperation>`, keeps the ten core gate methods at their KET-1.1 signatures, and exposes generic `Circuit::apply(&mut self, operation: GateOperation) -> Result<(), Error>` which verifies the operation against the circuit size. `GateOperation::apply(&self, state)` verifies its qubits against the state size and applies through the masked kernel; `Circuit::statevector` uses a crate-private validated path. `Gate` stays qubit-free (`DEC-001`). Core parameterised gate methods and wrappers validate placement before constructing a parameterised `Gate`, so invalid-qubit errors keep precedence over non-finite angle errors as in KET-1.1.
- D4: Chose `Error::DuplicateQubit { qubit: usize }` for coinciding qubits; out-of-range controls reuse `Error::QubitOutOfRange`. Validation order is target range, then each control in caller order: range check then duplicate check against the target and earlier controls. Python maps `QubitOutOfRange` to `IndexError` and `DuplicateQubit` to `ValueError` through the existing fallback. Python `controls` is keyword-only `Sequence[int] | None`; omitted and `None` mean empty; negative controls use `target_index`, so they raise `IndexError`; non-integers raise `TypeError` from PyO3.
- D5: The package outcome is recorded as `DEC-005` and `BL-001` is closed.

## Design

**Gate operation.** `gate_operation.rs` defines `GateOperation` with private fields for the base `Gate`, target, controls and precomputed control mask. `GateOperation::new(n_qubits, gate, target)` validates the target range. `GateOperation::controlled(n_qubits, gate, target, controls)` validates target range first, then each control in caller order with range check before duplicate check against target and earlier controls. A failure returns `QubitOutOfRange` or `DuplicateQubit { qubit }` before any state exists. Controls keep caller order; the mask is the OR of `1 << control`, excluding the target bit by validation. `GateOperation::apply(&self, state)` checks placement against `state.n_qubits()` and returns an error on a state too small for its qubits, leaving the state unchanged; it then calls a crate-private masked kernel on `StateVector`. `GateOperation::validate_for(n_qubits)` is the crate-private check used by `Circuit::apply`; `GateOperation::validate_target(n_qubits, target)` and `GateOperation::validate_qubits(n_qubits, target, controls)` are the crate-private validators shared with `Circuit` precedence checks; `GateOperation::apply_unchecked` is the crate-private path used by `Circuit::statevector` after add-time validation.

**Circuit.** `Circuit` stores `Vec<GateOperation>`. The ten existing core gate methods keep their signatures: fixed gates build `GateOperation::new(self.n_qubits, Gate::..., target)` and call `Circuit::apply`; parameterised gates call the crate-private target validator first, then construct `Gate::phase/rx/ry/rz(theta)?`, then call `Circuit::apply`. `Circuit::apply` validates a caller-built `GateOperation` against `self.n_qubits` and records it for later execution; there is no `push`, `append` or `place` helper. `cx`, `cz`, `cp` and `ccx` construct the matching controlled gate operation and call `Circuit::apply`, with `cp` validating its qubits before `Gate::phase(theta)?`. `Circuit::statevector` applies each gate operation through the crate-private path; `Circuit` never computes masks or branches on controls.

**State vector.** `StateVector` exposes no public apply; its crate-private masked kernel is the stride loop over target pairs, skipping a pair when `(index & control_mask) != control_mask`. Mask 0 visits every pair. The kernel assumes qubits were validated by its caller; public access goes through `GateOperation::new`/`controlled` and `GateOperation::apply`. Kernel tests exercise `GateOperation::new` with mask 0 and `GateOperation::controlled` with nonzero masks.

**Python boundary.** Each PyO3 gate method uses `#[pyo3(signature = (target, *, controls = None))]` with `controls: Option<Vec<isize>>`. The bindings convert each entry through `target_index`. With empty controls they call the existing core gate method, preserving KET-1.1 behavior and error precedence. With non-empty controls they construct the matching core `Gate`, build `GateOperation::controlled(circuit.n_qubits(), gate, target, &controls)`, and call `Circuit::apply`; all range and duplicate checks stay in the core. For a controlled parameterised call with both a non-finite angle and an invalid qubit, `Gate` construction happens first, so `NonFiniteValue` wins; uncontrolled calls keep target-before-angle precedence. Wrappers convert their qubit arguments and call the core wrapper methods. Bindings return `PyRefMut<Self>` so calls chain. `_ketforge.pyi` mirrors `controls` as keyword-only `Sequence[int] | None = None` and lists the four wrappers.

## Open questions / risks

None open. The `#[pyo3(signature = ...)]` attribute generated inside the `circuit_methods!` macro and the per-gate `Gate` constructor mapping in both macro arms must be checked in the S3 build.
