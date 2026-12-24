"""Three-qubit GHZ state from a Hadamard and two CNOTs.

Also writes ghz_overview.png, ghz_horizontal.png and ghz_vertical.png, the circuit run from |101>
with its explanation in each layout.
"""

from pathlib import Path

from ketforge import Circuit, StateVector


def show(state: StateVector) -> None:
    for index, amplitude in enumerate(state.amplitudes()):
        if abs(amplitude) > 1e-12:
            print(f"  |{index:0{state.n_qubits}b}>  {amplitude.real:+.4f}")


circuit = Circuit(3)
circuit.h(0)
circuit.cx(0, 1)
circuit.cx(1, 2)
print("GHZ state (qubit 0 is the rightmost bit):")
show(circuit.run())

output_dir = Path(__file__).parent
initial_state = [0, 0, 0, 0, 0, 1, 0, 0]  # |101>: qubits 0 and 2 set
overview = output_dir / "ghz_overview.png"
circuit.plot(initial_state=initial_state, shots=1000, seed=7).savefig(overview, bbox_inches="tight")
print(f"Wrote {overview}")

for layout in ("horizontal", "vertical"):
    path = output_dir / f"ghz_{layout}.png"
    circuit.plot(initial_state=initial_state, explain=True, layout=layout).savefig(
        path, bbox_inches="tight"
    )
    print(f"Wrote {path}")
