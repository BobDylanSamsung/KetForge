from collections.abc import Callable

import pytest

from ketforge import Circuit, StateVector


def test_h_on_an_out_of_range_qubit_raises_index_error() -> None:
    circuit = Circuit(2)

    with pytest.raises(IndexError, match="out of range"):
        circuit.h(2)


def test_negative_target_error_names_the_index_given() -> None:
    circuit = Circuit(2)

    with pytest.raises(IndexError, match="qubit -1 is out of range for 2 qubits"):
        circuit.h(-1)


@pytest.mark.parametrize("constructor", [Circuit, StateVector.zero])
def test_negative_qubit_count_raises_value_error(constructor: Callable[[int], object]) -> None:
    with pytest.raises(ValueError, match="at least one qubit"):
        constructor(-1)


def test_repr_shows_qubit_and_operation_counts() -> None:
    circuit = Circuit(2).h(0).cx(0, 1)

    text = repr(circuit)

    assert text == "Circuit(n_qubits=2, operations=2)"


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
