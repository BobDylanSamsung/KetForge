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


def test_np_asarray_casts_to_the_requested_dtype() -> None:
    array = np.asarray(StateVector(COMPLEX_PAIR), dtype=np.complex64)

    assert array.dtype == np.complex64


def test_np_array_without_a_copy_raises_value_error() -> None:
    with pytest.raises(ValueError):
        np.array(StateVector(COMPLEX_PAIR), copy=False)


def test_repr_shows_the_qubit_count_and_amplitudes() -> None:
    assert repr(StateVector.zero(1)) == (
        "StateVector(n_qubits=1, amplitudes=[1.0000+0.0000j, 0.0000+0.0000j])"
    )


def test_repr_truncates_long_states() -> None:
    text = repr(StateVector.zero(4))

    assert text.count("j") == 8
    assert text.endswith(", ...])")
