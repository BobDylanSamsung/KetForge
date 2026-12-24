# KetForge — Architecture

How KetForge works, from the overview down to the internals; stop wherever you have enough. For how to call it, see [`usage.md`](usage.md). For why it is built this way, see [`dev/DECISIONS.md`](dev/DECISIONS.md).

## 1. Overview

KetForge is an educational quantum-circuit state-vector simulator: a Rust core that does the numerical work, used through Python. A browser circuit builder runs the same core. It is a project for learning and a public portfolio, not a production quantum-computing service.

```mermaid
flowchart TB
    P["python/ketforge<br/>public API, diagrams, explanations, plots"] --> B["crates/ketforge-py<br/>PyO3 bindings"]
    B --> C["crates/ketforge-core<br/>Rust simulator"]
    C --> B
    B --> P
    W["web/<br/>browser circuit builder"] --> A["crates/ketforge-wasm<br/>WebAssembly bindings"]
    A --> C
    C --> A
    A --> W
    T["tests/<br/>analytical, NumPy and Qiskit checks"] -. validate .-> P
```

| Layer | What it does |
|---|---|
| Rust core | Computes all the quantum mechanics: gates, validation, state vectors, probabilities, sampling |
| PyO3 bindings | Translates between Python objects and the core |
| Python package | What you import; also draws, explains and plots circuits |
| WebAssembly bindings | Translate between JavaScript values and the core |
| Web app | A static page for building circuits and watching the state evolve |

Rust gives direct, predictable control over a large amplitude array; Python gives a readable interface with NumPy and plotting. Each front end runs in one process with the core: the layers are code boundaries, not services, and there is no serialisation between them. Dependencies point one way, so the core knows nothing about Python or the browser.

## 2. How a circuit runs

A gate method such as `circuit.h(0)` crosses into Rust, where the core validates it and records it. Nothing is computed until the circuit runs.

**State vector.** `circuit.run()` makes one call into Rust. The core starts from `|0…0⟩`, or from a validated copy of `initial_state`, applies each operation in order, and returns a `StateVector`. `amplitudes()` and `probabilities()` copy it into NumPy arrays.

**Step states.** `circuit.run_steps()` does the same but keeps a copy of the state after every operation. `explain` pairs those states with the operations.

**Sampling.** `state.sample(shots, seed=seed)` draws from the final probabilities. The bindings build a ChaCha8 generator from `seed`, or from OS entropy, and the core does the sampling. The same seed, state and KetForge version give the same counts.

Python never calls Rust per amplitude, or per gate during execution. The GIL is released while the core runs.

## 3. Conventions

- **Qubit order** is little-endian, as in Qiskit: qubit 0 is the least-significant bit of a basis-state index. It is the top wire of a diagram, the rightmost character of a ket or count key, and the rightmost factor of a tensor product, so `I ⊗ H` acts on qubit 0 of two.
- **Amplitudes** are 64-bit complex numbers: Rust `Complex64`, NumPy `complex128`.
- **Errors** originate in the core and surface as Python exceptions: an out-of-range qubit is `IndexError`, other invalid input `ValueError`.
- **Early rejection:** invalid input fails on the call that supplies it, and is never silently rescaled.
- **Tolerance:** `1e-8` for each element of `U†U − I` and for `|‖ψ‖² − 1|`.

| Limit | Value | Reason |
|---|---|---|
| Qubits in a circuit | 28 | A 28-qubit state is 4 GiB |
| Qubits for step states | 12 | One state is kept per operation |
| Qubits for dense operators in `explain` | 4 | The matrix is 2^n × 2^n |

Qubit limits are checked before allocation. A state built from your own amplitudes is not limited, because it is already allocated.

## 4. Internals

### 4.1 Rust core (`crates/ketforge-core`)

The only place that applies gates. It has no PyO3 or NumPy types, so the compiler enforces the boundary and `cargo test` exercises it alone.

| Type | Holds |
|---|---|
| `UnitaryMatrix<N>` | A matrix that can only be built by passing the finiteness and unitarity checks |
| `Gate` | A 2×2 matrix and a `GateKind` naming how it was specified; it does not know where it acts |
| `GateOperation` | A gate, a target and zero or more controls, validated against a qubit count |
| `SwapOperation` | Two distinct qubits to exchange, validated against a qubit count |
| `Operation` | An enum of the two kinds of step: `Gate(GateOperation)` or `Swap(SwapOperation)` |
| `Circuit` | A qubit count and a list of `Operation`s |
| `StateVector` | 2^n amplitudes |

Every `Gate` constructor sets both the matrix and the kind. `Gate::new` accepts any unitary 2×2 matrix, keeps it as given, and reports a named kind when it matches one within the tolerance. `==` compares matrices exactly and ignores the kind; `approx_eq` compares within the tolerance. Named gates skip the unitarity check, being unitary by construction.

