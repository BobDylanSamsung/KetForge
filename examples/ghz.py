"""Three-qubit GHZ state from a Hadamard and two CNOTs."""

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
