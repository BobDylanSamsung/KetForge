from typing import Any

import numpy as np
import numpy.typing as npt
import pytest
from qiskit import QuantumCircuit  # type: ignore[import-untyped]
from qiskit.circuit.library import UnitaryGate  # type: ignore[import-untyped]
from qiskit.quantum_info import Statevector  # type: ignore[import-untyped]

from ketforge import Circuit
from tests.common import TOLERANCE


def _su2(theta: float, phi: float, lam: float) -> npt.NDArray[np.complex128]:
    cos = np.cos(theta / 2)
    sin = np.sin(theta / 2)
    return np.array(
        [
            [cos, -np.exp(1j * lam) * sin],
            [np.exp(1j * phi) * sin, np.exp(1j * (phi + lam)) * cos],
        ],
        dtype=np.complex128,
    )


REAL_ROTATION = _su2(0.8, 0.0, 0.0)
COMPLEX_ASYMMETRIC = _su2(0.6, 0.5, 1.1)
IDENTITY = np.eye(2, dtype=np.complex128)


@pytest.mark.parametrize(
    "matrix",
    [
        pytest.param(REAL_ROTATION, id="real-rotation"),
        pytest.param(COMPLEX_ASYMMETRIC, id="complex-asymmetric"),
    ],
)
@pytest.mark.parametrize(("target", "control"), [(0, None), (0, 1), (1, None), (1, 0)])
def test_add_gate_matches_qiskit(
    matrix: npt.NDArray[np.complex128], target: int, control: int | None
) -> None:
    circuit = Circuit(2)
    reference = QuantumCircuit(2)
    for qubit in range(2):
        circuit.h(qubit)
        reference.h(qubit)

    if control is None:
        circuit.add_gate(matrix, target)
        reference.append(UnitaryGate(matrix), [target])
    else:
        circuit.add_gate(matrix, target, controls=[control])
        reference.append(UnitaryGate(matrix).control(1, annotated=False), [control, target])
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    np.testing.assert_allclose(circuit.statevector(), expected, atol=TOLERANCE)


@pytest.mark.parametrize(
    "matrix",
    [
        pytest.param([[0, -1], [1, 0]], id="nested-int-list"),
        pytest.param(np.array([[0, -1], [1, 0]], dtype=np.complex64), id="complex64"),
        pytest.param(np.array([[0, -1], [1, 0]], dtype=np.complex128), id="complex128"),
    ],
)
def test_add_gate_accepts_array_like_and_casts_to_complex128(matrix: npt.ArrayLike) -> None:
    circuit = Circuit(1)
    expected = Circuit(1).x(0).statevector()

    circuit.add_gate(matrix, 0)

    np.testing.assert_allclose(circuit.statevector(), expected, atol=TOLERANCE)


@pytest.mark.parametrize(
    "matrix",
    [
        pytest.param([0, 1], id="1d"),
        pytest.param(np.zeros((1, 4)), id="shape-1x4"),
        pytest.param(np.zeros((3, 3)), id="shape-3x3"),
        pytest.param(np.zeros((2, 2, 2)), id="3d"),
        pytest.param([["a", "b"], ["c", "d"]], id="non-numeric"),
    ],
)
def test_add_gate_rejects_bad_shape_or_conversion(matrix: Any) -> None:
    circuit = Circuit(1)
    circuit.h(0)
    before = circuit.statevector()

    with pytest.raises(ValueError, match="2x2"):
        circuit.add_gate(matrix, 0)

    np.testing.assert_allclose(circuit.statevector(), before, atol=TOLERANCE)


@pytest.mark.parametrize(
    ("matrix", "message"),
    [
        pytest.param(np.array([[np.nan, 0], [0, 1]]), "finite", id="non-finite"),
        pytest.param(np.array([[1, 0], [0, 2]]), "unitary", id="non-unitary"),
    ],
)
def test_add_gate_rejects_non_finite_or_non_unitary_matrix(matrix: Any, message: str) -> None:
    circuit = Circuit(1)
    circuit.h(0)
    before = circuit.statevector()

    with pytest.raises(ValueError, match=message):
        circuit.add_gate(matrix, 0)

    np.testing.assert_allclose(circuit.statevector(), before, atol=TOLERANCE)


@pytest.mark.parametrize(
    ("target", "controls", "error", "message"),
    [
        pytest.param(-1, None, IndexError, "out of range", id="negative-target"),
        pytest.param(2, None, IndexError, "out of range", id="target-out-of-range"),
        pytest.param(0, [-1], IndexError, "out of range", id="negative-control"),
        pytest.param(0, [2], IndexError, "out of range", id="control-out-of-range"),
        pytest.param(0, [0], ValueError, "appears more than once", id="control-equals-target"),
        pytest.param(0, [1, 1], ValueError, "appears more than once", id="duplicate-controls"),
    ],
)
def test_add_gate_validates_target_and_controls(
    target: int,
    controls: list[int] | None,
    error: type[Exception],
    message: str,
) -> None:
    circuit = Circuit(2)
    circuit.h(0)
    before = circuit.statevector()

    with pytest.raises(error, match=message):
        circuit.add_gate(IDENTITY, target, controls=controls)

    np.testing.assert_allclose(circuit.statevector(), before, atol=TOLERANCE)


def test_add_gate_returns_same_circuit_for_chaining() -> None:
    circuit = Circuit(1)

    result = circuit.add_gate(IDENTITY, 0)

    assert result is circuit
