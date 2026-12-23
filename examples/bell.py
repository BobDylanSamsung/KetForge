"""Bell state from a Hadamard and a CNOT."""

from ketforge import Circuit, StateVector, explain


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
