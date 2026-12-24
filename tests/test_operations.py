import numpy as np
import pytest

from ketforge import Circuit
from tests.common import TOLERANCE, unitary_2x2


def _every_gate_circuit() -> Circuit:
    return (
        Circuit(3)
        .h(0)
        .x(1)
        .y(2)
        .z(0)
        .s(1)
        .t(2)
        .phase(0, 0.3)
        .rx(1, 0.4)
        .ry(2, 0.5)
        .rz(0, 0.6)
        .add_gate(unitary_2x2(0.7, 0.8, 0.9), 1)
        .phase(2, 1.1, controls=[0, 1])
        .add_gate(unitary_2x2(1.0, 1.2, 1.3), 0, controls=[2])
        .cx(0, 1)
        .cz(1, 2)
        .cp(2, 0, 0.2)
        .ccx(2, 0, 1)
        .swap(0, 2)
    )


def _rebuild(circuit: Circuit) -> Circuit:
    rebuilt = Circuit(circuit.n_qubits)
    for op in circuit.operations:
        controls = op.controls or None
        match op.name:
            case "custom":
                rebuilt.add_gate(op.matrix, *op.targets, controls=controls)
            case "swap":
                rebuilt.swap(*op.targets)
            case name:
                getattr(rebuilt, name)(*op.targets, *op.params, controls=controls)
    return rebuilt


def test_operations_rebuild_the_same_circuit() -> None:
    circuit = _every_gate_circuit()

    rebuilt = _rebuild(circuit)

    np.testing.assert_allclose(
        rebuilt.run().amplitudes(), circuit.run().amplitudes(), atol=TOLERANCE
    )


def test_swap_is_one_operation_with_a_4x4_matrix() -> None:
    (operation,) = Circuit(3).swap(2, 0).operations

    assert operation.name == "swap"
    assert operation.targets == [2, 0]
    np.testing.assert_array_equal(
        operation.matrix, [[1, 0, 0, 0], [0, 0, 1, 0], [0, 1, 0, 0], [0, 0, 0, 1]]
    )


def test_operation_is_read_only() -> None:
    operation = Circuit(1).h(0).operations[0]

    with pytest.raises(AttributeError):
        operation.targets = [0]  # type: ignore[misc]


def test_n_qubits_property() -> None:
    assert Circuit(3).n_qubits == 3


def test_repr_shows_name_params_targets_and_controls() -> None:
    operation = Circuit(2).phase(1, 1.5, controls=[0]).operations[0]

    text = repr(operation)

    assert text == "Operation(name='phase', params=[1.5], targets=[1], controls=[0])"
