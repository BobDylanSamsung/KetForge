# KetForge — Implementation Plan

**Status:** Proposed incremental delivery plan  
**Architecture reference:** [`ARCHITECTURE.md`](ARCHITECTURE.md)  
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
| **3. First release** | Polished API, examples and documentation | Usable scientific APIs, communication |
| **4. Algorithms** | Validated introductory algorithms | Interference, oracles, algorithmic reasoning |
| **5. Performance** | Evidence-based optimisation experiments | Memory locality, profiling, concurrency |
| **6. Optional finance** | Classical baselines, then small quantum studies | Monte Carlo, pricing, amplitude estimation |

Milestones 4–6 are directional. Revisit them based on learning and measured needs.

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

## 6. Milestone 3 — First release

- Refine the API, error messages and documentation using real examples.
- Add representative notebooks and simple plots.
- Publish a clear README, architecture explanation and demonstration commands.

**Acceptance:** a new user can install KetForge, run the examples and reproduce the results.

## 7. Milestone 4 — Algorithms

Progress through Deutsch–Jozsa, QFT, Grover's search and potentially phase estimation. The controls from Milestone 1 cover the gates needed for introductory versions.

Add circuit composition and inversion when an algorithm first needs them, not before.

**Acceptance:** several independently validated algorithms, each with a short derivation and runnable demonstration.

## 8. Milestone 5 — Performance

Establish repeatable benchmarks and profile real bottlenecks. Investigate memory layout and CPU parallelism when warranted; treat SIMD, GPU and alternative precision as experiments.

**Acceptance:** a documented method, reproducible data and at least one decision justified by evidence.

## 9. Milestone 6 — Optional finance

Implement classical baselines first: analytical option pricing, Monte Carlo and convergence analysis. Then examine small amplitude-estimation and payoff-encoding problems. Compare error and resource costs without implying a quantum speedup from a classical simulator.

**Acceptance:** a validated comparison with explicit assumptions and limitations.

## 10. Working with Claude Code

**Before coding**, agree on the concept, the smallest change required, the main alternatives, and the tests.

**After design review**, implement only that work package, run the relevant checks, explain key numerical operations and unfamiliar Rust features, and report limitations.

**Suggested starting instruction:**

> Read `ARCHITECTURE.md` and `IMPLEMENTATION_PLAN.md`. Work only on work package 0.1. Propose the minimal repository structure, tooling and verification commands. Explain the trade-offs and wait for approval before implementing. Do not build future milestone features.

## 11. Tracking

Use commits and tests as the record of progress. For each non-obvious decision or lesson, add a dated entry to `docs/DECISIONS.md`: what was decided and why. Add deferred work to `docs/BACKLOG.md` with a trigger.

**Project success** is a portfolio-quality, independently verifiable simulator with meaningful explanations of its mathematics, numerical behaviour, architecture and performance, not merely a large collection of features.
