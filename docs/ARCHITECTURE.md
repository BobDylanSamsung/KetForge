# KetForge — System Architecture

**Status:** Agreed initial architecture  
**Purpose:** Document *what the system is*, component ownership, interfaces, and design decisions. Sequencing and work packages belong in [`IMPLEMENTATION_PLAN.md`](IMPLEMENTATION_PLAN.md).

## 1. Purpose and scope

KetForge is an educational quantum-circuit simulation platform. Its first objective is a correct and understandable classical state-vector simulator, implemented in Rust and used through a readable Python interface. Later areas of study may include quantum algorithms, performance engineering, and quantitative finance.

It is designed for project-based learning and a public engineering portfolio, not as a production quantum-computing service.

## 2. Logical architecture

```mermaid
flowchart TB
    U[Python: experiments, analysis, plotting] --> B[PyO3 crate: Circuit with gates, operations, run and run_steps, StateVector with probabilities and sample]
    V[Python presentation: draw, explain, plot] --> B
    B --> S[Rust core crate: Gate, StateVector, run, sample]
    S --> B
    B --> O[NumPy arrays, dicts, operation records, Python exceptions]
    O --> U
    O --> V
    T[Analytical, NumPy Kronecker and Qiskit tests] -. validate .-> B
    R[Rust unit tests] -. validate .-> S
```

Python and Rust execute **in the same process**. These are code boundaries, not services.

## 3. Component responsibilities

| Component | Owns | Does **not** own |
|---|---|---|
| Rust core crate | Gates, circuit validation, state vectors, gate application, probabilities, sampling | Python, PyO3 or NumPy types |
| PyO3 crate | The Python-facing `Circuit`, type conversion, array exchange, mapping errors to exceptions | Numerical algorithms |
| Python code | Experiments, analysis, algorithm examples; circuit diagrams, mathematical explanations and plots (§4.10) | Gate execution or sampling |
| Validation suite | Analytical assertions, NumPy reference calculation, Qiskit comparisons | Production behaviour |

The core is a separate crate with no PyO3 dependency, so the compiler enforces the boundary and the core can be tested with plain `cargo test`.

## 4. Design decisions

### 4.1 Direction

- **Simulator first.** Financial modelling is a possible later extension.
- Build a small end-to-end slice, then extend one topic at a time.
- Stay open to evolution without building speculative services or abstractions.

### 4.2 Representation and execution

- Use a **pure-state, state-vector simulator** with direct amplitude updates.
- Represent amplitudes as Rust `Complex64`: two 64-bit floats, equivalent to NumPy **`complex128`**. NumPy's `complex64` is single precision and is not used.
- Use **little-endian qubit indexing**, as Qiskit does: qubit 0 is the least-significant bit of a basis-state index.
- Write the gate kernel for any target qubit `k` in an `n`-qubit state from the start. One qubit is simply the case `n = 1`.
- Each execution is **stateless from the caller's perspective**: it starts a fresh run and returns a result.

### 4.3 Internal operation

A `Gate` is a single-qubit gate and knows nothing about where it acts. It *is* its kind; the 2x2 matrix is derived from the kind, so identity and numbers cannot disagree (`DEC-010`):

```rust
pub struct Gate(GateKind); // private field: built only through validating constructors

pub enum GateKind {
    H, X, Y, Z, S, T,
    Phase(f64), Rx(f64), Ry(f64), Rz(f64),
    Custom(UnitaryMatrix<2>),
}
```

`Gate::matrix()` computes the matrix from the kind; only `Custom` stores one. `UnitaryMatrix<const N: usize>` is a newtype around `[[Complex64; N]; N]` that can only be built through its finiteness-and-unitarity constructor or a crate-private unchecked path. `Gate::new` accepts the 2x2 array, validates it and returns a `Custom` gate; custom matrices from Python enter this way. Parameterised constructors check that θ is finite. `Gate::kind()` exposes the kind read-only. The kernel reads the matrix once per operation and never inspects the kind. Placement and controls live in a public `GateOperation`: it holds a `Gate`, a target and zero or more controls, validates them against a qubit count, and applies its control mask through a crate-private masked kernel on `StateVector`. `Circuit` stores a list of `GateOperation`s; the ten core gate methods keep target-only signatures and build operations internally, while `Circuit::add_gate(GateOperation)` validates and records a caller-built operation. `Circuit` never computes masks or branches on controls. `cx`, `cz`, `cp` and `ccx` are thin wrappers over controlled operations.

Named gates are constructors for `Gate`. CNOT is X with one control, and controlled-phase and multi-controlled Z need no new kernel. SWAP is composed from three CNOTs (`Circuit::swap`).

Introduce an `enum Op` only when a second kind of operation, such as mid-circuit measurement, is needed.

A `StateVector` owns the amplitudes and always holds exactly 2^n of them, for 1 to 28 qubits:

```rust
struct StateVector {
    amplitudes: Vec<Complex64>,
    n_qubits: usize,
}
```

