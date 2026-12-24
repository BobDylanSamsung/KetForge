import random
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
    UnitaryGate,
    XGate,
    YGate,
    ZGate,
)
from qiskit.quantum_info import Statevector  # type: ignore[import-untyped]

from ketforge import Circuit
from tests.common import TOLERANCE, Operation, apply_ketforge, random_operations

FIXED_QISKIT_GATES: dict[str, Any] = {
    "h": HGate,
    "x": XGate,
    "y": YGate,
    "z": ZGate,
    "s": SGate,
    "t": TGate,
}
PARAMETRISED_QISKIT_GATES: dict[str, Any] = {
    "phase": PhaseGate,
    "rx": RXGate,
    "ry": RYGate,
    "rz": RZGate,
}


def _apply_qiskit(reference: Any, operation: Operation) -> None:
    """Appends the matching operation to the Qiskit reference circuit."""
    match operation.kind:
        case "fixed":
            gate = FIXED_QISKIT_GATES[operation.name]()
        case "parametrised":
            assert operation.angle is not None
            gate = PARAMETRISED_QISKIT_GATES[operation.name](operation.angle)
        case "custom":
            assert operation.matrix is not None
            gate = UnitaryGate(operation.matrix)
        case _:
            raise AssertionError(f"unknown operation kind: {operation.kind}")

    if operation.controls:
        # Explicit annotated=False avoids Qiskit's deprecation warning.
        gate = gate.control(len(operation.controls), annotated=False)
    reference.append(gate, [*operation.controls, operation.target])


@pytest.mark.parametrize(
    ("n_qubits", "seed"),
    [
        pytest.param(1, 10, id="1q-seed10"),
        pytest.param(1, 11, id="1q-seed11"),
        pytest.param(1, 12, id="1q-seed12"),
        pytest.param(2, 20, id="2q-seed20"),
        pytest.param(2, 21, id="2q-seed21"),
        pytest.param(2, 22, id="2q-seed22"),
        pytest.param(3, 30, id="3q-seed30"),
        pytest.param(3, 31, id="3q-seed31"),
        pytest.param(3, 32, id="3q-seed32"),
        pytest.param(4, 40, id="4q-seed40"),
        pytest.param(4, 41, id="4q-seed41"),
        pytest.param(4, 42, id="4q-seed42"),
    ],
)
def test_random_circuit_matches_qiskit(n_qubits: int, seed: int) -> None:
    """Seeded mixed circuits of one to four qubits agree with Qiskit."""
    rng = random.Random(seed)
    circuit = Circuit(n_qubits)
    reference = QuantumCircuit(n_qubits)
    for operation in random_operations(rng, n_qubits):
        apply_ketforge(circuit, operation)
        _apply_qiskit(reference, operation)
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    np.testing.assert_allclose(circuit.run(), expected, atol=TOLERANCE)
