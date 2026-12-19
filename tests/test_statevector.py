import itertools
from typing import Any

import numpy as np
import numpy.typing as npt
import pytest
from qiskit import QuantumCircuit  # type: ignore[import-untyped]
from qiskit.quantum_info import Statevector  # type: ignore[import-untyped]

from ketforge import Circuit, statevector

TOLERANCE = 1e-12
SQRT_HALF = 1 / np.sqrt(2)


def build(n_qubits: int, targets: tuple[int, ...]) -> Circuit:
    circuit = Circuit(n_qubits)
    for target in targets:
        circuit.h(target)
    return circuit


def target_subsets() -> list[Any]:
    return [
        pytest.param(n_qubits, targets, id=f"{n_qubits}q-h{''.join(map(str, targets))}")
        for n_qubits in range(1, 4)
        for size in range(1, n_qubits + 1)
        for targets in itertools.combinations(range(n_qubits), size)
    ]


def test_statevector_is_a_one_dimensional_complex128_array() -> None:
    state = statevector(build(3, (0,)))

    assert isinstance(state, np.ndarray)
    assert state.dtype == np.complex128
    assert state.shape == (8,)


@pytest.mark.parametrize(("target", "populated_index"), [(0, 1), (1, 2), (2, 4)])
def test_h_populates_index_zero_and_the_targets_bit(target: int, populated_index: int) -> None:
    expected = np.zeros(8, dtype=np.complex128)
    expected[[0, populated_index]] = SQRT_HALF

    state = statevector(build(3, (target,)))

    np.testing.assert_allclose(state, expected, atol=TOLERANCE)


def test_statevector_has_unit_norm() -> None:
    state = statevector(build(4, (0, 1, 2, 3)))

    assert abs(np.linalg.norm(state) - 1) < TOLERANCE


@pytest.mark.parametrize(("n_qubits", "targets"), target_subsets())
def test_statevector_matches_qiskit(n_qubits: int, targets: tuple[int, ...]) -> None:
    reference = QuantumCircuit(n_qubits)
    for target in targets:
        reference.h(target)
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    state = statevector(build(n_qubits, targets))

    np.testing.assert_allclose(state, expected, atol=TOLERANCE)
