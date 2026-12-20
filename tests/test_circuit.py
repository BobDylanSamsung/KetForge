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


def test_gate_methods_return_the_same_circuit_for_chaining() -> None:
    circuit = Circuit(2)

    result = circuit.h(0).x(1)

    assert result is circuit


NEW_GATE_CALLS: list[tuple[str, float | None]] = [
    ("x", None),
    ("y", None),
    ("z", None),
    ("s", None),
    ("t", None),
    ("phase", 0.5),
    ("rx", 0.5),
    ("ry", 0.5),
    ("rz", 0.5),
]


@pytest.mark.parametrize(("gate", "angle"), NEW_GATE_CALLS)
def test_negative_target_raises_index_error_for_every_new_gate(
    gate: str, angle: float | None
) -> None:
    circuit = Circuit(2)
    method = getattr(circuit, gate)

    with pytest.raises(IndexError, match="out of range"):
        if angle is None:
            method(-1)
        else:
            method(-1, angle)


@pytest.mark.parametrize("gate", ["phase", "rx", "ry", "rz"])
def test_non_finite_angle_raises_value_error(gate: str) -> None:
    circuit = Circuit(1)
    method = getattr(circuit, gate)

    with pytest.raises(ValueError, match="finite"):
        method(0, float("nan"))
