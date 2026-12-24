from collections.abc import Callable
from typing import Any

import numpy as np
import numpy.typing as npt
import pytest
from qiskit import QuantumCircuit  # type: ignore[import-untyped]
from qiskit.circuit.library import (  # type: ignore[import-untyped]
    HGate,
    PhaseGate,
    RXGate,
    RYGate,
    RZGate,
    SGate,
    TGate,
    XGate,
    YGate,
    ZGate,
)
from qiskit.quantum_info import Statevector  # type: ignore[import-untyped]

from ketforge import Circuit
from tests.common import TOLERANCE

GATE_ANGLE = 0.7


def _apply_ketforge_wrapper(circuit: Circuit, wrapper: str, qubits: tuple[int, ...]) -> None:
    match wrapper:
        case "cx":
            circuit.cx(qubits[0], qubits[1])
        case "cz":
            circuit.cz(qubits[0], qubits[1])
        case "cp":
            circuit.cp(qubits[0], qubits[1], GATE_ANGLE)
        case "ccx":
            circuit.ccx(qubits[0], qubits[1], qubits[2])
        case _:
            raise AssertionError(f"unknown wrapper: {wrapper}")


def _apply_qiskit_wrapper(reference: Any, wrapper: str, qubits: tuple[int, ...]) -> None:
    match wrapper:
        case "cx":
            reference.cx(qubits[0], qubits[1])
        case "cz":
            reference.cz(qubits[0], qubits[1])
        case "cp":
            reference.cp(GATE_ANGLE, qubits[0], qubits[1])
        case "ccx":
            reference.ccx(qubits[0], qubits[1], qubits[2])
        case _:
            raise AssertionError(f"unknown wrapper: {wrapper}")


def controlled_wrapper_cases() -> list[Any]:
    cases: list[Any] = []
    for wrapper in ("cx", "cz", "cp"):
        for control in range(3):
            for target in range(3):
                if control != target:
                    cases.append(
                        pytest.param(
                            wrapper,
                            (control, target),
                            id=f"{wrapper}-c{control}-t{target}",
                        )
                    )
    for target in range(3):
        controls = tuple(qubit for qubit in range(3) if qubit != target)
        cases.append(
            pytest.param(
                "ccx",
                (*controls, target),
                id=f"ccx-c{controls[0]}-c{controls[1]}-t{target}",
            )
        )
    return cases


@pytest.mark.parametrize(("wrapper", "qubits"), controlled_wrapper_cases())
def test_controlled_wrappers_match_qiskit_for_every_3_qubit_arrangement(
    wrapper: str, qubits: tuple[int, ...]
) -> None:
    reference = QuantumCircuit(3)
    circuit = Circuit(3)
    for qubit in range(3):
        reference.h(qubit)
        circuit.h(qubit)
    _apply_qiskit_wrapper(reference, wrapper, qubits)
    _apply_ketforge_wrapper(circuit, wrapper, qubits)
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    np.testing.assert_allclose(circuit.run(), expected, atol=TOLERANCE)


def controlled_gate_cases() -> list[Any]:
    fixed_gates = [
        ("h", HGate().control(1)),
        ("x", XGate().control(1)),
        ("y", YGate().control(1)),
        ("z", ZGate().control(1)),
        ("s", SGate().control(1)),
        ("t", TGate().control(1)),
    ]
    angle_gates = [
        ("phase", PhaseGate(GATE_ANGLE).control(1)),
        ("rx", RXGate(GATE_ANGLE).control(1)),
        ("ry", RYGate(GATE_ANGLE).control(1)),
        ("rz", RZGate(GATE_ANGLE).control(1)),
    ]
    cases: list[Any] = [pytest.param(name, None, gate, id=name) for name, gate in fixed_gates]
    cases.extend(pytest.param(name, GATE_ANGLE, gate, id=name) for name, gate in angle_gates)
    return cases


