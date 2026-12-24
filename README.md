# KetForge

[![CI](https://github.com/BobDylanSamsung/KetForge/actions/workflows/ci.yml/badge.svg)](https://github.com/BobDylanSamsung/KetForge/actions/workflows/ci.yml)

An educational quantum-circuit state-vector simulator: a Rust core used through a Python interface. It supports named and custom single-qubit gates, controls and SWAP on up to 28 qubits, with probabilities, seeded sampling, text diagrams, step-by-step explanations and plots.

## Setup

Requires [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/) and [just](https://just.systems), with Python 3.11 or later.

```sh
just setup
uv run python examples/bell/bell.py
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

## How it works

A Rust core does the numerical work, a thin PyO3 layer exposes it, and a Python package is what you import. Python builds a circuit, Rust runs it in one call, and you get a state vector or counts back.

## Documentation

- [Using KetForge](docs/usage.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Contributing](CONTRIBUTING.md)
- [All documentation](docs/README.md)
