# KET-1.2: Controls

Ticket: `KET-1.2` (local ID). Work package 1.2 of Milestone 1. Resolves `BL-001`. Roadmap: `.plans/KET-1.1-named-gates/spec.md`.

**Status:** Refined after KET-1.1; decisions agreed before S1.

## Goal

Zero or more controls on any single-qubit gate, with CNOT, CZ, controlled-phase and Toffoli (multi-controlled) built on them, from the core through to Python.

## Non-goals

- Multi-target unitaries such as a native SWAP matrix (`BL-004`); SWAP is three CNOTs and arrives in KET-1.3.
- Open controls (control on the `|0>` state); add to the backlog if needed.
- Custom matrices from Python (KET-1.3).
- Performance tuning of the control loop (Milestone 5).

## Requirements

- R1: The circuit shall accept zero or more controls on every gate method: `h`, `x`, `y`, `z`, `s`, `t`, `phase`, `rx`, `ry` and `rz` in the core and in Python. The gate shall apply to the target only on basis states where every control bit is 1; with no controls it applies to every basis state.
- R2: If a target or control is outside `0..n` (negative included in Python), or if any two of the target and controls coincide, then the call shall fail on that line and leave the circuit unchanged. In Python an out-of-range qubit raises `IndexError` and a duplicate qubit raises `ValueError`.
- R3: Results for CNOT (`cx`), CZ (`cz`), controlled-phase (`cp`) and Toffoli (`ccx`) shall match Qiskit `Statevector` within 1e-12 on every control/target arrangement of 3 qubits, including controls above and below the target.
- R4: With no controls, behaviour shall be identical to KET-1.1.
- R5: Each of the ten gate methods, called with `controls=` and one control, shall match the equivalent Qiskit controlled gate within 1e-12.
- R6: `python/ketforge/_ketforge.pyi` shall match the exposed API; `just check` shall pass.

## Decisions

- D1: Chose a `controls=` keyword on every Python gate method, with `cx(control, target)`, `cz(control, target)`, `cp(control, target, theta)` and `ccx(control1, control2, target)` as thin wrappers over it, over named controlled methods for every gate (carried from KET-1.1 D6). Wrappers are core `Circuit` methods returning `Result<(), Error>` and bindings returning `self`. `cp` takes the angle last to match `phase(target, theta)`; control precedes target as in Qiskit.
- D2: Chose one kernel with a control mask that applies a pair only when `(index & mask) == mask`, over a separate controlled loop. Uncontrolled is mask 0. `StateVector::apply(&gate, target)` keeps its signature and delegates to `StateVector::apply_controlled(&gate, target, &[])`.
- D3: Chose all ten core `Circuit` gate methods taking `controls: &[usize]`; `Circuit` stores a private `PlacedGate { gate, target: Target, controls: Vec<Target> }` with controls in caller order. A crate-private `placement` module owns `Target` and `Placement::new(n_qubits, target, controls)`. `Circuit` validates placement before constructing a parameterised gate, preserving KET-1.1 target-before-angle error precedence, and `StateVector::apply_controlled` calls the same validator. Only validated `Target` values enter `PlacedGate`.
- D4: Chose `Error::DuplicateQubit { qubit: usize }` for coinciding qubits; out-of-range controls reuse `Error::QubitOutOfRange`. Validation order is target range, then each control in caller order: range check then duplicate check against the target and earlier controls. Python maps `QubitOutOfRange` to `IndexError` and `DuplicateQubit` to `ValueError` through the existing fallback. Python `controls` is keyword-only `Sequence[int] | None`; omitted and `None` mean empty; negative controls use `target_index`, so they raise `IndexError`; non-integers raise `TypeError` from PyO3.
- D5: The package outcome is recorded as `DEC-005` and `BL-001` is closed.

## Design

**Placement validation.** `placement.rs` defines a crate-private validated `Target(usize)` and `Placement { target: Target, controls: Vec<Target> }`. `Placement::new` checks the target range first, then each control in caller order: range check, then equality with the target or an earlier control. A failure returns `QubitOutOfRange` or `DuplicateQubit { qubit }` before any state changes. Controls keep caller order. The control mask is the OR of `1 << control.index()`; validation guarantees the target bit is not in the mask, so both indices of a target pair share the same control bits.

**Circuit.** `Circuit` stores `Vec<PlacedGate>`. Each gate method validates with `Placement::new`, constructs the gate (parameterised constructors may reject a non-finite angle), then appends the placed gate; `push` takes an already validated `Placement` and is infallible. `cx`, `cz`, `cp` and `ccx` delegate to `x`, `z`, `phase` and `x` with the appropriate control slice. During execution each placed gate is applied through the validated kernel path without re-validation or panics.

**State vector.** `StateVector::apply_controlled(&gate, target, &controls)` validates with `Placement::new`, builds the mask and runs a private masked kernel: the existing stride loop over target pairs, skipping a pair when `(index & control_mask) != control_mask`. Mask 0 visits every pair, so `apply` delegates to `apply_controlled(..., &[])` and uncontrolled behaviour is unchanged. Validation happens before the loop, so the state is untouched on error.

**Python boundary.** Each PyO3 gate method uses `#[pyo3(signature = (target, *, controls = None))]` with `controls: Option<Vec<isize>>`. The bindings convert each entry through `target_index` and pass `&[usize]` to the core; all range and duplicate checks stay in the core. Wrappers convert their qubit arguments the same way and call the core wrapper methods. The bindings return `PyRefMut<Self>` as in KET-1.1, so calls chain. `_ketforge.pyi` mirrors `controls` as keyword-only `Sequence[int] | None = None` and lists the four wrappers.

## Open questions / risks

None open. The `#[pyo3(signature = ...)]` attribute generated inside the `circuit_methods!` macro must be checked in the S3 build.
