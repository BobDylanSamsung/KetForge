# KetForge — Layers

**Reference:** [`ARCHITECTURE.md`](ARCHITECTURE.md) for design decisions, [`IMPLEMENTATION_PLAN.md`](IMPLEMENTATION_PLAN.md) for sequencing.

This document explains each layer of the repository, why it exists and how the layers talk to each other. Some behaviour described here is the target design; the current code supports `Circuit` with named single-qubit gates, optional controls, custom 2x2 unitary matrices via `add_gate`, controlled gates `cx`, `cz`, `cp`, `ccx`, `swap`, `circuit.run(initial_state=...)` returning a `StateVector` with `amplitudes()`, `probabilities()` and `sample(shots, *, seed=None)`, `circuit.run_steps(initial_state=...)` returning the state before and after each operation, `ketforge.explain(circuit)`, text circuit diagrams via `print(circuit)`, matplotlib figures of circuits, states and sample counts in `ketforge.plot` (optional `ketforge[plot]` extra) with matching `Circuit` methods, and Bell/GHZ examples.

## Overview

```mermaid
flowchart TB
    P["python/ketforge<br/>Python package"] --> B["crates/ketforge-py<br/>PyO3 bindings"]
    B --> C["crates/ketforge-core<br/>Rust core"]
    C --> B
    B --> P
    T["tests/<br/>validation suite"] -. exercises .-> P
```

Everything runs in one process. The layers are code boundaries, not services. Dependencies point one way: Python depends on the bindings, and the bindings depend on the core. The core knows nothing about the layers above it.

## Layer 1: Rust core (`crates/ketforge-core`)

**Purpose:** the simulator. It is the only place where quantum mechanics is computed.

**Owns:**
- Gates as a 2×2 matrix and `GateOperation` as a validated gate on a target with zero or more controls; the operation owns control-mask application.
- Circuit validation: qubit ranges, distinct targets and controls, unitarity, the qubit limit.
- SWAP composed from three CNOT operations; no separate SWAP kernel.
- The state vector and the crate-private masked kernel that applies a gate operation to any target qubit.
- Probabilities and sampling from a caller-supplied RNG.

**Does not own:** Python, PyO3 or NumPy types. It is a plain Rust library so the compiler enforces the boundary and `cargo test` can exercise it alone.

**Errors:** it returns Rust error types. It does not know how Python represents them.

## Layer 2: PyO3 bindings (`crates/ketforge-py`)

**Purpose:** the translation layer between Python objects and the core.

**Owns:**
- The Python-facing `Circuit` class, which wraps the core's circuit representation.
- Conversion of arguments in, including `controls` to qubit indices and array-like gate matrices to 2x2 `Complex64` entries, and construction of `GateOperation`s through core constructors, and of results out (a `StateVector` wrapper whose read-outs are NumPy `complex128` and `float64` arrays, counts as `dict[str, int]`).
- Mapping core errors to Python exceptions, so `circuit.h(5)` on a one-qubit circuit fails on that line.
- Releasing the GIL while the core runs.

**Does not own:** numerical algorithms. If a binding function contains maths, it belongs in the core.

**Compiled output:** the crate builds the extension module `ketforge._ketforge`, which `maturin` places inside the Python package.

## Layer 3: Python package (`python/ketforge`)

**Purpose:** the interface users import, and the place for experiments and examples.

**Owns:**
- The public API, re-exported from `ketforge._ketforge` in `__init__.py`.
- Type stubs: `_ketforge.pyi` describes the compiled module for mypy, and `py.typed` marks the package as typed.
- Presentation (Milestone 3, `ARCHITECTURE.md` §4.10): `draw` (text circuit diagrams), `explain` (gate matrices, tensor-product operators and kets as text or LaTeX) and `plot` (matplotlib circuit figures, state plots, count plots and the combined `plot_run` figure, optional `ketforge[plot]` extra). The Python `Circuit` exposes them as the methods `explain`, `plot_circuit`, `plot_state`, `plot_sample` and `plot`. These may do presentation maths such as `np.kron` and `|a|²`, but never apply gates to states.
- Later: analysis helpers and algorithm examples built on the simulator.

