# KET-1.1: Named single-qubit gates (and pre-M1 cleanups)

Ticket: `KET-1.1` (local ID, as KET-0.1 to KET-0.3). Work package 1.1 of Milestone 1 in `docs/IMPLEMENTATION_PLAN.md`.

## Goal

Add the named single-qubit gates X, Y, Z, S, T, phase and Rx/Ry/Rz through the existing path (core `Gate` constructor, core `Circuit` method, PyO3 method, `.pyi`), and settle four cleanups that are cheap now and costly once controls and custom gates build on them: validating `Gate::new` (`BL-002`), `StateVector::into_amplitudes`, chainable Python methods, and architecture doc drift.

## Milestone 1 roadmap

Milestone 1 is split into three packages, each with its own `.plans/` folder:

| ID | Scope |
|---|---|
| KET-1.1 | This package. Design settled, so no further spec. |
| KET-1.2 | Controls (`BL-001`): CNOT, CZ, controlled-phase, multi-controlled. See `.plans/KET-1.2-controls/`. |
| KET-1.3 | Custom unitaries, SWAP/Bell/GHZ examples, randomised comparison against Qiskit. See `.plans/KET-1.3-custom-gates-and-examples/`. |

The NumPy Kronecker-product reference is dropped from Milestone 1. Qiskit catches the same indexing and control errors, and no bug is known that only the reference would catch. It can return through a `BL-` entry if Qiskit proves too slow.

## Non-goals

- Controls (KET-1.2, `BL-001`).
- Custom matrices from Python (KET-1.3).
- S-dagger, T-dagger and circuit inversion (Milestone 4).

## Requirements

- R1: `Circuit.x/y/z/s/t(target)` shall append the standard gate (S = diag(1, i), T = diag(1, e^(i*pi/4))).
- R2: `Circuit.phase(target, theta)` = diag(1, e^(i*theta)); `rx/ry/rz(target, theta)` = exp(-i*theta*P/2) for P = X, Y, Z. A non-finite `theta` shall raise `ValueError` on that call.
- R3: When the target is outside `0..n` (negative included), each gate method shall raise `IndexError` on that call and leave the circuit unchanged.
- R4: Every gate method shall return the circuit, so calls chain.
- R5: Results shall match Qiskit `Statevector` within 1e-12 for every new gate on every target of a multi-qubit circuit (parametrised gates over several angles).
- R6: `Gate::new` shall return an error unless the matrix is finite and unitary (per-element tolerance 1e-8 on `U†U - I`, `ARCHITECTURE.md` 4.6); named gates are constructed without the check.
- R7: Running a circuit from Python shall not hold two copies of the state vector.
- R8: `_ketforge.pyi` shall match the exposed methods; `just check` shall pass.

## Decisions

- D1: Chose named `Gate` constructors and thin `Circuit` methods over a gate enum or lookup by name (`ARCHITECTURE.md` 4.3).
- D2: Chose a private `Circuit::push(gate, target)` that validates the range, called by all gate methods, over repeating the check. KET-1.2 changes this one place.
- D3 (`BL-002`): Chose `Gate::new -> Result<Gate, Error>` with new `Error::NotUnitary` and `Error::NonFiniteValue`, and a private unchecked path for named gates, over a separate `try_new`, so there is no public route to an invalid gate. The two `Gate::new` sites in `tests/kernel.rs` (lines 160, 177) adapt.
- D4: Chose `StateVector::into_amplitudes(self)` and moving the `Vec` into NumPy over `.to_vec()`, which holds two copies (about 8 GiB peak at 28 qubits against the documented 4 GiB).
- D5: Chose Python methods that return `self` and core methods that keep `Result<(), Error>`.
- D6: Controls will be a `controls=` keyword on every gate method, with common controlled gates (`cx`, `cz`, `ccx`, ...) as thin wrappers; KET-1.2 specifies the details. Nothing in KET-1.1 depends on it.

## Open questions / risks

None.
