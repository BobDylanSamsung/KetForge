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

## DEC-007: Custom gates, SWAP and randomised checks (2026-12-21, KET-1.3)

- D1: Python `Circuit.add_gate(matrix, target, *, controls=None)` validates through `Gate::new`; the bindings only convert the array and map errors, with no maths.
- D2: `add_gate` accepts any array-like NumPy can convert to `complex128`, copies four entries into `[[Complex64; 2]; 2]` and never rescales. Wrong shape or dimensionality, conversion failure, non-finite entry or non-unitary matrix raises `ValueError` and leaves the circuit unchanged. `extract_2x2` takes `&Bound<PyAny>`, extracts `PyArrayLike2<Complex64, AllowTypeChange>` and maps NumPy extraction errors (including `TypeError` for wrong dimensionality) to `ValueError`. The pyo3 `num-complex` feature is enabled for `Complex64` extraction.
- D3: Core `Circuit::apply(GateOperation)` is renamed to `Circuit::add_gate(GateOperation)`, superseding the name in `DEC-005`; behaviour is unchanged. Named gate methods and the controlled gate methods keep their names and signatures.
- D4: Core `Circuit::swap(target1, target2)` composes `cx(target1, target2)`, `cx(target2, target1)`, `cx(target1, target2)`; the Python method returns `self`. No new gate matrix or kernel.
- D5: `add_gate` and `swap` live in the existing single `#[pymethods]` block inside `circuit_methods!`; PyO3 `multiple-pymethods` remains disabled (`DEC-006` records the `statevector()` method).
- D6: Randomised tests in `tests/test_random_circuits.py` use seeded stdlib `random.Random`, 12 circuits (three per qubit count 1 to 4), five operations per circuit covering fixed, parametrised, custom and, when qubits allow, controlled gates generated through `controls=`; `cx`, `cz`, `cp` and `ccx` remain covered by `tests/test_controls.py`. Custom matrices use the `unitary_2x2` three-angle unitary parameterisation; Qiskit uses `UnitaryGate` and `.control(k, annotated=False)`.
- No backlog entry is closed; `BL-004` (multi-target unitaries) remains unscheduled.

## DEC-008: Initial states, `StateVector` and `run` (2026-12-21, KET-2.1)

- D1: `StateVector::from_amplitudes` rejects non-finite entries with `NonFiniteValue` and a squared norm further than `1e-8` from 1 with `NotNormalised`, after the length check. It never rescales. `NonFiniteValue` now reads "input values must be finite" because matrices and states share it. Closes `BL-005`.
- D2: `from_amplitudes` does not enforce `MAX_QUBITS`: the caller has already allocated the amplitudes, and execution is bounded by the circuit's validated size. Closes `BL-003`.
- D3: `UNITARY_TOLERANCE` becomes the crate-private `INPUT_TOLERANCE = 1e-8` in `limits.rs`, shared by the unitarity and norm checks.
- D4: Core `Circuit::statevector()` is renamed `Circuit::run()`, and `Circuit::run_on(&self, state: &mut StateVector) -> Result<(), Error>` runs the circuit in place on a supplied state, returning `StateSizeMismatch { expected, actual }` and leaving the state unchanged when the qubit counts differ. Core execution methods are verbs because a noun name suggests a cheap accessor; `apply` is avoided because `Circuit::apply` was renamed `add_gate` in `DEC-007`. The Python `circuit.statevector()` was replaced by `circuit.run()` in D6.
- D5: `StateVector::probabilities(&self) -> Vec<f64>` returns the squared magnitudes in basis-index order.
- D6: Python `Circuit.run(*, initial_state=None) -> StateVector` is the single execution method and replaces `Circuit.statevector()`, which is removed. `initial_state` is a `StateVector` or any array-like NumPy can convert to `complex128`; it is validated through `from_amplitudes` and never modified. This supersedes the method list in `DEC-006`; `Circuit` stays stateless.
- D7: Execution and read-out are separate. `run` executes once and returns a `StateVector`; `probabilities()` and, in KET-2.2, `sample` are methods on the state, so one run feeds many read-outs. This replaces the planned `Circuit.probabilities()` and `Circuit.sample()`.
- D8: `StateVector` is a frozen PyO3 `#[pyclass]` over the core type, not a pydantic `BaseModel`: it owns the Rust buffer and validates in the core, with no second validator, copy or dependency. `n_qubits` is a property; `amplitudes()` and `probabilities()` are methods because they allocate `2^n`-element arrays.
- D9: `StateVector` implements `__array__(dtype=None, copy=None)`, so NumPy functions accept it without `.amplitudes()`; `copy=False` raises `ValueError` because the amplitudes are always copied. `__repr__` shows at most 8 amplitudes so printing a large state is cheap.

## DEC-009: Sampling (2026-12-23, KET-2.2)

