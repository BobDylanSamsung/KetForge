# KetForge

[![CI](https://github.com/BobDylanSamsung/KetForge/actions/workflows/ci.yml/badge.svg)](https://github.com/BobDylanSamsung/KetForge/actions/workflows/ci.yml)

**[Try the live demo](https://bobdylansamsung.github.io/KetForge/)**: build a quantum circuit in your browser and watch its state change after every gate. There is nothing to install.

[![Circuit builder showing Grover's search, with the state after every gate](docs/circuit-builder.png)](https://bobdylansamsung.github.io/KetForge/)

KetForge is a quantum-circuit simulator with one Rust core and two front ends: a Python package and the browser app above.

- **One core, two front ends.** The same Rust code runs natively in Python through PyO3 and in the browser as WebAssembly. Tests require both to give the same states and the same seeded counts.
- **Checked against Qiskit.** Randomised circuits must match IBM's quantum library to within `1e-12`.
- **Fast for its size.** On one thread it runs a 20-qubit circuit about 4 times faster than Qiskit's built-in `Statevector`, and close to Qiskit's optimised simulator, Aer. See the [method and results](benchmarks/README.md), or run `just bench`.
- **Made for learning.** It prints circuits as text, explains each step's matrices and plots states, phases and samples.

It supports named and custom single-qubit gates, controls and SWAP on up to 28 qubits in Python, and up to 5 in the browser.

## How it works

```mermaid
flowchart LR
    P["Python package"] --> B["PyO3 bindings"] --> C["Rust core"]
    W["React and TypeScript app"] --> A["WebAssembly bindings"] --> C
```

The core does all the numerical work and knows nothing about Python or the browser. Python builds a circuit, Rust runs it in one call, and you get a state vector or counts back. [Architecture](docs/ARCHITECTURE.md) goes layer by layer, and the [decision log](docs/dev/DECISIONS.md) records why.

## Quickstart

```python
from ketforge import Circuit

circuit = Circuit(2).h(0).cx(0, 1)
print(circuit)
circuit.run().amplitudes()  # array([0.70710678+0.j, 0.        +0.j, 0.        +0.j, 0.70710678+0.j])
```

```text
q0: ─H──●─
        │
q1: ────⊕─
```

## Setup

Requires [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/) and [just](https://just.systems), with Python 3.11 or later.

```sh
just setup
just examples   # run every example
just tutorial   # open the tutorial notebook
```

To run the circuit builder locally, also install [Node.js](https://nodejs.org) 26 or later, run `just web-dev` and open <http://localhost:5173>. The first run takes longer, because it installs the web tools. See [how to use it](docs/usage.md#circuit-builder).

## Plots

`circuit.plot(...)` draws the input state, the circuit, the output state and sampled counts. Bar length is probability and colour is phase. Here a GHZ circuit starts from `|101⟩`:

![GHZ circuit with its input state, output state and sample counts](examples/ghz/ghz_overview.png)

With `explain=True` it adds each step's matrices and states:

![Bell circuit with its states, counts and step-by-step explanation](examples/bell/bell_run.png)

The [examples](examples/) produce these, and `just tutorial` opens an interactive notebook.

## Documentation

- [Using KetForge](docs/usage.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Contributing](CONTRIBUTING.md)
- [All documentation](docs/README.md)
