import numpy as np
import numpy.typing as npt
import pytest
from qiskit import QuantumCircuit  # type: ignore[import-untyped]
from qiskit.quantum_info import Statevector  # type: ignore[import-untyped]

from ketforge import Circuit, StateVector
from tests.common import TOLERANCE

SQRT_HALF = 1 / np.sqrt(2)


def asymmetric_state() -> npt.NDArray[np.complex128]:
    amplitudes = np.array([1, 2j, -3, 4 + 1j], dtype=np.complex128)
    return amplitudes / np.linalg.norm(amplitudes)


def test_run_defaults_to_the_zero_state() -> None:
    state = Circuit(1).h(0).run()

    assert isinstance(state, StateVector)
    np.testing.assert_allclose(state, [SQRT_HALF, SQRT_HALF], atol=TOLERANCE)


def test_run_from_initial_state_matches_qiskit() -> None:
    initial = asymmetric_state()
    reference = QuantumCircuit(2)
    reference.h(0)
    reference.cx(0, 1)

    state = Circuit(2).h(0).cx(0, 1).run(initial_state=initial)

    expected = Statevector(initial).evolve(reference).data
    np.testing.assert_allclose(state, expected, atol=TOLERANCE)


def test_run_accepts_a_state_vector_as_initial_state() -> None:
    first = Circuit(2).h(0)
    second = Circuit(2).cx(0, 1)

    chained = second.run(initial_state=first.run())

    np.testing.assert_allclose(chained, Circuit(2).h(0).cx(0, 1).run(), atol=TOLERANCE)


def test_run_leaves_the_initial_state_unchanged() -> None:
    initial = StateVector(asymmetric_state())
    before = initial.amplitudes()

    Circuit(2).h(0).cx(0, 1).run(initial_state=initial)

    np.testing.assert_allclose(initial.amplitudes(), before, atol=TOLERANCE)


@pytest.mark.parametrize(
    ("n_qubits", "initial_state"),
    [
        pytest.param(1, [1, 1], id="not_normalised"),
        pytest.param(2, [1, 0], id="wrong_qubit_count"),
    ],
)
def test_run_rejects_invalid_initial_state(n_qubits: int, initial_state: npt.ArrayLike) -> None:
    with pytest.raises(ValueError):
        Circuit(n_qubits).run(initial_state=initial_state)
