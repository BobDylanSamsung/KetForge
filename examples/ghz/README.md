# GHZ state

`ghz.py` builds a three-qubit GHZ state with a Hadamard and two CNOTs, prints the amplitudes, and writes the combined figure: a compact overview, then both layouts with their explanation. All start from `|101⟩` instead of `|000⟩`, so the circuit gives `(|100⟩ − |011⟩)/√2` and the minus sign shows up as phase colour. After `just setup`:

```bash
uv run python examples/ghz/ghz.py
```

## Console output

```text
GHZ state (qubit 0 is the rightmost bit):
  |000>  +0.7071
  |111>  +0.7071
```

## Figures

`ghz_overview.png` shows the input, circuit, output and 1000 seeded samples:

![GHZ overview](ghz_overview.png)

`ghz_horizontal.png` (`layout="horizontal"`, the default) reads input → circuit → output, with the explanation below:

![GHZ, horizontal layout](ghz_horizontal.png)

`ghz_vertical.png` (`layout="vertical"`) puts the circuit on top and joins the input and output panels:

![GHZ, vertical layout](ghz_vertical.png)
