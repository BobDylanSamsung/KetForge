# Hadamard circuits

`hadamard.py` applies a Hadamard to one qubit of a 1-qubit and a 3-qubit circuit, prints the amplitudes, and shows that an out-of-range qubit fails on the call that causes it. It also writes one combined figure, starting from the superposition `(|000⟩ + i|111⟩)/√2` so the input is not a basis state. The figure needs the plotting extra:

```bash
uv sync --extra plot   # or: pip install 'ketforge[plot]'
uv run python examples/hadamard/hadamard.py
```

## Console output

```text
H on qubit 0 of 1:
  |0>  +0.7071
  |1>  +0.7071
H on qubit 2 of 3 (qubit 0 is the rightmost bit):
  |000>  +0.7071
  |100>  +0.7071
h(3) on 3 qubits fails immediately: qubit 3 is out of range for 3 qubits
```

## Figure

`hadamard_run.png` shows `h(2)` acting on that input. Qubit 2 is the leftmost bit, so the Hadamard splits each term on the leftmost bit and the `i` stays attached to the `111` branch (`circuit.plot(initial_state=..., explain=True)`):

![Hadamard run](hadamard_run.png)