`StateVector::zero(n)` builds `|0...0>`. `from_amplitudes` accepts any power-of-two length of at least 2 whose entries are finite and whose squared norm is within `1e-8` of 1; it never rescales. It does not enforce `MAX_QUBITS`, because the caller has already allocated the amplitudes (`DEC-008`). `StateVector::probabilities` returns `|a_i|^2` in basis-index order. Application goes through `GateOperation::apply`, `Circuit::run` (from `|0...0>`) or `Circuit::run_on` (in place on a supplied state, which must have the circuit's qubit count); the crate-private masked kernel updates amplitudes in place, skipping pairs whose control bits are not all 1. Mask 0 is uncontrolled. There is no public `StateVector::apply` (`DEC-005`).

### 4.4 Python boundary

- `Circuit` lives in `ketforge-core`, which owns validation and execution; the PyO3 `Circuit` only wraps it (`DEC-002`). There is one circuit representation and no serialisation layer.
- Python gate methods accept keyword-only `controls` (`Sequence[int] | None`; empty or `None` means uncontrolled) and return `self` for chaining. `cx`, `cz`, `cp` and `ccx` are thin wrappers over controlled operations, and `swap` over three CNOTs. Bindings convert qubit arguments and array-like gate matrices and build `GateOperation`s through core constructors; all validation stays in the core.
- `circuit.run(*, initial_state=None)` is the one execution method on `Circuit` and returns a `StateVector` (`DEC-006`, `DEC-008`). `initial_state` is a `StateVector` or any array-like of complex amplitudes and is never modified. There is no simulator object until there is configuration for it to hold; `Circuit` stays stateless and holds no run results.
- `ketforge.StateVector` is an immutable PyO3 wrapper over the core type. `StateVector(amplitudes)` and `StateVector.zero(n)` build one, `n_qubits` is a property, and `amplitudes()` and `probabilities()` return NumPy copies. It implements `__array__`, so NumPy functions accept it directly, plus `__len__` and a truncated `__repr__`. `sample(shots, *, seed=None)` returns counts as a `dict[str, int]`. Read-outs are methods on the state, so one run feeds many read-outs.
- A whole circuit runs in one call; Python never calls Rust per amplitude or per gate during execution.
- `run` returns a `StateVector`, its read-outs return NumPy arrays, counts are a plain `dict[str, int]`, and errors are Python exceptions.
- Release the GIL during execution.

**Why not Protobuf?** It was considered and rejected. Both languages ship together in one process, so a wire format and schema evolution add code generation and conversion without a matching benefit. If circuit interchange becomes necessary, evaluate OpenQASM first.

### 4.5 Gates and state preparation

- Provide standard named gates as methods, such as `circuit.h(0)`.
- Support arbitrary single-qubit 2×2 unitary matrices through `circuit.add_gate(matrix, target, *, controls=None)`. Accept any array-like NumPy can convert to `complex128`, validate through `Gate::new`, and never rescale input.
- Default to the initial state `|0…0⟩`; optionally accept a normalised state vector of length `2^n` through `circuit.run(initial_state=...)`.

### 4.6 Validation

- Reject invalid gates **when they are added**, so `circuit.h(5)` on a one-qubit circuit fails on that line.
- Reject out-of-range target or control qubits and coinciding qubits when a `GateOperation` or circuit call is added. Controls are validated in caller order (range, then duplicate against target and earlier controls) and kept in that order. In Python out-of-range qubits raise `IndexError` and duplicate qubits `ValueError` (`DEC-005`).
- Reject non-finite values, non-unitary matrices and unnormalised states. **Do not rescale input silently.**
- Input tolerance is `1e-8`, applied to each element of `U†U − I` and to `|‖ψ‖² − 1|`.
- The initial limit is **28 qubits** (a 4 GiB state vector). Check it before allocation and name the limit in the error. `from_amplitudes` does not enforce it, because its input is already allocated; `Circuit::run_on` is bounded by the circuit's validated size (`DEC-008`).
- Named gates skip the unitarity scan; their matrices are unitary by construction.

### 4.7 Measurement

- Rust owns probabilities and sampling. Python receives counts.
- The core `StateVector::sample` takes a caller-supplied RNG, so it stays RNG-agnostic; the bindings own seeding and build a `ChaCha8Rng` from `seed` or from OS entropy (`DEC-009`).
- Support **final measurement of all qubits only** at first.
- Count keys put **qubit 0 rightmost**, as Qiskit does.
- Use a named, portable generator (ChaCha) rather than `StdRng`, whose algorithm may change between `rand` versions. The same seed and KetForge version must reproduce the same counts.

### 4.8 Verification

- Use analytical results, a small NumPy Kronecker-product reference, and Qiskit comparisons. Qiskit is a development dependency only.
- The NumPy reference lives in the tests and becomes useful with two or more qubits. For one qubit it performs essentially the same calculation as the simulator.
- Compare amplitudes with an absolute tolerance of `1e-12` for small circuits, and document any exception. Account for global phase only where relevant.
- Test sampling with fixed seeds and statistical bounds.

### 4.9 Repository

Use one monorepo:

```text
crates/ketforge-core/   simulation core
crates/ketforge-py/     PyO3 bindings
python/ketforge/        Python package; draw.py, explain.py, plot.py for presentation
tests/                  Python, reference and end-to-end tests
examples/
docs/
```

### 4.10 Visualisation and explanation

Visualisation makes the existing simulation visible; it adds no second circuit model and does not touch the kernel (`DEC-010`).

- **Read-only introspection.** The core exposes `Circuit::operations()`, getters on `GateOperation`, and `Gate::kind()` (§4.3). Python sees `Circuit.n_qubits` and `Circuit.operations`, a list of frozen `Operation` records (`name`, `params`, `target`, `controls`, `matrix`). `name` is the Python gate method that recreates the operation, or `"custom"`.
- **Step states come from the core.** `circuit.run_steps(*, initial_state=None)` is an execution method like `run` (`DEC-008` D4). It returns a `list[StateVector]` of the initial state and the state after each operation, in one call, so each step supports the same read-out as a final state (`DEC-008` D7). It is limited to 12 qubits (`MAX_STEP_QUBITS`), checked before allocation.
- **Presentation lives in plain Python modules.** `explain` and `plot` are functions taking a circuit (`ketforge.explain(circuit)`). `ketforge.Circuit` is a thin Python subclass of the native class; it adds `__str__`, which calls `draw.render`, so `print(circuit)` shows a Unicode diagram built from a single layout (`draw.layout`), and the methods `explain`, `plot_circuit`, `plot_state`, `plot_sample` and `plot`, which delegate to the module functions and import `ketforge.plot` lazily (`DEC-012`). The native module never imports the Python package. `explain` pairs operations with step states and shows gate matrices, full-system operators and kets as text or LaTeX. `plot` draws the same layout, state probabilities and sample counts with matplotlib, and `plot.plot_run` (`Circuit.plot`) combines them with an input state and the explanation text in one figure.
- **Presentation maths is allowed, execution is not.** `explain` builds the full-system operator with `np.kron` because the tensor product is what it teaches, and tests check that the operator maps each step state to the next. `plot` computes `|a|²`. Neither module applies gates to states; execution stays in the core. A core-built operator is deferred (`BL-008`).
- **Dependencies.** Text and LaTeX output need nothing beyond NumPy; notebooks render LaTeX through MathJax. matplotlib is the optional extra `ketforge[plot]`, imported lazily, and its `savefig` provides SVG and PNG.
- **Limits.** Diagrams have no qubit limit; dense operators are shown only for up to 4 qubits (`MAX_OPERATOR_QUBITS`). The factored form is shown at any size.
- **Display order.** Qubit 0 is the top wire of a diagram, the rightmost character of a ket and the rightmost factor of a tensor product: `I ⊗ H` acts on qubit 0 of two.
- **Number formatting.** 0, ±1, ±i, ±1/√2 and π-fractions of angles are shown exactly; other values are rounded. There is no symbolic engine.

## 5. Data flow

**State vector:** Python builds a `Circuit` → `circuit.run()` makes one call into Rust → the core applies each gate to the zero state, or to a validated `initial_state` → a `StateVector` is returned, and `amplitudes()` or `probabilities()` copies the result into a NumPy array.

**Step states:** Python calls `circuit.run_steps()` → the core applies each gate to the zero state, or to a validated `initial_state`, and keeps a copy of the state after it → a list of `StateVector`s is returned for `explain` and `plot`.

**Sampling:** Python calls `circuit.run()` once → it calls `state.sample(shots, seed=seed)` on the returned `StateVector` → the bindings build a seeded RNG → the core samples the final probabilities → a dictionary of counts is returned.

## 6. Invariants

- An `n`-qubit state has `2^n` finite amplitudes and norm approximately one.
- Every gate preserves norm within numerical tolerance.
- Qubit indices are in range, and targets and controls are all distinct.
- Little-endian order is consistent across Python, Rust, count keys and tests.
- Supplying an initial state is a simulator convenience; it does not represent the cost of preparing it on hardware.
- Classical simulation results are not evidence of quantum speedups.

## 7. Deferred decisions

These are **not** commitments:

- Mid-circuit measurement and classical feed-forward. These will change execution, because shots can no longer all be sampled from one final state.
- Arbitrary multi-qubit unitary matrices.
- Noise models and density matrices.
- Circuit interchange formats.
- Alternative precision, parallel CPU execution, GPU backends, or distributed simulation.
- Persistent sessions or remote execution.
- Zero-copy input arrays.
- Any financial modelling component.
- Dependency-free SVG circuit output (`BL-007`) and a core-built full-system operator (`BL-008`).

Make these decisions when a use case arises, and record the rationale.
