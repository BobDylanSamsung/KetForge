# KetForge — Implementation Plan

**Status:** Proposed incremental delivery plan  
**Architecture reference:** [`ARCHITECTURE.md`](../ARCHITECTURE.md)  
**Method:** Smallest end-to-end slice first, then one focused increment at a time. No fixed deadlines.

## 1. Principles

1. Follow the agreed architecture; do not silently change it during implementation.
2. Keep work packages small enough to understand, test and review individually.
3. For each one: **learn → design → implement → verify → explain → commit**.
4. Prefer demonstrated correctness to feature count; measure before optimising.
5. Use Claude Code as a tutor and implementation partner, not a substitute for understanding the algorithms.
6. Keep a runnable baseline and passing tests after every increment.

## 2. Roadmap

| Milestone | Outcome | Main learning focus |
|---|---|---|
| **0. Vertical slice** | A Python Hadamard circuit runs in Rust and returns a NumPy array | Build tooling, PyO3, amplitude updates |
| **1. Gates** | Named gates, custom unitaries, controls, Bell/GHZ states | Linear algebra, tensor products, entanglement |
| **2. States and sampling** | Custom initial states and seeded measurement | Born rule, sampling, floating-point behaviour |
| **3. Visualisation** | Circuit diagrams, step-by-step maths and state plots | Tensor products, state evolution, explaining results |
| **4. First release** | Polished API, examples and documentation | Usable scientific APIs, communication |
| **5. Circuit builder** | An interactive page to build circuits and watch the state evolve | WebAssembly, interference, interactive explanation |
| **6. Algorithms** | Validated introductory algorithms | Interference, oracles, algorithmic reasoning |
| **7. Performance** | Evidence-based optimisation experiments | Memory locality, profiling, concurrency |
| **8. Optional finance** | Classical baselines, then small quantum studies | Monte Carlo, pricing, amplitude estimation |

Milestones 6–8 are directional. Revisit them based on learning and measured needs.

## 3. Milestone 0 — Vertical slice

```python
from ketforge import Circuit

circuit = Circuit(1)
circuit.h(0)
state = circuit.run()
# A StateVector; np.asarray(state) is approximately [1/sqrt(2), 1/sqrt(2)], dtype complex128
```

### 0.1 Repository and tooling

- Create the core crate, PyO3 crate and Python package.
- Set up the build, formatting, linting, tests and minimal CI.
- Add a brief `CLAUDE.md` covering purpose, scope control and design-before-code.

**Done when:** a clean checkout builds an importable Python package and passes Rust and Python checks using documented commands.

### 0.2 Core kernel

- Implement `Gate`, the zero state, qubit-limit checks and the general `n`-qubit kernel for uncontrolled gates.
- Add Hadamard.
- Test every target position on small states, not only `n = 1`.

**Done when:** core tests pass with no Python dependency.

### 0.3 Python path and correctness

- Expose `Circuit` with `h` and an execution method (`statevector()` here, renamed `run()` in KET-2.1, `DEC-008`).
- Raise a clear exception immediately for an invalid qubit.
- Check values, dtype, shape and norm analytically and against Qiskit, including an asymmetric multi-qubit case that would reveal an indexing error.

**Done when:** the example runs from a clean checkout and the README explains the call path.

**Excluded:** controls, custom unitaries, sampling, GPU, cloud, dashboards and finance.

## 4. Milestone 1 — Gates

Work packages: KET-1.1 named gates, KET-1.2 controls, KET-1.3 custom unitaries and examples.

- X, Y, Z, S, T, phase and rotation gates (KET-1.1).
- Zero or more controls, with CNOT, controlled-phase and multi-controlled operations built on them (KET-1.2).
- Custom 2×2 unitaries with shape, finiteness and unitarity checks, SWAP/Bell/GHZ examples and randomised small-circuit comparisons with Qiskit (KET-1.3).

**Acceptance:** circuits agree with analytical and Qiskit results; invalid gates fail when added.

## 5. Milestone 2 — States and sampling

Work packages: KET-2.1 initial states and probabilities, KET-2.2 sampling.

- Optional initial states with length, finiteness and norm checks, through `circuit.run(initial_state=...)` (KET-2.1).
- A Python `StateVector` returned by `circuit.run()`, with `amplitudes()`, `probabilities()` and NumPy conversion (KET-2.1).
- `StateVector.sample(shots, *, seed=None)` with ChaCha-based sampling (KET-2.2).
- Count keys with qubit 0 rightmost (KET-2.2).

**Acceptance:** a seed reproduces exact counts; distributions pass statistical checks; asymmetric circuits confirm bit order.

## 6. Milestone 3 — Visualisation

Work packages KET-3.1 to KET-3.6 (`.plans/KET-3.0-visualisation-scope/`). Design in `ARCHITECTURE.md` §4.3, `DEC-010` and `DEC-012`.

