# Decisions

Decisions that outlive a work package. Add entries; do not edit old ones, supersede them. Deferred work goes in `BACKLOG.md`.

## DEC-001: Matrix-only `Gate` (2026-12-19, KET-0.2)

`Gate` holds only the 2x2 matrix; `StateVector::apply(&gate, target)` takes the target. This departs from the architecture's `Gate { matrix, target, controls }` because a gate is independent of the qubit it acts on. Multi-qubit gates are controlled single-qubit gates, so the kernel stays 2x2.

See `BL-001` (controls) and `BL-004` (multi-target unitaries).

## DEC-002: `Circuit` lives in the core; Python error mapping (2026-12-20, KET-0.3)

The circuit representation and its validation are in `ketforge-core`; the PyO3 `Circuit` only wraps it, so the bindings contain no checks or maths. Core errors map to Python exceptions through one function in `ketforge-py`: an out-of-range qubit is `IndexError`, everything else `ValueError`; a dedicated exception hierarchy waits until errors multiply. Circuit ops are stored privately as `(Gate, target)`; `BL-001` may change that form.

## DEC-003: Milestone 1 split; gate validation, state move and chaining (2026-12-20, KET-1.1)

Milestone 1 is split into three packages: KET-1.1 named single-qubit gates, KET-1.2 controls, and KET-1.3 custom unitaries and examples. The NumPy Kronecker-product reference is dropped from Milestone 1; Qiskit catches the same indexing and control errors, and no known bug needs the reference. It can return through a `BL-` entry if Qiskit proves too slow.

- D3 (`BL-002`): `Gate::new` validates finiteness and unitarity (per-element tolerance `1e-8` on `U†U - I`) and returns `Result<Gate, Error>`, with `Error::NonFiniteValue` and `Error::NotUnitary`. Named gates use a crate-private unchecked constructor, so `Gate::new` is the only public route to an arbitrary matrix.
- D4: `StateVector::into_amplitudes(self)` returns the owned `Vec` and the bindings hand it to NumPy, instead of `to_vec()` keeping two state copies (about 8 GiB peak at 28 qubits against the 4 GiB limit).
- D5: Python gate methods return `self` (`PyRefMut<Self>`) so calls chain; core `Circuit` methods keep `Result<(), Error>`.

## DEC-004: Validated matrices and targets (2026-12-20, KET-1.1)

`UnitaryMatrix<const N: usize>` wraps an `N` x `N` array and can only be built through its finite-and-unitary constructor or the crate-private unchecked path; it is exported so n x n validation is testable through the public API. `Gate` stores `UnitaryMatrix<2>`, while `Gate::new` still accepts the 2x2 array. Parameterised `Gate` constructors validate `theta` finiteness and return `Result`.

`Circuit` stores `(Gate, Target)`, where the crate-private `Target` newtype can only come from `Circuit::validate_target`; `push` is infallible. Parameterised `Circuit` methods validate the target at entry and propagate `theta` errors.

## DEC-005: Controls via `GateOperation` (2026-12-20, KET-1.2)

- D1: Python gate methods accept keyword-only `controls` (`Sequence[int] | None`; omitted or `None` means empty). `cx(control, target)`, `cz(control, target)`, `cp(control, target, theta)` and `ccx(control1, control2, target)` are core `Circuit` methods and thin bindings over controlled `GateOperation`s. `cp` takes the angle last to match `phase(target, theta)`.
- D2: One crate-private masked kernel in `StateVector` applies a target pair only when `(index & mask) == mask`; mask 0 is uncontrolled. `StateVector::apply` is removed, so public application goes through `GateOperation::apply` or `Circuit::statevector`.
- D3: `GateOperation { gate, target, controls }` is public and owns validation and mask application. `GateOperation::new(n_qubits, gate, target)` builds an uncontrolled operation; `GateOperation::controlled(n_qubits, gate, target, controls)` validates target range, then each control in caller order (range, then duplicate against target and earlier controls). Controls keep caller order; mask is the OR of `1 << control`. `Circuit` stores `Vec<GateOperation>`, keeps its ten target-only gate methods, and exposes `Circuit::apply(GateOperation)`; `Circuit` never computes masks or branches on controls. This supersedes `(Gate, Target)` storage in `DEC-002` and the `StateVector::apply` interface in `DEC-001`.
- D4: `Error::DuplicateQubit { qubit }` is added; out-of-range controls reuse `Error::QubitOutOfRange`. Python maps out-of-range qubits to `IndexError` and duplicates to `ValueError`. `GateOperation::apply` checks the state qubit count and leaves the state unchanged on error; `Circuit::apply` checks the circuit size.

Closes `BL-001`.

## DEC-006: Execution methods on `Circuit` (2026-12-21, KET-1.3)

`statevector` is a method on the Python `Circuit`, `circuit.statevector()`, replacing the module-level `statevector(circuit)` function. The PyO3 method forwards to core `Circuit::statevector` with the GIL released. Future execution, including `circuit.sample(shots, seed=None)`, will also be a method rather than a free function so the API stays consistent; `Circuit` remains stateless and holds no run results. This supersedes the function API in `ARCHITECTURE.md` §4.4 and KET-0.3 D4. Reason: method calls read better for larger circuits, chain with gate methods and are discoverable on the circuit object.
