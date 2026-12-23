"""Bell state from a Hadamard and a CNOT.

Usage: python examples/bell.py [OUTPUT.svg]

The circuit figure needs the plotting extra: pip install 'ketforge[plot]'.
"""

import sys
from pathlib import Path

from ketforge import Circuit, StateVector, explain
from ketforge.plot import plot_circuit


def show(state: StateVector) -> None:
    for index, amplitude in enumerate(state.amplitudes()):
        if abs(amplitude) > 1e-12:
            print(f"  |{index:0{state.n_qubits}b}>  {amplitude.real:+.4f}")


circuit = Circuit(2)
circuit.h(0)
circuit.cx(0, 1)
print(circuit)
print()
print("Bell state (qubit 0 is the rightmost bit):")
show(circuit.run())
print()
print(explain(circuit))

output = Path(sys.argv[1] if len(sys.argv) > 1 else "bell.svg")
plot_circuit(circuit).figure.savefig(output)
print(f"\nCircuit figure written to {output}")
