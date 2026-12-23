import random
from dataclasses import dataclass

import numpy as np
import numpy.typing as npt

from ketforge import Circuit

TOLERANCE = 1e-12


def unitary_2x2(theta: float, phi: float, lam: float) -> npt.NDArray[np.complex128]:
    cos = np.cos(theta / 2)
    sin = np.sin(theta / 2)
    return np.array(
        [
            [cos, -np.exp(1j * lam) * sin],
            [np.exp(1j * phi) * sin, np.exp(1j * (phi + lam)) * cos],
        ],
        dtype=np.complex128,
    )


FIXED_GATE_NAMES = ("h", "x", "y", "z", "s", "t")
PARAMETRISED_GATE_NAMES = ("phase", "rx", "ry", "rz")
BASE_GATE_KINDS = ("fixed", "parametrised", "custom")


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


def apply_ketforge(circuit: Circuit, operation: Operation) -> None:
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