| Package | Scope | Acceptance |
|---|---|---|
| KET-3.1 Introspection | `Gate(GateKind)` with derived matrix; `Circuit.n_qubits` and read-only `Circuit.operations` | Rebuilding a circuit from its operations gives the same state |
| KET-3.2 Text diagram | `str(circuit)` over a shared `draw.layout` | Diagrams of Bell, crossing controls, parameters and custom gates match exactly |
| KET-3.3 Explain | `circuit.run_steps(*, initial_state=None)` in the core; `ketforge.explain(circuit)` with matrices, tensor products and kets as text or LaTeX | Each step's operator maps its state to the next within `1e-12` |
| KET-3.4 Circuit figure | `ketforge.plot.plot_circuit` (optional `ketforge[plot]` extra) | Figure matches the layout; saves as SVG |
| KET-3.5 State and counts plots | `ketforge.plot.plot_state` and `plot_counts` | Bars are probabilities, colour is phase, labels are little-endian; counts are plotted in key order |
| KET-3.6 Circuit methods and combined figure | `Circuit.explain`, `plot_circuit`, `plot_state`, `plot_sample` and `plot` (one figure: circuit, input and output states, counts, explanation) | The input panel appears only for an `initial_state`; the explanation panel is exactly `str(explain(circuit))`; `import ketforge` does not load matplotlib |

Order: KET-3.1 first; then KET-3.2 before KET-3.4, and KET-3.3 in parallel; KET-3.5 at any point; KET-3.6 last, because it combines the others.

**Acceptance:** a Bell circuit can be drawn as text and SVG, explained step by step and plotted from one example script, combined in one figure with `circuit.plot(...)`, and the explanation operators agree with the simulator.

## 7. Milestone 4 — First release

**Status:** done (2026-12-24, KET-4.0).

- Refine the API, error messages and documentation using real examples.
- Add a tutorial notebook built on Milestone 3 and representative examples.
- Publish a clear README, architecture explanation and demonstration commands.

**Acceptance:** a new user can install KetForge, run the examples and reproduce the results.

## 8. Milestone 5 — Circuit builder

**Status:** done (2026-12-24, KET-5.7).

Work packages KET-5.1 to KET-5.7. Requirements and design in `.plans/KET-5.0-circuit-builder-scope/`, decisions in `DEC-016`.

| Package | Scope | Acceptance |
|---|---|---|
| KET-5.1 Native swap | Swap as one core operation; `Operation.targets` replaces `target` | Swap is one column in diagrams and one step in `explain` |
| KET-5.2 Core read-outs | Bloch vectors, amplitude flows | Flows sum to the next state |
| KET-5.3 WebAssembly bindings | `crates/ketforge-wasm`, the `web/` toolchain, `just web-build` and a CI job | The page's build runs the real core |
| KET-5.4 Circuit model | Editing rules, formatting, generated Python and examples, without UI | Every example matches Python: state within `1e-12`, identical seeded counts |
| KET-5.5 Circuit editor | Palette, wires, gate inspector; drag, click and keyboard | A Bell circuit can be built by dragging or by keyboard alone |
| KET-5.6 State evolution | Amplitudes and phases under each gate, amplitude flows between steps, playback | Cancellation is visible in the interference example |
| KET-5.7 Step panels and sampling | Probabilities, kets, operator, Bloch vectors, counts, Python code | The milestone acceptance below |

Order: in sequence.

**Acceptance:** a user can build a Bell circuit from an empty page, step through it and see amplitudes that match `circuit.run_steps()`; every built-in example matches its generated Python; and the site builds to static files with one documented command, checked in CI.

## 9. Milestone 6 — Algorithms

Progress through Deutsch–Jozsa, QFT, Grover's search and potentially phase estimation. The controls from Milestone 1 cover the gates needed for introductory versions.

Add circuit composition and inversion when an algorithm first needs them, not before.

**Acceptance:** several independently validated algorithms, each with a short derivation and runnable demonstration.

## 10. Milestone 7 — Performance

`just bench` is a first comparison with Qiskit (`DEC-017`). Establish repeatable benchmarks and profile real bottlenecks. Investigate memory layout and CPU parallelism when warranted; treat SIMD, GPU and alternative precision as experiments.

**Acceptance:** a documented method, reproducible data and at least one decision justified by evidence.

## 11. Milestone 8 — Optional finance

Implement classical baselines first: analytical option pricing, Monte Carlo and convergence analysis. Then examine small amplitude-estimation and payoff-encoding problems. Compare error and resource costs without implying a quantum speedup from a classical simulator.

**Acceptance:** a validated comparison with explicit assumptions and limitations.

## 12. Working with Claude Code

**Before coding**, agree on the concept, the smallest change required, the main alternatives, and the tests.

**After design review**, implement only that work package, run the relevant checks, explain key numerical operations and unfamiliar Rust features, and report limitations.

**Suggested starting instruction:**

> Read `docs/ARCHITECTURE.md` and `docs/dev/ROADMAP.md`. Work only on work package 0.1. Propose the minimal repository structure, tooling and verification commands. Explain the trade-offs and wait for approval before implementing. Do not build future milestone features.

## 13. Tracking

Use commits and tests as the record of progress. For each non-obvious decision or lesson, add a dated entry to [`DECISIONS.md`](DECISIONS.md): what was decided and why. Add deferred work to [`BACKLOG.md`](BACKLOG.md) with a trigger.

**Project success** is a portfolio-quality, independently verifiable simulator with meaningful explanations of its mathematics, numerical behaviour, architecture and performance, not merely a large collection of features.