**Does not own:** gate execution or sampling. Python never loops over amplitudes or gates; it makes one call per run.

**Maintenance rule:** when a method or function is added to or changed in `ketforge-py`, update `_ketforge.pyi` by hand. mypy cannot see inside the compiled module.

## Layer 4: Validation (`tests/`, plus unit tests in each crate)

**Purpose:** show the simulator is correct, independently of its own code.

- **Rust tests** live in `crates/ketforge-core/tests/` (plus unit tests inside the crate where needed) and run with `cargo test`, with no Python involved.
- **Python tests** in `tests/` check results through the public API against analytical answers and Qiskit (a development dependency only).

Production code never depends on this layer.

## How the layers communicate

**State vector**

1. Python builds a `Circuit` by calling methods such as `circuit.h(0)` or `circuit.x(1, controls=[0])`. Each call crosses into Rust once, and the core validates it immediately.
2. `circuit.run(initial_state=...)` makes one call into the bindings. A supplied `StateVector` is cloned and an array-like is validated through `StateVector::from_amplitudes`, so Python's original is never modified.
3. The bindings pass the circuit to the core, which applies each `GateOperation` in order (`Circuit::run`, or `Circuit::run_on` for a supplied state).
4. The core returns the final state, and the bindings wrap it in a `StateVector`. `amplitudes()` and `probabilities()` copy it into NumPy arrays on request.

**Custom gate and SWAP**

1. `circuit.add_gate(matrix, target, controls=...)` enters the bindings, which extract any array-like NumPy can convert to `complex128`, check the 2x2 shape and copy the four entries. `Gate::new` validates finiteness and unitarity; `GateOperation::new` or `GateOperation::controlled` validates placement; core `Circuit::add_gate` appends the operation. Invalid input raises `ValueError` and leaves the circuit unchanged.
2. `circuit.swap(target1, target2)` calls core `Circuit::swap`, which appends three CNOT `GateOperation`s; there is no separate SWAP kernel.

**Sampling** follows the same path: Python calls `circuit.run()` once, then `state.sample(shots, seed=seed)` on the result; the bindings own seeding and build a ChaCha8 generator from `seed` or OS entropy, the core samples the final probabilities with it, and the bindings return a dictionary of counts with qubit 0 as the rightmost character.

**Step states and explanation**

1. `circuit.run_steps(initial_state=...)` resolves `initial_state` exactly as `run` does (one shared helper in the bindings) and makes one call into the core.
2. Core `Circuit::run_steps` or `run_steps_from` first checks `MAX_STEP_QUBITS` (12), before any state is allocated, then applies each `GateOperation` to one working state and pushes a clone after each, so the result holds the initial state and one state per operation.
3. The bindings wrap each core state in a `StateVector` and return the list.
4. `ketforge.explain(circuit)` pairs each `Operation` with its before and after states and builds the full-system operator with `np.kron` (dense up to 4 qubits, factored form beyond). It never applies gates to states; tests check that each operator maps its step state to the next.

**Conventions shared by all layers**
- Qubit 0 is the least-significant bit of a basis-state index (little-endian, as in Qiskit).
- Amplitudes are 64-bit complex numbers: Rust `Complex64`, NumPy `complex128`.
- Errors originate in the core, and the bindings surface them as Python exceptions.
- No serialisation layer exists. There is one circuit representation, owned by Rust.

## Build and tooling

| Concern | Tool |
|---|---|
| Rust build, format, lint, test | `cargo`, `rustfmt`, `clippy` |
| Building the extension into Python | `maturin` (via `uv run maturin develop`) |
| Python environment and dependencies | `uv`, with the dev group in `pyproject.toml` |
| Python format, lint, types, tests | `ruff`, `mypy`, `pytest` |
| Running everything | `just check` (see the `justfile`) |
