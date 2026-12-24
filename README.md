# KetForge

[![CI](https://github.com/BobDylanSamsung/KetForge/actions/workflows/ci.yml/badge.svg)](https://github.com/BobDylanSamsung/KetForge/actions/workflows/ci.yml)

An educational quantum-circuit state-vector simulator. The simulation core is written in Rust and used through a Python interface. See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) and [`docs/IMPLEMENTATION_PLAN.md`](docs/IMPLEMENTATION_PLAN.md).

The simulator currently supports named single-qubit gates, optional controls, custom 2x2 unitary matrices, controlled gates and SWAP on up to 28 qubits, and returns the final state as a `StateVector`, with probabilities and seeded sampling, optionally starting from a custom initial state. Algorithms follow the plan.

## Setup

Requires [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/) and [just](https://just.systems).

```sh
just setup
uv run python examples/hadamard/hadamard.py
uv run python examples/bell/bell.py
uv run python examples/ghz/ghz.py
```

```python
from ketforge import Circuit

circuit = Circuit(1)
circuit.h(0)
circuit.run().amplitudes()  # array([0.70710678+0.j, 0.70710678+0.j]), dtype complex128
```

Available gates: `h`, `x`, `y`, `z`, `s`, `t` take a target; `phase(target, theta)`, `rx(target, theta)`, `ry(target, theta)` and `rz(target, theta)` take a target and an angle. Every gate method accepts keyword-only `controls` (a sequence of qubit indices; empty or `None` means none), for example `circuit.x(1, controls=[0])`. Controlled wrappers are `cx(control, target)`, `cz(control, target)`, `cp(control, target, theta)` and `ccx(control1, control2, target)`. Every gate method returns the circuit, so calls chain: `circuit.h(0).x(1)`. `circuit.run()` runs the circuit and returns a `StateVector`; `.amplitudes()` or `np.asarray(...)` gives the `complex128` NumPy array.

`circuit.n_qubits` is the qubit count. `circuit.operations` lists the recorded gates as read-only `Operation` objects with `name` (the `Circuit` method that rebuilds it, or `"custom"`), `params`, `target`, `controls` and `matrix`; `cx`, `cz`, `cp` and `ccx` appear as `x`, `z` and `phase` with controls, and `swap` as three `x` operations.

## Visualising circuits

`print(circuit)` draws the circuit as text, with qubit 0 on the top wire and one column per operation:

```python
print(Circuit(2).h(0).cx(0, 1))
```

```text
q0: ─H──●─
        │
q1: ────⊕─
```

Parameters are shown as multiples of π where they are exact (`Rx(π/2)`). Custom gates are labelled `U1`, `U2` … in order of first appearance, with a legend of their matrices under the diagram. `swap` appears as its three CNOTs.

`circuit.run(initial_state=None)` returns a `StateVector`. `initial_state` may be a `StateVector` or any array-like of complex amplitudes that is normalised within `1e-8`; it is validated, never rescaled and never modified, and a wrong length, qubit count or norm raises `ValueError`. A `StateVector` offers `n_qubits`, `amplitudes()` and `probabilities()` (NumPy copies), and works directly with NumPy functions such as `np.abs(state)`. You can also build one with `StateVector(amplitudes)` or `StateVector.zero(n_qubits)`.

```python
state = Circuit(2).h(0).cx(0, 1).run()
state.probabilities()  # array([0.5, 0. , 0. , 0.5])
flipped = Circuit(1).x(0).run(initial_state=[0, 1])
flipped.amplitudes()  # array([1.+0.j, 0.+0.j]): X flips |1> to |0>
```

`state.sample(shots, *, seed=None)` measures every qubit `shots` times and returns a `dict[str, int]` of bitstring counts with qubit 0 rightmost, in ascending basis-index order. The same integer `seed`, state and KetForge version give identical counts; `seed=None` draws from OS entropy. `shots` must be at least 1 or `ValueError` is raised.

```python
state = Circuit(2).h(0).cx(0, 1).run()
state.sample(1000, seed=7)  # {'00': ..., '11': ...}, only the Bell outcomes appear
```

Custom single-qubit gates are added with `circuit.add_gate(matrix, target)` (keyword-only `controls` accepted). `matrix` may be any array-like NumPy can convert to `complex128`; it must be 2x2, finite and unitary within `1e-8`. A wrong shape or dimensionality, conversion failure, non-finite entry or non-unitary matrix raises `ValueError` on the call and leaves the circuit unchanged; input is never rescaled. `circuit.swap(target1, target2)` swaps two qubits, built from three CNOT gates.

Qubit 0 is the least-significant bit of a basis-state index, as in Qiskit. An out-of-range target or control raises `IndexError` on the call that causes it, so `circuit.h(5)` on a one-qubit circuit fails on that line. A duplicate qubit among target and controls raises `ValueError`, as do non-finite angles and invalid custom gate matrices.

To get a figure instead, install the optional plotting extra (`pip install 'ketforge[plot]'`) and use `ketforge.plot`. It draws the same layout as the text diagram and returns a matplotlib `Axes`, so `savefig` writes SVG or PNG:

```python
from ketforge.plot import plot_circuit

ax = plot_circuit(Circuit(2).h(0).cx(0, 1))
ax.figure.savefig("bell.svg")
```

The same figure is one method away on any circuit: `circuit.plot_circuit()`. For the state after the circuit, `circuit.plot_state(initial_state=None)` draws the output bars and `circuit.plot_sample(shots, seed=None)` draws sampled counts. `circuit.explain()` is `explain(circuit)`. The module functions stay available.

`circuit.plot(...)` draws everything in one figure. By default (`layout="horizontal"`) the circuit sits between the input state on the left (only when you pass `initial_state`) and the output state on the right, so it reads input → circuit → output; `layout="vertical"` stacks the circuit above the two states instead, joined on one probability axis. Counts follow below when you pass `shots`, and the explanation text at the bottom when you pass `explain=True`.

```python
Circuit(2).h(0).cx(0, 1).plot(initial_state=[0, 1, 0, 0], shots=1000, seed=7, explain=True)
```

Starting from `|01⟩` the Bell circuit gives `(|00⟩ − |11⟩)/√2`; the input panel and the dark `|11⟩` bar (phase π) show what a probability-only plot would hide. `seed` needs `shots`.

`plot_state(state)` draws a `StateVector` (or any array of amplitudes) as bars: height is the probability, colour is the phase (a cyclic colormap, with a colourbar), and labels are little-endian kets (`|01⟩`: qubit 0 set). `plot_counts(counts)` draws the dictionary from `state.sample(...)` for every basis state in ascending order, with zero for outcomes that did not occur. All three take an optional `ax` and return it. `examples/bell/` draws the circuit, the state and the counts of a Bell pair; each example lives in its own folder under `examples/`, with its figures and a README showing the output.

## Explaining a circuit

`explain(circuit)` walks through each operation: the call, the gate matrix, the full-system operator as a tensor product (with the dense matrix up to 4 qubits), and the state before and after in ket notation, with qubit 0 rightmost.

```python
from ketforge import Circuit, explain

print(explain(Circuit(2).h(0).cx(0, 1)))
```

```text
Step 1: h(0)
  H on qubit 0

  gate      H = [[1/√2,  1/√2],
                 [1/√2, -1/√2]]
  operator  I ⊗ H
            [[1/√2,  1/√2,    0,     0],
             [1/√2, -1/√2,    0,     0],
             [   0,     0, 1/√2,  1/√2],
             [   0,     0, 1/√2, -1/√2]]
  before    |00⟩
  after     1/√2|00⟩ + 1/√2|01⟩

Step 2: x(1, controls=[0])
  X on qubit 1, controlled by qubit 0

  gate      X = [[0, 1],
                 [1, 0]]
  operator  I ⊗ |0⟩⟨0| + X ⊗ |1⟩⟨1|
            [[1, 0, 0, 0],
             [0, 0, 0, 1],
             [0, 0, 1, 0],
             [0, 1, 0, 0]]
  before    1/√2|00⟩ + 1/√2|01⟩
  after     1/√2|00⟩ + 1/√2|11⟩
```

`explain(circuit).latex()` gives the same content as LaTeX, and a notebook renders it directly. `explain` accepts `initial_state` like `run`. `circuit.run_steps(initial_state=None)` returns the state before the first operation and after each one as a list of `StateVector`s; it is limited to 12 qubits.

## Call path

1. `Circuit(n)` and `circuit.h(q)` call into the PyO3 class in `crates/ketforge-py`, which wraps the core `Circuit`. Controlled calls build a core `GateOperation` and use `Circuit::add_gate`. `circuit.add_gate(matrix, ...)` copies the array into a 2x2 `Complex64` matrix, validates it through `Gate::new`, builds a `GateOperation` and appends it with `Circuit::add_gate`. `circuit.swap(a, b)` appends three CNOT operations through core `Circuit::swap`. The core validates each call; core errors become `IndexError` (qubit out of range) or `ValueError` (duplicate qubit, non-finite angle or invalid matrix).
2. `circuit.run()` makes one call into the bindings. With the GIL released, the core starts from the zero state and applies each `GateOperation` in order.
3. The bindings wrap the final core state in a `StateVector`; `amplitudes()` copies it into a `complex128` NumPy array.

## Checks

```sh
just check   # all Rust and Python checks
just rust    # fmt, clippy, cargo test
just python  # build, ruff, mypy, pytest
just fix     # apply formatting and lint fixes
```

## Project structure

```text
crates/ketforge-core/   Rust simulation core (no Python dependency)
crates/ketforge-py/     PyO3 bindings that expose the core to Python
python/ketforge/        Python package, type stubs and user-facing API
tests/                  Python tests: analytical and Qiskit references
examples/               one folder per example: script, figures and a README of its output
docs/                   architecture, implementation plan and layer guide
justfile                one-command setup, checks and fixes
```

KetForge has three layers that run in one process: a Rust core that does the numerical work, a thin PyO3 binding layer, and a Python package that users import. Python builds a circuit, hands it to Rust in a single call, and receives a NumPy array or a dictionary of counts back. See [`docs/LAYERS.md`](docs/LAYERS.md) for what each layer owns and how they communicate, and [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the design decisions.
