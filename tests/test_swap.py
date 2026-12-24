import numpy as np
import numpy.typing as npt
import pytest
from qiskit import QuantumCircuit  # type: ignore[import-untyped]
from qiskit.quantum_info import Statevector  # type: ignore[import-untyped]

from ketforge import Circuit
from tests.common import TOLERANCE


@pytest.mark.parametrize(("target1", "target2"), [(0, 1), (0, 2), (1, 2)])
def test_swap_matches_qiskit_for_every_pair_of_three_qubits(target1: int, target2: int) -> None:
    circuit = Circuit(3)
    reference = QuantumCircuit(3)
    # A different angle on each qubit, so that every swap changes the state.
    for qubit, angle in enumerate((0.3, 0.7, 1.1)):
        circuit.ry(qubit, angle)
        reference.ry(angle, qubit)

    circuit.swap(target1, target2)
    reference.swap(target1, target2)
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    np.testing.assert_allclose(circuit.run(), expected, atol=TOLERANCE)


@pytest.mark.parametrize(
    ("target1", "target2", "error", "message"),
    [
        pytest.param(-1, 0, IndexError, "out of range", id="negative-target"),
        pytest.param(0, 3, IndexError, "out of range", id="out-of-range-target"),
        pytest.param(0, 0, ValueError, "appears more than once", id="duplicate-targets"),
    ],
)
def test_swap_rejects_invalid_qubits(
    target1: int, target2: int, error: type[Exception], message: str
) -> None:
    circuit = Circuit(3)

    with pytest.raises(error, match=message):
        circuit.swap(target1, target2)


def test_swap_returns_same_circuit_for_chaining() -> None:
    circuit = Circuit(2)

    assert circuit.swap(0, 1) is circuit
