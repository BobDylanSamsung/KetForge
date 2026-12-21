import random
from dataclasses import dataclass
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
from tests.common import TOLERANCE, unitary_2x2

FIXED_GATE_NAMES = ("h", "x", "y", "z", "s", "t")
PARAMETRISED_GATE_NAMES = ("phase", "rx", "ry", "rz")
BASE_GATE_KINDS = ("fixed", "parametrised", "custom")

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


@dataclass(frozen=True)
class Operation:
    """Backend-neutral description of one operation applied to both circuits."""

    kind: str
    name: str
    target: int
    controls: tuple[int, ...] = ()
    angle: float | None = None
    matrix: npt.NDArray[np.complex128] | None = None


def _random_qubits(
    rng: random.Random, n_qubits: int, n_controls: int
) -> tuple[int, tuple[int, ...]]:
    """Picks a random target and distinct controls from the other qubits."""
    target = rng.randrange(n_qubits)
    others = [qubit for qubit in range(n_qubits) if qubit != target]
    return target, tuple(rng.sample(others, n_controls))


def _random_operation(
    rng: random.Random, n_qubits: int, kind: str, *, controlled: bool = False
) -> Operation:
    """Builds one random gate of a family, optionally with controls."""
    n_controls = rng.randint(1, min(2, n_qubits - 1)) if controlled else 0
    target, controls = _random_qubits(rng, n_qubits, n_controls)
    match kind:
        case "fixed":
            return Operation("fixed", rng.choice(FIXED_GATE_NAMES), target, controls)
        case "parametrised":
            angle = rng.uniform(-np.pi, np.pi)
            return Operation(
                "parametrised", rng.choice(PARAMETRISED_GATE_NAMES), target, controls, angle=angle
            )
        case "custom":
            theta, phi, lam = (rng.uniform(0.0, 2.0 * np.pi) for _ in range(3))
            matrix = unitary_2x2(theta, phi, lam)
            return Operation("custom", "add_gate", target, controls, matrix=matrix)
        case _:
            raise AssertionError(f"unknown gate kind: {kind}")


def random_operations(rng: random.Random, n_qubits: int) -> list[Operation]:
    """Builds five operations covering fixed, parametrised, custom and controlled gates."""
    requests = [(kind, False) for kind in BASE_GATE_KINDS]
    if n_qubits == 1:
        requests.extend((rng.choice(BASE_GATE_KINDS), False) for _ in range(2))
    else:
        requests.extend((rng.choice(BASE_GATE_KINDS), True) for _ in range(2))
    operations = [
        _random_operation(rng, n_qubits, kind, controlled=controlled)
        for kind, controlled in requests
    ]
    rng.shuffle(operations)
    return operations


def _apply_ketforge(circuit: Circuit, operation: Operation) -> None:
    """Appends the operation to a KetForge circuit through its Python methods."""
    controls = list(operation.controls) or None
    match operation.kind:
        case "fixed":
            getattr(circuit, operation.name)(operation.target, controls=controls)
        case "parametrised":
            assert operation.angle is not None
            getattr(circuit, operation.name)(operation.target, operation.angle, controls=controls)
        case "custom":
            assert operation.matrix is not None
            circuit.add_gate(operation.matrix, operation.target, controls=controls)
        case _:
            raise AssertionError(f"unknown operation kind: {operation.kind}")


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
        _apply_ketforge(circuit, operation)
        _apply_qiskit(reference, operation)
    expected: npt.NDArray[np.complex128] = Statevector(reference).data

    np.testing.assert_allclose(circuit.statevector(), expected, atol=TOLERANCE)
