import numpy as np
import numpy.typing as npt
import pytest

from ketforge import StateVector
from tests.common import TOLERANCE

COMPLEX_PAIR = [0.6, 0.8j]


def test_constructor_round_trips_amplitudes_and_reports_qubit_count() -> None:
    amplitudes = [0.5, 0.5j, -0.5, 0.5]

    state = StateVector(amplitudes)

    assert state.n_qubits == 2
    np.testing.assert_allclose(state.amplitudes(), amplitudes, atol=TOLERANCE)


def test_zero_builds_the_all_zeros_basis_state() -> None:
    state = StateVector.zero(2)

    np.testing.assert_allclose(state.amplitudes(), [1, 0, 0, 0], atol=TOLERANCE)


def test_np_asarray_returns_the_amplitudes() -> None:
    state = StateVector([0.5, 0.5j, -0.5, 0.5])

    array = np.asarray(state)

    np.testing.assert_allclose(array, state.amplitudes(), atol=TOLERANCE)
    assert array.dtype == np.complex128
    assert len(state) == 4


def test_probabilities_are_float64_squared_magnitudes() -> None:
    probabilities = StateVector(COMPLEX_PAIR).probabilities()

    assert probabilities.dtype == np.float64
    np.testing.assert_allclose(probabilities, [0.36, 0.64], atol=TOLERANCE)


@pytest.mark.parametrize(
    "amplitudes",
    [
        pytest.param(np.array([[1, 0], [0, 0]]), id="two_dimensional"),
        pytest.param([1, 1], id="not_normalised"),
    ],
)
def test_invalid_amplitudes_raise_value_error(amplitudes: npt.ArrayLike) -> None:
    with pytest.raises(ValueError):
        StateVector(amplitudes)
