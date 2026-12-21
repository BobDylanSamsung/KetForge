# KET-2.1: Initial states and probabilities

Ticket: `KET-2.1` (local ID). Work package 2.1 of Milestone 2 in `docs/IMPLEMENTATION_PLAN.md`.

## Milestone 2 roadmap

| ID | Scope |
|---|---|
| KET-2.1 | This package. Validated initial states, a Python `StateVector` class, `Circuit.run(initial_state=)`, core and Python probabilities. |
| KET-2.2 | `StateVector.sample(shots, *, seed=None) -> dict[str, int]`, read from a state returned by `circuit.run()`. ChaCha (`rand_chacha`), inverse-CDF sampling over `StateVector::probabilities()`, count keys with qubit 0 rightmost. `shots == 0` returns a new `Error::InvalidShots`, which maps to `ValueError`. Tests: exact counts for a fixed seed, statistical bounds, bit order on an asymmetric circuit. Gets its own spec. |

## Goal

Run a circuit from any validated, normalised initial state, and read the final state and its probabilities, in Rust and Python. Execution and read-out are separate: `circuit.run()` executes once and returns a `StateVector` that is read many times.

## Non-goals

- Sampling (KET-2.2).
- Zero-copy input arrays (`ARCHITECTURE.md` §7).
- Rescaling input.
- A `StateVector.sample` method (KET-2.2).
- Equality, hashing and pickling on `StateVector` (`BL-006`).

## Requirements

- R1: `StateVector::from_amplitudes` shall reject non-finite amplitudes with `NonFiniteValue` and states with `|‖ψ‖² − 1| > 1e-8` with the new `NotNormalised`. Checks run in this order: length, finite, norm. Input is never rescaled.
- R2: `Circuit::run_on(&self, state: &mut StateVector) -> Result<(), Error>` shall apply the circuit to `state` in place. When the qubit count differs from the circuit's, it shall return the new `StateSizeMismatch { expected, actual }`. `Circuit::statevector()` is renamed `Circuit::run()` and delegates to `run_on`; Python keeps `statevector()`.
- R3: `StateVector::probabilities(&self) -> Vec<f64>` shall return `|a_i|²` in basis-index order.
- R4: Python exposes `ketforge.StateVector`, an immutable wrapper over the core type.
  - `StateVector(amplitudes)` accepts any 1-D array-like NumPy can convert to `complex128` and validates through `from_amplitudes`. `StateVector.zero(n_qubits)` builds `|0...0>`.
  - `n_qubits` is a read-only property. `amplitudes()` returns a copy as a `complex128` array and `probabilities()` returns a `float64` array, both of length `2^n`.
  - `StateVector` implements `__array__(dtype=None, copy=None)`, so `np.asarray(state)` and NumPy functions such as `np.testing.assert_allclose(state, expected)` get the amplitudes without an explicit call; it returns the same copy as `amplitudes()`. `__len__` is `2^n` and `__repr__` shows the qubit count and amplitudes.
  - `circuit.run(*, initial_state=None) -> StateVector` runs the circuit once. `initial_state` is a `StateVector` or any array-like accepted by the constructor, and is never modified.
  - `Circuit.statevector()` is removed.
  - Conversion failures, wrong dimensionality, a wrong qubit count and every core error from R1 and R2 raise `ValueError`. The GIL is released during execution.
- R5: `_ketforge.pyi`, README, `ARCHITECTURE.md`, `LAYERS.md` and `IMPLEMENTATION_PLAN.md` shall match the code. That includes the `StateVector.sample` form for KET-2.2, the removal of `Circuit.statevector()` and the 2.1/2.2 split. `DEC-008` records the decisions. `BL-003` and `BL-005` leave the backlog. `just check` passes.

## Decisions

- D1: Chose a separate `run_on(&mut state)` next to `run()` over `run(initial: Option<…>)`, so call sites do not have to pass `None`; both are verbs because a noun name suggests a cheap accessor. `run_on` mirrors `GateOperation::apply` (in place, `&mut StateVector`); `apply` is avoided because `Circuit::apply` was renamed to `add_gate` in `DEC-007`.
- D2 (`BL-003`): Chose to document rather than enforce `MAX_QUBITS` in `from_amplitudes`. The caller has already allocated the memory, and `run_on` bounds the run path through the circuit's validated size. A test would need an 8 GiB vector.
- D3: Chose one crate-private `INPUT_TOLERANCE = 1e-8` in `limits.rs`, shared by the unitarity and norm checks, over a second constant next to `UNITARY_TOLERANCE`.
- D4: Chose to reuse `NonFiniteValue` for amplitudes and generalise its message to "input values must be finite", over adding a new variant.
- D5: Bindings: `extract_state` copies a `PyArrayLike1<Complex64, AllowTypeChange>` into a `Vec`, maps extraction errors to `ValueError`, and calls `StateVector::from_amplitudes`. `run` clones a supplied `StateVector` (or builds one from the array), calls `Circuit::run_on` inside `py.detach`, and wraps the result. The bindings contain no maths.
- D6: Chose run-time `initial_state=` over a constructor argument or setter, because `Circuit` stays stateless (`DEC-006`).
- D7: Chose to separate execution from read-out: `circuit.run()` returns a `StateVector` and `probabilities()` (and later `sample`) are methods on it, over `Circuit.statevector()`, `Circuit.probabilities()` and `Circuit.sample()` that each rerun the circuit. One run feeds many read-outs, and the core already has `StateVector::probabilities`. This supersedes the method list in `DEC-006`; `Circuit` still holds no run results.
- D8: Chose a PyO3 `#[pyclass]` over a pydantic `BaseModel` for `StateVector`. The wrapper owns the Rust buffer and validates in the core, so there is no copy into a Python field, no second validator and no new dependency. `BaseModel` suits configuration and interchange, not a numeric buffer.
- D9: Chose the NumPy `__array__` protocol, `__len__` and `__repr__` over an extra accessor such as `.data`, so `circuit.run()` composes with NumPy and prints readably without `.amplitudes()` at every call site. `amplitudes()` stays as the explicit form. Chose `n_qubits` as a property and `amplitudes()`/`probabilities()` as methods, because the methods allocate `2^n`-element arrays and a property would hide that cost.
- D10: Chose to remove `Circuit.statevector()` in this package rather than keep a shortcut, so there is one way to run a circuit. Call sites pass the state straight to NumPy (`np.testing.assert_allclose(circuit.run(), expected)`) or use `np.asarray(circuit.run())` where an array is needed, thanks to `__array__`.

## Open questions / risks

None.
