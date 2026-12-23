"""Bell state from a Hadamard and a CNOT.

Writes bell_circuit.svg, bell_state.png, bell_counts.png and bell_run.png to out/.
The figures need the plotting extra: pip install 'ketforge[plot]'.
"""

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

output_dir = Path("out")
output_dir.mkdir(exist_ok=True)
figures = {
    "bell_circuit.svg": plot_circuit(circuit),
    "bell_state.png": plot_state(state),
    "bell_counts.png": plot_counts(state.sample(1000, seed=7)),
}
for name, ax in figures.items():
    ax.figure.savefig(output_dir / name, bbox_inches="tight")
    print(f"Wrote {output_dir / name}")

# One figure with everything, starting from |01> so the input panel is informative.
run = circuit.plot(initial_state=[0, 1, 0, 0], shots=1000, seed=7, explain=True)
run.savefig(output_dir / "bell_run.png", bbox_inches="tight")
print(f"Wrote {output_dir / 'bell_run.png'}")
