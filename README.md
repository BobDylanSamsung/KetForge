# KetForge

[![CI](https://github.com/BobDylanSamsung/KetForge/actions/workflows/ci.yml/badge.svg)](https://github.com/BobDylanSamsung/KetForge/actions/workflows/ci.yml)

**[Try the live demo](https://bobdylansamsung.github.io/KetForge/)**: build a quantum circuit in your browser and watch its state change after every gate. There is nothing to install.

[![Circuit builder showing Grover's search, with the state after every gate](docs/circuit-builder.png)](https://bobdylansamsung.github.io/KetForge/)

## Why I built this

I studied maths and have always enjoyed physics. The quantum world is strange but real, and that intrigues me. It's completely counter-intuitive, and yet mathematics explains it so well.

I also think the algorithms are really interesting, but I never felt like I properly grasped them, especially the phase. I struggled to picture how the state evolves as it moves through a circuit, and the more complex the circuit got, the more it became a "trust me bro".

So I built a tool to bridge that gap, for myself and for anyone else learning this. KetForge simulates a circuit and keeps the state after every gate, so you can step through an algorithm and watch amplitudes split, change phase and cancel out. Each qubit also gets its own Bloch sphere, with an arrow that moves as you step. That's what made phase make sense to me: a phase gate swings the arrow around the vertical axis. When qubits become entangled, their arrows shrink.

It was mostly a learning project, and that includes the language. I chose Rust partly because it's fast and suits the job, and partly because I wanted to build experience with it.

**Where AI came in:** I wrote the Rust core myself. The front end, the bindings and the plotting were built using Claude Code, with me guiding the layout of the plots. I reviewed all the code that went into the repo.

## How it works

All the quantum maths lives in that one Rust core. Python uses it through PyO3, and the browser app runs the same code as WebAssembly, so there's only one simulator to get right.

```mermaid
flowchart LR
    P["Python package"] --> B["PyO3 bindings"] --> C["Rust core"]
    W["React and TypeScript app"] --> A["WebAssembly bindings"] --> C
```

**Is it right?** You don't have to trust me, bro. Randomised circuits have to match Qiskit, IBM's quantum library, to within `1e-12`. The Python and browser versions also have to agree with each other.

**Is it fast?** On one thread, a 20-qubit circuit runs about 4 times faster than Qiskit's built-in `Statevector`, and close to its optimised simulator, Aer. By 22 qubits, Aer pulls ahead. See the [method and results](benchmarks/README.md), or run `just bench`.

It handles up to 28 qubits in Python and 5 in the browser. The [architecture guide](docs/ARCHITECTURE.md) goes layer by layer, and the [decision log](docs/dev/DECISIONS.md) records why things are the way they are.

## Try it in Python

Here's a Bell pair, the "hello world" of entanglement:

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

You'll need [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/) and [just](https://just.systems), with Python 3.11 or later.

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