@pytest.mark.parametrize(("gate", "theta", "qiskit_gate"), controlled_gate_cases())
def test_controls_keyword_matches_qiskit_for_every_gate_method(
    gate: str, theta: float | None, qiskit_gate: Any
) -> None:
    circuit = Circuit(3)
    reference = QuantumCircuit(3)
    for qubit in range(3):
        circuit.h(qubit)
        reference.h(qubit)
    method = getattr(circuit, gate)
    if theta is None:
        method(0, controls=[2])
    else:
        method(0, theta, controls=[2])
    reference.append(qiskit_gate, [2, 0])
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    np.testing.assert_allclose(circuit.run(), expected, atol=TOLERANCE)


def _bell_circuits() -> tuple[Circuit, Any]:
    circuit = Circuit(2)
    circuit.h(0).cx(0, 1)
    reference = QuantumCircuit(2)
    reference.h(0)
    reference.cx(0, 1)
    return circuit, reference


def _mixed_three_qubit_circuits() -> tuple[Circuit, Any]:
    circuit = Circuit(3)
    circuit.h(0).cx(0, 1).x(2, controls=[1]).cp(2, 0, GATE_ANGLE).ry(1, 0.4).ccx(0, 1, 2)
    reference = QuantumCircuit(3)
    reference.h(0)
    reference.cx(0, 1)
    reference.cx(1, 2)
    reference.cp(GATE_ANGLE, 2, 0)
    reference.ry(0.4, 1)
    reference.ccx(0, 1, 2)
    return circuit, reference


def _mixed_four_qubit_circuits() -> tuple[Circuit, Any]:
    circuit = Circuit(4)
    circuit.h(0).x(3, controls=[0, 2]).cz(1, 3).phase(2, -1.1, controls=[3]).cx(3, 1)
    reference = QuantumCircuit(4)
    reference.h(0)
    reference.ccx(0, 2, 3)
    reference.cz(1, 3)
    reference.append(PhaseGate(-1.1).control(1), [3, 2])
    reference.cx(3, 1)
    return circuit, reference


@pytest.mark.parametrize(
    "build",
    [_bell_circuits, _mixed_three_qubit_circuits, _mixed_four_qubit_circuits],
    ids=["bell", "mixed-3q", "mixed-4q"],
)
def test_custom_circuits_match_qiskit(
    build: Callable[[], tuple[Circuit, Any]],
) -> None:
    circuit, reference = build()
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    np.testing.assert_allclose(circuit.run(), expected, atol=TOLERANCE)


def test_out_of_range_control_raises_index_error() -> None:
    circuit = Circuit(2)

    with pytest.raises(IndexError, match="out of range"):
        circuit.x(0, controls=[2])


def test_negative_control_error_names_the_index_given() -> None:
    circuit = Circuit(2)

    with pytest.raises(IndexError, match="qubit -1 is out of range for 2 qubits"):
        circuit.x(0, controls=[-1])


@pytest.mark.parametrize("controls", [[0], [1, 1]])
def test_duplicate_qubit_raises_value_error(controls: list[int]) -> None:
    circuit = Circuit(2)

    with pytest.raises(ValueError, match="appears more than once"):
        circuit.x(0, controls=controls)


def test_controlled_calls_return_the_same_circuit_for_chaining() -> None:
    circuit = Circuit(2)

    assert circuit.x(0, controls=[1]) is circuit
    assert circuit.cx(1, 0) is circuit
    assert circuit.cp(1, 0, 0.5) is circuit


@pytest.mark.parametrize("controls", [None, []])
def test_controls_none_and_empty_list_match_omitted_controls(
    controls: list[int] | None,
) -> None:
    reference = Circuit(1)
    reference.x(0)
    circuit = Circuit(1)

    circuit.x(0, controls=controls)

    np.testing.assert_allclose(circuit.run(), reference.run(), atol=TOLERANCE)
