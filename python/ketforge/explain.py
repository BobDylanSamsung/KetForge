"""Step-by-step mathematical explanation of a circuit.

`explain` pairs each operation with the states before and after it, taken from
`Circuit.run_steps`, and with its full-system operator. The operator is built
here as a Kronecker product (qubit n-1 leftmost) because the tensor product is
what the explanation teaches; it is a check on the simulator, never part of
execution. Dense operators are built only up to `MAX_OPERATOR_QUBITS`, beyond
which only the factored form is shown.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING

import numpy as np
import numpy.typing as npt

from ketforge._format import format_angle, format_ket, latex, matrix_block, matrix_latex
from ketforge._ketforge import Operation, StateVector
from ketforge.draw import gate_label

if TYPE_CHECKING:
    from ketforge.circuit import Circuit

MAX_OPERATOR_QUBITS = 4

_ZERO = "|0⟩⟨0|"
_ONE = "|1⟩⟨1|"
# |row⟩⟨col| on the higher target with |col⟩⟨row| on the lower: the four terms of a swap.
_SWAP_TERMS = ((0, 0), (1, 1), (0, 1), (1, 0))
_IDENTITY = np.eye(2, dtype=np.complex128)
_ONE_PROJECTOR = np.diag([0, 1]).astype(np.complex128)
_KEY_WIDTH = 10


@dataclass(frozen=True)
class Step:
    """One operation with the states around it; `operator` is `None` above `MAX_OPERATOR_QUBITS`."""

    operation: Operation
    label: str
    before: StateVector
    after: StateVector
    operator: npt.NDArray[np.complex128] | None


@dataclass(frozen=True)
class Explanation:
    """The steps of a circuit, as text, LaTeX or notebook output."""

    steps: list[Step]
    decimals: int = 3

    def __str__(self) -> str:
        return "\n\n".join(self._text(number, step) for number, step in enumerate(self.steps, 1))

    def latex(self) -> str:
        """Writes the explanation as one display-math block."""
        rows = [
            row
            for number, step in enumerate(self.steps, 1)
            for row in self._latex_rows(number, step)
        ]
        return "$$\\begin{aligned}" + " \\\\ ".join(rows) + "\\end{aligned}$$"

    def _repr_latex_(self) -> str:
        return self.latex()

    def _text(self, number: int, step: Step) -> str:
        factored = factored_form(step.operation, step.before.n_qubits, label=step.label)
        dense = "" if step.operator is None else "\n" + matrix_block(step.operator, self.decimals)
        gate = matrix_block(step.operation.matrix, self.decimals)
        return "\n".join(
            [
                f"Step {number}: {_call(step.operation, step.label)}",
                f"  {_description(step.operation, step.label)}",
                "",
                _field("gate", f"{step.label} = ", gate),
                _field("operator", "", factored + dense),
                _field("before", format_ket(step.before, self.decimals)),
                _field("after", format_ket(step.after, self.decimals)),
            ]
        )

    def _latex_rows(self, number: int, step: Step) -> list[str]:
        operator = latex(factored_form(step.operation, step.before.n_qubits, label=step.label))
        if step.operator is not None:
            operator += " = " + matrix_latex(step.operator, self.decimals)
        call = _call(step.operation, step.label).replace("_", r"\_")
        return [
            rf"\text{{Step {number}: {call}}}",
            rf"\text{{{_description(step.operation, step.label)}}}",
            f"{latex(step.label)} = " + matrix_latex(step.operation.matrix, self.decimals),
            "U = " + operator,
            r"\text{before: } " + latex(format_ket(step.before, self.decimals)),
            r"\text{after: } " + latex(format_ket(step.after, self.decimals)),
        ]


def operator(operation: Operation, n_qubits: int) -> npt.NDArray[np.complex128]:
    """Builds the full-system operator as a Kronecker product, qubit n-1 leftmost."""

    def kron(factors: dict[int, npt.NDArray[np.complex128]]) -> npt.NDArray[np.complex128]:
        product: npt.NDArray[np.complex128] = np.ones((1, 1), dtype=np.complex128)
        for qubit in reversed(range(n_qubits)):
            product = np.kron(product, factors.get(qubit, _IDENTITY)).astype(np.complex128)
        return product

    if operation.name == "swap":
        low, high = sorted(operation.targets)
        total = np.zeros((2**n_qubits, 2**n_qubits), dtype=np.complex128)
        for row, col in _SWAP_TERMS:
            total += kron({high: _outer(row, col), low: _outer(col, row)})
        return total

    (target,) = operation.targets
    on_controls = {control: _ONE_PROJECTOR for control in operation.controls}
    gate = kron({**on_controls, target: operation.matrix})
    if not operation.controls:
        return gate
    return np.eye(2**n_qubits, dtype=np.complex128) - kron(on_controls) + gate


def factored_form(operation: Operation, n_qubits: int, *, label: str | None = None) -> str:
    """Writes the full-system operator as a tensor product, qubit n-1 leftmost.

    Args:
        operation: The operation to write.
        n_qubits: Qubits in the circuit.
        label: Name for the gate; defaults to its diagram label.
    """
    gate = label or gate_label(operation, [])

    def product(factors: dict[int, str]) -> str:
        return " ⊗ ".join(factors.get(q, "I") for q in reversed(range(n_qubits)))

    if operation.name == "swap":
        low, high = sorted(operation.targets)
        return " + ".join(
            product({high: f"|{row}⟩⟨{col}|", low: f"|{col}⟩⟨{row}|"}) for row, col in _SWAP_TERMS
        )

    (target,) = operation.targets
    ones = {control: _ONE for control in operation.controls}
    with_gate = product({**ones, target: gate})
    match len(operation.controls):
        case 0:
            return with_gate
        case 1:
            (control,) = operation.controls
            return f"{product({control: _ZERO})} + {with_gate}"
        case _:
            return f"{product({})} − {product(ones)} + {with_gate}"


def explain(
    circuit: Circuit, *, initial_state: StateVector | npt.ArrayLike | None = None, decimals: int = 3
) -> Explanation:
    """Pairs each operation with its operator and the states before and after it."""
    states = circuit.run_steps(initial_state=initial_state)
    legend: list[tuple[str, npt.NDArray[np.complex128]]] = []
    steps = [
        Step(
            operation,
            gate_label(operation, legend),
            before,
            after,
            operator(operation, circuit.n_qubits)
            if circuit.n_qubits <= MAX_OPERATOR_QUBITS
            else None,
        )
        for operation, before, after in zip(
            circuit.operations, states[:-1], states[1:], strict=True
        )
    ]
    return Explanation(steps, decimals)


def _outer(row: int, col: int) -> npt.NDArray[np.complex128]:
    matrix = np.zeros((2, 2), dtype=np.complex128)
    matrix[row, col] = 1
    return matrix


def _call(operation: Operation, label: str) -> str:
    match operation.name:
        case "custom":
            arguments = [label, *map(str, operation.targets)]
            method = "add_gate"
        case method:
            arguments = [*map(str, operation.targets), *map(format_angle, operation.params)]
    if operation.controls:
        arguments.append(f"controls={list(operation.controls)}")
    return f"{method}({', '.join(arguments)})"


def _description(operation: Operation, label: str) -> str:
    match operation.targets:
        case [target]:
            text = f"{label} on qubit {target}"
        case targets:
            text = f"{label} on qubits {' and '.join(map(str, targets))}"
    match len(operation.controls):
        case 0:
            return text
        case 1:
            return f"{text}, controlled by qubit {operation.controls[0]}"
        case _:
            return f"{text}, controlled by qubits {', '.join(map(str, operation.controls))}"


def _field(key: str, head: str, body: str = "") -> str:
    """Lays out `key`, then `head` and a multi-line `body` aligned under its first line."""
    prefix = "  " + key.ljust(_KEY_WIDTH)
    first, *rest = body.split("\n")
    indent = " " * (len(prefix) + (len(head) if first else 0))
    return "\n".join([prefix + head + first, *(indent + line for line in rest)])
