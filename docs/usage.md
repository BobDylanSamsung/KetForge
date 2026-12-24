# Using KetForge

Install it as described in the [README](../README.md#setup). Qubit order, limits and error behaviour are in [Conventions](ARCHITECTURE.md#3-conventions).

## Circuits

`Circuit(n_qubits)` starts an empty circuit. Every gate method returns the circuit, so calls chain.

```python
from ketforge import Circuit

circuit = Circuit(1)
circuit.h(0)
circuit.run().amplitudes()  # array([0.70710678+0.j, 0.70710678+0.j])
```

| Method | Gate |
|---|---|
| `h`, `x`, `y`, `z`, `s`, `t` `(target)` | Named gates |
| `phase`, `rx`, `ry`, `rz` `(target, theta)` | Gates with an angle in radians |
| `add_gate(matrix, target)` | Your own 2×2 unitary |
| `cx(control, target)`, `cz(control, target)` | Controlled X and Z |
| `cp(control, target, theta)` | Controlled phase |
| `ccx(control1, control2, target)` | X with two controls |
| `swap(target1, target2)` | Swap two qubits |

The named gates, angle gates and `add_gate` also take keyword-only `controls`, a sequence of qubit indices:

```python
Circuit(3).h(0).h(1).x(2, controls=[0, 1])
```

`matrix` may be anything NumPy converts to `complex128`. It must be 2×2, finite and unitary, or the call raises `ValueError` and leaves the circuit unchanged.

`circuit.n_qubits` is the qubit count. `circuit.operations` lists the gates as read-only `Operation` objects with `name` (the method that rebuilds it, or `"custom"`), `params`, `targets`, `controls` and `matrix`. `cx`, `cz`, `cp` and `ccx` appear as `x`, `z` and `phase` with controls. `targets` is a list: one qubit for a gate, two for `swap`, whose `matrix` is 4×4. `ketforge.__version__` is the installed version.

## Running

`circuit.run(initial_state=None)` returns a `StateVector`. `initial_state` is a `StateVector` or an array-like of normalised amplitudes; it is validated and never modified.

```python
flipped = Circuit(1).x(0).run(initial_state=[0, 1])
flipped.amplitudes()  # array([1.+0.j, 0.+0.j])
```

A `StateVector` has `n_qubits`, `amplitudes()` and `probabilities()`, and works directly with NumPy functions such as `np.abs(state)`. You can also build one with `StateVector(amplitudes)` or `StateVector.zero(n_qubits)`.

`circuit.run_steps(initial_state=None)` returns the state before the first operation and after each one, for up to 12 qubits.

## Sampling

`state.sample(shots, *, seed=None)` measures every qubit `shots` times and returns a `dict[str, int]` of counts, keyed by bitstring with qubit 0 rightmost. A seed makes the counts reproducible.

```python
state = Circuit(2).h(0).cx(0, 1).run()
state.sample(1000, seed=7)  # only '00' and '11' appear
```

## Diagrams

`print(circuit)` draws the circuit, with qubit 0 on the top wire and one column per operation:

```python
print(Circuit(2).h(0).cx(0, 1))
```

```text
q0: ─H──●─
        │
q1: ────⊕─
```

Parameters are shown as multiples of π where exact, such as `Rx(π/2)`. Custom gates are labelled `U1`, `U2` and so on, with their matrices listed under the diagram.

## Explanations

`explain(circuit)` walks through each operation: the call, the gate matrix, the full-system operator as a tensor product (with the dense matrix up to 4 qubits), and the state before and after.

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

`explain` accepts `initial_state` like `run`. `explain(circuit).latex()` gives LaTeX, which notebooks render directly. `circuit.explain()` is the same as `explain(circuit)`.

## Plots

Plotting needs matplotlib, which `just setup` installs. To add KetForge with plotting to another environment, install it from your clone: `pip install '/path/to/KetForge[plot]'`.

| Method | Draws |
|---|---|
| `circuit.plot_circuit()` | The circuit |
| `circuit.plot_state(initial_state=None)` | The output state: height is probability, colour is phase |
| `circuit.plot_sample(shots, seed=None)` | Sampled counts for every basis state |
| `circuit.plot(...)` | All of the above in one figure |

The first three return a matplotlib `Axes` and `plot` returns a `Figure`, so `savefig` writes SVG or PNG.

`circuit.plot` takes `initial_state` (adds an input panel), `shots` and `seed` (adds counts), `explain=True` (adds the explanation text) and `layout`: `"horizontal"` reads input → circuit → output, and `"vertical"` stacks the circuit above the states.

```python
Circuit(2).h(0).cx(0, 1).plot(initial_state=[0, 1, 0, 0], shots=1000, seed=7, explain=True)
```

The functions behind these are in `ketforge.plot`: `plot_circuit(circuit)`, `plot_state(state)`, `plot_counts(counts)` and `plot_run(circuit)`. The first three take an optional `ax`.

## Circuit builder

Open the [published circuit builder](https://bobdylansamsung.github.io/KetForge/), or run it yourself: `just web-dev` serves it locally. `just web-build` writes it to `web/dist` as static files for any web host. It needs the [web tools](../CONTRIBUTING.md) but no Python.

The page opens with Grover's search. Choose **Clear** to start from an empty circuit, or load another example.

- **Build:** drag a gate onto a wire, or click it and then the wire. With the keyboard, press Enter on a gate to place it, the arrow keys to move it and Delete to remove it. Drop `●` on another wire of a gate to add a control. Select a gate to change its qubits or angle. Circuits have up to 5 qubits and 48 gates, starting from `|0…0⟩`.
- **Watch:** under the circuit, each row is a basis state and each column a step. Disc size is amplitude and colour is phase. Ribbons show where amplitude goes, so you can see it split and cancel. Point at a disc for its values.
- **Read:** for the current step, the page shows probabilities and amplitudes, the operator as in `explain`, the state before and after, and each qubit's Bloch vector. The vector shrinks as the qubit becomes entangled.
- **Sample:** the counts come from the finished circuit, not the current step. Shots go from 1 to 100,000 and seeds from 0 to 2^53 − 1.
- **Take it to Python:** Copy gives a script that rebuilds the circuit. It prints the same counts as the page.

## Examples

See [`examples/`](../examples/), including the [marimo tutorial](../examples/tutorial/tutorial.py): `just tutorial`.
