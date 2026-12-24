# GHZ state

`ghz.py` builds a three-qubit GHZ state with a Hadamard and two CNOTs, prints the amplitudes, and writes the combined figure in both layouts. Both start from `|101⟩` instead of `|000⟩`, so the circuit gives `(|100⟩ − |011⟩)/√2` and the minus sign shows up as phase colour. The figures need the plotting extra:

```bash
uv sync --extra plot   # or: pip install 'ketforge[plot]'
uv run python examples/ghz/ghz.py
```

## Console output

```text
GHZ state (qubit 0 is the rightmost bit):
  |000>  +0.7071
  |111>  +0.7071
```

## Figures

`ghz_horizontal.png` (`layout="horizontal"`, the default) reads input → circuit → output, with the explanation below:

![GHZ, horizontal layout](ghz_horizontal.png)

`ghz_vertical.png` (`layout="vertical"`) puts the circuit on top and joins the input and output panels:

![GHZ, vertical layout](ghz_vertical.png)
