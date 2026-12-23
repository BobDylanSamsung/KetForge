"""Hadamard circuits and the state vector they produce.

Also writes out/hadamard_run.png, the three-qubit circuit run from (|000> + i|111>)/sqrt(2) with
its explanation; the figure needs the plotting extra: pip install 'ketforge[plot]'.
"""

from pathlib import Path

from ketforge import Circuit, StateVector


def show(state: StateVector) -> None:
    for index, amplitude in enumerate(state.amplitudes()):
        if abs(amplitude) > 1e-12:
            print(f"  |{index:0{state.n_qubits}b}>  {amplitude.real:+.4f}")


one_qubit = Circuit(1)
one_qubit.h(0)
print("H on qubit 0 of 1:")
show(one_qubit.run())

three_qubits = Circuit(3)
three_qubits.h(2)
print("H on qubit 2 of 3 (qubit 0 is the rightmost bit):")
show(three_qubits.run())

try:
    three_qubits.h(3)
except IndexError as error:
    print(f"h(3) on 3 qubits fails immediately: {error}")

output_dir = Path("out")
output_dir.mkdir(exist_ok=True)
amplitude = 2**-0.5
initial_state = [amplitude, 0, 0, 0, 0, 0, 0, 1j * amplitude]
three_qubits.plot(initial_state=initial_state, explain=True).savefig(
    output_dir / "hadamard_run.png", bbox_inches="tight"
)
print(f"Wrote {output_dir / 'hadamard_run.png'}")
