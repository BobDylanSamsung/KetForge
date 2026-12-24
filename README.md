# KetForge

[![CI](https://github.com/BobDylanSamsung/KetForge/actions/workflows/ci.yml/badge.svg)](https://github.com/BobDylanSamsung/KetForge/actions/workflows/ci.yml)

An educational quantum-circuit state-vector simulator: a Rust core used through a Python interface. It supports named and custom single-qubit gates, controls and SWAP on up to 28 qubits, with probabilities, seeded sampling, text diagrams, step-by-step explanations and plots.

## Setup

Requires [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/) and [just](https://just.systems), with Python 3.11 or later.

```sh
just setup
just examples   # run every example
just tutorial   # open the tutorial notebook
```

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

## Plots

`circuit.plot(...)` draws the input state, the circuit, the output state and sampled counts. Bar length is probability and colour is phase. Here a GHZ circuit starts from `|101⟩`:

![GHZ circuit with its input state, output state and sample counts](examples/ghz/ghz_overview.png)

With `explain=True` it adds each step's matrices and states:

![Bell circuit with its states, counts and step-by-step explanation](examples/bell/bell_run.png)

The [examples](examples/) produce these, and `just tutorial` opens an interactive notebook.

## Circuit builder

A browser page for building circuits by hand and watching every amplitude change, running the same Rust core. To run it, install [Node.js](https://nodejs.org) 26 or later as well as Rust and just, then:

```sh
just web-dev
```

Open <http://localhost:5173> and choose **Load an example**, or drag a gate onto a wire. The first run takes longer, because it installs the web tools. See [how to use it](docs/usage.md#circuit-builder).

![Circuit builder showing Grover's search, with the state after every gate](docs/circuit-builder.png)

## How it works

A Rust core does the numerical work, a thin PyO3 layer exposes it, and a Python package is what you import. The circuit builder runs the same core as WebAssembly. Python builds a circuit, Rust runs it in one call, and you get a state vector or counts back.

## Documentation

- [Using KetForge](docs/usage.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Contributing](CONTRIBUTING.md)
- [All documentation](docs/README.md)
