"""Three-qubit GHZ state from a Hadamard and two CNOTs.

Also writes out/ghz_run.png, the circuit run from |101> with its explanation; the figure
needs the plotting extra: pip install 'ketforge[plot]'.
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

output_dir = Path("out")
output_dir.mkdir(exist_ok=True)
initial_state = [0, 0, 0, 0, 0, 1, 0, 0]  # |101>: qubits 0 and 2 set
circuit.plot(initial_state=initial_state, explain=True).savefig(
    output_dir / "ghz_run.png", bbox_inches="tight"
)
print(f"Wrote {output_dir / 'ghz_run.png'}")
