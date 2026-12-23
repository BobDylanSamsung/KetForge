"""Bell state from a Hadamard and a CNOT.

Usage: python examples/bell.py [OUTPUT_DIR]

Writes bell_circuit.svg, bell_state.png and bell_counts.png to OUTPUT_DIR (default: the
current directory). The figures need the plotting extra: pip install 'ketforge[plot]'.
"""

import sys
from pathlib import Path

from ketforge import Circuit, StateVector, explain
from ketforge.plot import plot_circuit, plot_counts, plot_state


def show(state: StateVector) -> None:
    for index, amplitude in enumerate(state.amplitudes()):
        if abs(amplitude) > 1e-12:
            print(f"  |{index:0{state.n_qubits}b}>  {amplitude.real:+.4f}")


circuit = Circuit(2)
circuit.h(0)
circuit.cx(0, 1)
print(circuit)
print()
state = circuit.run()
print("Bell state (qubit 0 is the rightmost bit):")
show(state)
print()
print(explain(circuit))

output_dir = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
figures = {
    "bell_circuit.svg": plot_circuit(circuit),
    "bell_state.png": plot_state(state),
    "bell_counts.png": plot_counts(state.sample(1000, seed=7)),
}
for name, ax in figures.items():
    ax.figure.savefig(output_dir / name, bbox_inches="tight")
    print(f"Wrote {output_dir / name}")