- D1: Core `StateVector::sample<R: rand_core::Rng + ?Sized>(&self, shots: usize, rng: &mut R) -> Result<BTreeMap<usize, usize>, Error>` takes a caller-supplied RNG rather than a seed, so the core depends only on `rand_core` and future random features can share one stream. The bindings own the seeding policy.
- D2: The bindings use `rand_chacha::ChaCha8Rng` (`seed_from_u64`, or `try_from_rng(&mut getrandom::SysRng)` when no seed is given) rather than `StdRng`, whose algorithm may change between `rand` versions. The same seed, state and KetForge version reproduce the same counts.
- D3: Sampling is inverse-CDF: build the cumulative probabilities once, then per shot draw `u = (next_u64() >> 11) * 2^-53 * total` and take `partition_point(|c| c <= u)`. The core does the `u64` to `f64` conversion itself so counts do not depend on `rand` distribution code. Scaling by `total` absorbs the `1e-8` norm drift `from_amplitudes` allows; `<=` skips zero-probability indices; exactly one `u64` is drawn per shot.
- D4: Counts are a sparse, ordered `BTreeMap<usize, usize>` keyed by basis index. The bindings format keys as zero-padded binary strings of width `n_qubits`, which puts qubit 0 rightmost, and return a `dict[str, int]` in ascending index order.
- D5: `shots == 0` is `Error::InvalidShots`. The bindings take `shots` as `isize` and map negatives to 0, so they also raise `ValueError` rather than `OverflowError`.
- D6: Python `StateVector.sample(shots, *, seed=None)` has a keyword-only `seed`, matching `controls=` and `initial_state=`. Out-of-range seeds raise PyO3's `OverflowError`. This completes the read-out split in `DEC-008` D7: sampling is a method on the state, not on `Circuit`.

## DEC-010: Visualisation and explanation (2026-12-21, KET-3.0)

Milestone 3 adds diagrams, step-by-step explanations and plots without a second circuit model or kernel changes. Details in `.plans/KET-3.0-visualisation-scope/spec.md`.

- D1: A gate records its `GateKind` (`H | X | Y | Z | S | T | Phase(θ) | Rx(θ) | Ry(θ) | Rz(θ) | Custom(UnitaryMatrix<2>)`) beside its matrix, so diagrams and explanations can name it; every constructor sets both. `Gate::new` keeps the matrix as given and reports a named kind when it matches one within the input tolerance; `phase(π/2)` and `phase(π/4)` report `S` and `T`. `==` compares matrices exactly and ignores the kind; `approx_eq` compares within the input tolerance. `kind()` records how a gate was specified. Supersedes "matrix only" in `DEC-001`; θ finiteness checks stay in the constructors.
- D2: Presentation maths (`np.kron`, `|a|²`, number formatting) is allowed in `ketforge.explain` and `ketforge.plot`, never on the execution path. The full-system operator is built with `np.kron` because the tensor product is what the explanation teaches, and it checks the simulator independently. A core-built operator is `BL-008`.
- D3: Output is text and LaTeX strings with no new runtime dependency, plus optional matplotlib figures (`ketforge[plot]`). One layout (`draw.layout`) feeds the text and matplotlib renderers; SVG and PNG come from `savefig`. Dependency-free SVG is `BL-007`.
- D4: Presentation is plain modules `draw.py`, `explain.py` and `plot.py` in `ketforge`, with `explain` and `plot` exposed as functions taking a circuit. `ketforge.Circuit` is a thin Python subclass of the native class whose only addition is `__str__`, which calls `draw.render`, so `print(circuit)` shows the diagram and the native module never imports the Python package; there is no public `draw` function.
- D5: Per-step states come from one core call, `circuit.run_steps(*, initial_state=None) -> list[StateVector]`, an execution method named as a verb beside `run` (`DEC-008` D4), with read-out on each returned state (`DEC-008` D7). Core `Circuit::run_steps()` and `run_steps_from(&StateVector)` mirror `run` and `run_on`. Limits: 12 qubits for step states (`MAX_STEP_QUBITS`, reusing `Error::TooManyQubits`), 4 qubits for dense operators, none for diagrams.
- D6: Visualisation is Milestone 3; the first release becomes Milestone 4 and later milestones shift by one.
- D7: Milestone 2 features are visualised in Milestone 3: `run_steps` and `explain` accept `initial_state`, and `plot.plot_counts` draws `StateVector.sample` output.

## DEC-011: Draw and Circuit import direction (2026-12-24)

- D1: `draw.py` imports `Circuit` only for annotations, under `TYPE_CHECKING` with `from __future__ import annotations`, so `circuit.py` imports `render` at module top. This removes the `circuit` <-> `draw` import cycle that previously forced a function-local import in `Circuit.__str__`. `DEC-010` D4 is unchanged.

## DEC-012: Circuit methods and the combined figure (2026-12-24, KET-3.6)

Details in `.plans/KET-3.0-visualisation-scope/spec.md` (R8 to R15, D10 to D14). Supersedes `DEC-010` D4 and D8 on "module functions over `Circuit` methods"; the obstacle they gave (a PyO3 class calling back into Python) was removed by the Python `Circuit` subclass.

