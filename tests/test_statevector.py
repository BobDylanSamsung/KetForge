import itertools
from typing import Any

import numpy as np
import numpy.typing as npt
import pytest
from qiskit import QuantumCircuit  # type: ignore[import-untyped]
from qiskit.quantum_info import Statevector  # type: ignore[import-untyped]

from ketforge import Circuit
from tests.common import TOLERANCE

SQRT_HALF = 1 / np.sqrt(2)


FIXED_GATES = ("x", "y", "z", "s", "t")
PARAMETRISED_GATES = (("phase", "p"), ("rx", "rx"), ("ry", "ry"), ("rz", "rz"))
ANGLES = (0.3, 1.1, -2.0)


def build(
    n_qubits: int,
    targets: tuple[int, ...],
    gate: str | None = None,
    gate_target: int = 0,
    angle: float | None = None,
) -> Circuit:
    circuit = Circuit(n_qubits)
    for target in targets:
        circuit.h(target)
    if gate is not None:
        method = getattr(circuit, gate)
        if angle is None:
            method(gate_target)
        else:
            method(gate_target, angle)
    return circuit


def target_subsets() -> list[Any]:
    return [
        pytest.param(n_qubits, targets, id=f"{n_qubits}q-h{''.join(map(str, targets))}")
        for n_qubits in range(1, 4)
        for size in range(1, n_qubits + 1)
        for targets in itertools.combinations(range(n_qubits), size)
    ]


def test_statevector_is_a_one_dimensional_complex128_array() -> None:
    state = build(3, (0,)).statevector()

    assert isinstance(state, np.ndarray)
    assert state.dtype == np.complex128
    assert state.shape == (8,)


@pytest.mark.parametrize(("target", "populated_index"), [(0, 1), (1, 2), (2, 4)])
def test_h_populates_index_zero_and_the_targets_bit(target: int, populated_index: int) -> None:
    expected = np.zeros(8, dtype=np.complex128)
    expected[[0, populated_index]] = SQRT_HALF

    state = build(3, (target,)).statevector()

    np.testing.assert_allclose(state, expected, atol=TOLERANCE)


def test_statevector_has_unit_norm() -> None:
    state = build(4, (0, 1, 2, 3)).statevector()

    assert abs(np.linalg.norm(state) - 1) < TOLERANCE


@pytest.mark.parametrize(("n_qubits", "targets"), target_subsets())
def test_statevector_matches_qiskit(n_qubits: int, targets: tuple[int, ...]) -> None:
    reference = QuantumCircuit(n_qubits)
    for target in targets:
        reference.h(target)
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    state = build(n_qubits, targets).statevector()

    np.testing.assert_allclose(state, expected, atol=TOLERANCE)


@pytest.mark.parametrize("gate", FIXED_GATES)
@pytest.mark.parametrize("target", range(3))
def test_fixed_gate_matches_qiskit_after_hadamards(gate: str, target: int) -> None:
    reference = QuantumCircuit(3)
    for qubit in range(3):
        reference.h(qubit)
    getattr(reference, gate)(target)
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    state = build(3, (0, 1, 2), gate, target).statevector()

    np.testing.assert_allclose(state, expected, atol=TOLERANCE)


@pytest.mark.parametrize(("gate", "qiskit_gate"), PARAMETRISED_GATES)
@pytest.mark.parametrize("angle", ANGLES)
@pytest.mark.parametrize("target", range(3))
def test_parametrised_gate_matches_qiskit_after_hadamards(
    gate: str, qiskit_gate: str, angle: float, target: int
) -> None:
    reference = QuantumCircuit(3)
    for qubit in range(3):
        reference.h(qubit)
    getattr(reference, qiskit_gate)(angle, target)
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    state = build(3, (0, 1, 2), gate, target, angle).statevector()

    np.testing.assert_allclose(state, expected, atol=TOLERANCE)