One kernel applies every gate. For target qubit `k` it updates each pair of amplitudes whose indices differ only in bit `k`, in place, skipping pairs unless all control bits are 1. A control mask of 0 means uncontrolled. CNOT is X with one control, controlled-phase and multi-controlled Z need no new kernel. SWAP has its own: it exchanges the amplitudes whose two target bits differ, in one pass and without arithmetic.

Two read-outs describe a state without changing it. `StateVector::bloch_vector` gives one qubit's Bloch vector. `Operation::amplitude_flows` splits a step into the amplitude carried from each basis state to each other one, by running the same kernels on one basis state at a time. That costs one kernel run per occupied basis state, so it is separate from `Circuit::run_steps` and has the same qubit limit.

### 4.2 PyO3 bindings (`crates/ketforge-py`)

Builds the `ketforge._ketforge` extension module. It owns the Python-facing `Circuit` and `StateVector`, which wrap the core types, and `Operation`, a read-only record of one operation. It converts arguments and results, maps core errors to exceptions, releases the GIL and chooses the sampling seed. It holds no numerical algorithms.

`StateVector` is immutable. It copies amplitudes out on request and implements `__array__`, so NumPy functions accept it directly.

### 4.3 Python package (`python/ketforge`)

| Module | Does |
|---|---|
| `__init__.py` | The public API |
| `circuit.py` | `Circuit`, a subclass of the native class that adds `print` output and the `explain` and `plot_*` methods |
| `draw.py` | One layout of the circuit, rendered as text |
| `explain.py` | Gate matrices, full-system operators and kets, as text or LaTeX |
| `plot.py` | matplotlib figures, from the same layout as the text diagram |
| `_ketforge.pyi` | Type stubs for the compiled module, maintained by hand |

Presentation code may do maths such as `np.kron` and `|a|²`, but never applies gates to states. `explain` builds the full-system operator itself because the tensor product is what it teaches, which also makes it an independent check on the kernel. matplotlib is optional and imported only when you plot.

### 4.4 WebAssembly bindings (`crates/ketforge-wasm`)

Compiled for `wasm32-unknown-unknown`; `wasm-bindgen` then writes the JavaScript and TypeScript wrappers into `web/src/wasm`, which is not committed. `Circuit.runSteps()` returns a `Run`, which holds the state at every step and answers each question from it: amplitudes, Bloch vectors, amplitude flows and samples. Results are flat typed arrays, copied out of WebAssembly memory. Core errors become JavaScript `Error`s with the same text.

Sampling uses the same ChaCha8 generator as the Python bindings and always takes a seed. Like them, this layer holds no numerical algorithms.

### 4.5 Web app (`web/`)

React and TypeScript, built by Vite into static files in `web/dist`. The page loads the WebAssembly module before rendering. Browsers do not load modules from `file://`, so the files need a static host: CI publishes them to GitHub Pages from `main`.

| Module | Does |
|---|---|
| `model/` | The circuit being edited, the rules for changing it, undo, and the step being shown |
| `sim/simulate.ts` | The only caller of the core: turns a circuit into states, Bloch vectors, flows and counts |
| `format/` | Writes angles, kets, operators and the equivalent Python code |
| `examples.ts` | The built-in circuits |
| `components/` | Draws the page and turns input into edits; `layout.ts` holds the positions of columns and wires |

`App.tsx` holds all state, and components only draw it and report actions. Every change goes through `edit()` in `model/`, which ignores anything the core would reject. A change to the circuit, shots or seed runs one simulation, and every view draws that one result.

The circuit is SVG, so that its gates can take focus and be named to screen readers. The state evolution is a canvas, because it can hold thousands of shapes; `evolutionLayout.ts` decides what to draw and `drawEvolution.ts` draws it. A canvas is opaque to screen readers, so the step panels give the current step's values as text.

### 4.6 Verification

Rust tests in `crates/ketforge-core/tests/` run without Python. Python tests in `tests/` check the public API against analytical results, NumPy Kronecker products and Qiskit, which is a development dependency only. Amplitudes agree within `1e-12` for small circuits; sampling is tested with fixed seeds and statistical bounds. Vitest checks the WebAssembly bindings by running the real module in Node. `web/parity` runs the Python code that the web app generates and requires the same state at every step and the same seeded counts. The Gherkin features in `web/e2e` run the built page in Chromium, with Cucumber.js and Playwright.

## 5. Invariants

- An n-qubit state has 2^n finite amplitudes and a norm of approximately one.
- Every gate preserves the norm within numerical tolerance.
- Qubit indices are in range, and the target and controls of an operation are all distinct.
- Little-endian order is the same in Python, Rust, count keys and tests.
- Supplying an initial state is a simulator convenience; it does not represent the cost of preparing it on hardware.
- Results from a classical simulation are not evidence of quantum speedups.
