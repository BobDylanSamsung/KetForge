# Bell state

`bell.py` builds a Bell pair with a Hadamard and a CNOT, prints the circuit diagram, the amplitudes and a step-by-step explanation, and writes four figures next to the script. The figures need the plotting extra:

```bash
uv sync --extra plot   # or: pip install 'ketforge[plot]'
uv run python examples/bell/bell.py
```

## Console output

```text
q0: ─H──●─
        │
q1: ────⊕─

Bell state (qubit 0 is the rightmost bit):
  |00>  +0.7071
  |11>  +0.7071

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

## Figures

`bell_circuit.svg` is the circuit drawn from the same layout as the text diagram (`circuit.plot_circuit()`):

![Bell circuit](bell_circuit.svg)

`bell_state.png` shows the output probabilities, with colour for phase (`circuit.plot_state()`):

![Bell state](bell_state.png)

`bell_counts.png` shows 1000 seeded samples of the output, over every basis state (`circuit.plot_sample(1000, seed=7)`):

![Bell counts](bell_counts.png)

`bell_run.png` is everything in one figure, starting from `|01⟩` so the input panel and the phase colours are informative. The Bell circuit turns `|01⟩` into `(|00⟩ − |11⟩)/√2`, and the dark `|11⟩` bar is the minus sign (`circuit.plot(initial_state=[0, 1, 0, 0], shots=1000, seed=7, explain=True)`):

![Bell run](bell_run.png)