- D1: `ketforge.Circuit` gains `explain`, `plot_circuit`, `plot_state`, `plot_sample` and `plot`, which delegate to the module functions (`ketforge.explain`, `plot.plot_circuit`, `plot_state`, `plot_counts`, `plot_run`). The functions stay public: `plot_state` and `plot_counts` take a state or counts, not a circuit.
- D2: The figure method is `plot_circuit`, not `draw`; `str(circuit)` remains the text diagram.
- D3: `plot.plot_run(circuit, *, initial_state=None, shots=None, seed=None, explain=False) -> Figure` draws the circuit, the output state (with an input state beside it when `initial_state` is given), counts when `shots` is given and the explanation text when `explain` is true, with one shared phase colourbar.
- D4: `seed` without `shots` raises `ValueError` rather than being ignored.
- D5: The plot methods import `ketforge.plot` inside the method body, so `import ketforge` and `Circuit.explain` do not import matplotlib.
- D6: `plot_run` and `Circuit.plot` take `layout="horizontal"` (default: input, circuit and output side by side, horizontal bars with kets on the y axis) or `"vertical"` (circuit above input and output, which share one probability axis). `plot_counts` shows every basis state, zero when unobserved, and basis labels are kets.

## DEC-013: Documentation split by reader (2026-12-24, KET-4.0)

- D1: `README.md`, `docs/usage.md` and `docs/ARCHITECTURE.md` are for users; `CONTRIBUTING.md` and `docs/dev/` are for developers.
- D2: `LAYERS.md` is merged into `ARCHITECTURE.md`, which stays outside `docs/dev/` because users of an educational simulator read it too.
- D3: `ARCHITECTURE.md` describes the system as it is. Reasons belong in this file, deferred work in `BACKLOG.md`, and API detail in `usage.md`.
- D4: `IMPLEMENTATION_PLAN.md` is renamed `docs/dev/ROADMAP.md`; `DECISIONS.md` and `BACKLOG.md` move to `docs/dev/`. Earlier entries keep their old paths and section numbers.

## DEC-014: Python 3.11 minimum (2026-12-24, KET-4.0)

`requires-python` is `>=3.11`, up from 3.10. On 3.10 the type stubs failed to check (`typing.Self`) and an older matplotlib rendered different example figures.

## DEC-015: Founding choices (recorded 2026-12-24)

Choices made in the initial architecture, moved here from it.

- D1: A pure-state, state-vector simulator with direct amplitude updates, for correctness that is easy to understand and check.
- D2: The core is a separate crate without PyO3, so the compiler enforces the boundary and it can be tested with `cargo test`.
- D3: No Protobuf or other wire format: both languages ship together in one process, so schema evolution and conversion add work without benefit.
- D4: One monorepo.
- D5: Little-endian qubit order and qubit 0 rightmost, to match Qiskit, which the tests compare against.

## DEC-016: Circuit builder and native swap (2026-12-24, KET-5.0)

Milestone 5 adds an interactive page that runs `ketforge-core` in the browser. Later milestones shift by one. Details in `.plans/KET-5.0-circuit-builder-scope/spec.md`.

- D1: `crates/ketforge-wasm` is a second binding crate beside `ketforge-py`. It converts types only and seeds ChaCha8 the same way. It uses `wasm-bindgen`, with the CLI pinned to the crate version.
- D2: The page is React, TypeScript and Vite in `web/`, with few other dependencies. It builds to static files and needs no backend.
- D3: Everything numerical comes from the core, including Bloch vectors and how each amplitude contributes to the next state, so there is no second simulator.
- D4: The core records `enum Operation { Gate(GateOperation), Swap(SwapOperation) }`, and swap gets its own one-pass kernel. Python's `Operation.target` becomes `targets`, a breaking change. Supersedes `DEC-007` D4 (swap as three CNOTs).
- D5: The core keeps the standard library's sine and cosine. Native and WebAssembly builds can differ in the last bit of an amplitude, but that changes a seeded count only if a draw lands in a gap of about 1e-16, which does not justify a shared `libm` dependency.
- D6: Display formatting (angles, kets, factored operators) is ported to TypeScript rather than moved into Rust. Small differences in text are acceptable; the numbers come from the shared core, and the generated Python is checked by running it.
- D7: The circuit is drawn as SVG and the state evolution on Canvas, because the evolution view can hold thousands of shapes that must redraw while an angle is dragged.

## DEC-017: Published circuit builder and first benchmark (2026-12-24)

- D1: The circuit builder is published on GitHub Pages by the CI workflow. The `deploy` job runs only on `main`, after every check passes, and publishes the files the `web` job tested instead of building them again. Closes `BL-021`.
- D2: The page opens with Grover's search instead of an empty circuit, so a first-time visitor sees a finished algorithm. Clear empties it.
- D3: `just bench` compares one circuit with Qiskit `Statevector` and single-threaded Aer, ahead of Milestone 7, so the README's speed claim can be reproduced. It is not a CI gate, because shared runners are too noisy. Aer is in its own `bench` dependency group, so `just setup` does not install it.
