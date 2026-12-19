import pytest

from ketforge import Circuit


@pytest.mark.parametrize(("n_qubits", "target"), [(2, 2), (3, -1)])
def test_h_on_an_out_of_range_qubit_raises_index_error(n_qubits: int, target: int) -> None:
    circuit = Circuit(n_qubits)

    with pytest.raises(IndexError, match="out of range"):
        circuit.h(target)


def test_too_many_qubits_raises_value_error_naming_the_limit() -> None:
    with pytest.raises(ValueError, match="limit is 28"):
        Circuit(29)
