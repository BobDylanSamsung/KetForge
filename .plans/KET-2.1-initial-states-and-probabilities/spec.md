# KET-2.1: Initial states and probabilities

Ticket: `KET-2.1` (local ID). Work package 2.1 of Milestone 2 in `docs/IMPLEMENTATION_PLAN.md`.

## Milestone 2 roadmap

| ID | Scope |
|---|---|
| KET-2.1 | This package. Validated initial states, `initial_state=` on run methods, core and Python probabilities. |
| KET-2.2 | `circuit.sample(shots, *, seed=None, initial_state=None) -> dict[str, int]`. ChaCha (`rand_chacha`), inverse-CDF sampling over `StateVector::probabilities()`, count keys with qubit 0 rightmost. `shots == 0` returns a new `Error::InvalidShots`, which maps to `ValueError`. Tests: exact counts for a fixed seed, statistical bounds, bit order on an asymmetric circuit. Gets its own spec. |

## Goal

Run a circuit from any validated, normalised initial state, and read final-state probabilities, in Rust and Python.

## Non-goals

- Sampling (KET-2.2).
- Zero-copy input arrays (`ARCHITECTURE.md` §7).
- Rescaling input.

## Requirements

- R1: `StateVector::from_amplitudes` shall reject non-finite amplitudes with `NonFiniteValue` and states with `|‖ψ‖² − 1| > 1e-8` with the new `NotNormalised`. Checks run in this order: length, finite, norm. Input is never rescaled.
- R2: `Circuit::run_on(&self, state: &mut StateVector) -> Result<(), Error>` shall apply the circuit to `state` in place. When the qubit count differs from the circuit's, it shall return the new `StateSizeMismatch { expected, actual }`. `Circuit::statevector()` is renamed `Circuit::run()` and delegates to `run_on`; Python keeps `statevector()`.
- R3: `StateVector::probabilities(&self) -> Vec<f64>` shall return `|a_i|²` in basis-index order.
- R4: The Python methods `circuit.statevector(*, initial_state=None)` and `circuit.probabilities(*, initial_state=None)` shall accept any 1-D array-like that NumPy can convert to `complex128`. `probabilities` returns a `float64` array of length `2^n`. Conversion failures, wrong dimensionality and every core error from R1 and R2 raise `ValueError`. The GIL is released during execution.
- R5: `_ketforge.pyi`, README, `ARCHITECTURE.md`, `LAYERS.md` and `IMPLEMENTATION_PLAN.md` shall match the code. That includes the `circuit.sample` method form and the 2.1/2.2 split. `DEC-008` records the decisions. `BL-003` and `BL-005` leave the backlog. `just check` passes.

## Decisions

- D1: Chose a separate `run_on(&mut state)` next to `run()` over `run(initial: Option<…>)`, so call sites do not have to pass `None`; both are verbs because a noun name suggests a cheap accessor. `run_on` mirrors `GateOperation::apply` (in place, `&mut StateVector`); `apply` is avoided because `Circuit::apply` was renamed to `add_gate` in `DEC-007`.
- D2 (`BL-003`): Chose to document rather than enforce `MAX_QUBITS` in `from_amplitudes`. The caller has already allocated the memory, and `run_on` bounds the run path through the circuit's validated size. A test would need an 8 GiB vector.
- D3: Chose one crate-private `INPUT_TOLERANCE = 1e-8` in `limits.rs`, shared by the unitarity and norm checks, over a second constant next to `UNITARY_TOLERANCE`.
- D4: Chose to reuse `NonFiniteValue` for amplitudes and generalise its message to "input values must be finite", over adding a new variant.
- D5: Bindings: `extract_state` copies a `PyArrayLike1<Complex64, AllowTypeChange>` into a `Vec`, maps extraction errors to `ValueError`, and calls `StateVector::from_amplitudes`. The bindings contain no maths. `probabilities` runs the circuit and calls `StateVector::probabilities` inside `py.detach`, then returns `PyArray1<f64>`.
- D6: Chose run-time `initial_state=` over a constructor argument or setter, because `Circuit` stays stateless (`DEC-006`).
- D7: Chose to expose `circuit.probabilities()` to Python rather than leave it core-only. The core needs it for sampling, and it returns half the memory of the `complex128` state.

## Open questions / risks

None.
