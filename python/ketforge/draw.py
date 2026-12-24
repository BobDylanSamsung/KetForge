"""Text circuit diagrams, built from a layout that other renderers can share.

`layout` turns each operation into one column of cells (target, control, cross
or wire) and collects custom gate matrices into a legend. `render` draws those
columns as one row per qubit with connector rows between them, then appends the
legend. Custom gates are labelled `U1`, `U2`, ... so matrices stay out of the
diagram itself.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING, Literal

import numpy as np
import numpy.typing as npt

from ketforge._format import format_angle, matrix_text
from ketforge._ketforge import Operation

if TYPE_CHECKING:
    from ketforge.circuit import Circuit

CUSTOM_MATRIX_TOLERANCE = 1e-8

_WIRE = "─"
_CONTROL = "●"
_CROSS = "┼"
_CONNECTOR = "│"
_SWAP = "×"
_PREFIX_WIDTH = len("q0: ")

_GATE_LABELS = {
    "h": "H",
    "x": "X",
    "y": "Y",
    "z": "Z",
    "s": "S",
    "t": "T",
    "phase": "P",
    "rx": "Rx",
    "ry": "Ry",
    "rz": "Rz",
    "swap": "SWAP",
}


@dataclass(frozen=True)
class Cell:
    """One qubit's cell in one column; `label` is set only for targets."""

    kind: Literal["wire", "control", "target", "cross"]
    label: str | None = None


@dataclass(frozen=True)
class Layout:
    """Columns of cells, one per operation, plus the matrix behind each custom label."""

    columns: list[list[Cell]]
    legend: list[tuple[str, npt.NDArray[np.complex128]]]


def layout(circuit: Circuit) -> Layout:
    """Places each operation of `circuit` in its own column."""
    legend: list[tuple[str, npt.NDArray[np.complex128]]] = []
    columns = []
    for operation in circuit.operations:
        label = _target_label(operation, legend)
        involved = [*operation.targets, *operation.controls]
        first, last = min(involved), max(involved)
        column = []
        for qubit in range(circuit.n_qubits):
            if qubit in operation.targets:
                column.append(Cell("target", label))
            elif qubit in operation.controls:
                column.append(Cell("control"))
            elif first < qubit < last:
                column.append(Cell("cross"))
            else:
                column.append(Cell("wire"))
        columns.append(column)
    return Layout(columns, legend)


def render(circuit: Circuit) -> str:
    """Draws `circuit` as text, with a legend for custom gates."""
    diagram = layout(circuit)
    rows = []
    for qubit in range(circuit.n_qubits):
        cells = [column[qubit] for column in diagram.columns]
        rows.append(_wire_row(qubit, cells, diagram.columns))
        if qubit < circuit.n_qubits - 1:
            rows.append(_connector_row(qubit, diagram.columns))
    text = "\n".join(row.rstrip() for row in rows)
    if diagram.legend:
        entries = "\n".join(f"{label} = {matrix_text(m)}" for label, m in diagram.legend)
        text += f"\n\n{entries}"
    return text


def gate_label(operation: Operation, legend: list[tuple[str, npt.NDArray[np.complex128]]]) -> str:
    """Names the gate (`H`, `Rx(π/2)`, `U1`); custom matrices are added to `legend`."""
    match operation.name:
        case "custom":
            return _custom_label(operation.matrix, legend)
        case name:
            parameters = ",".join(format_angle(theta) for theta in operation.params)
            return _GATE_LABELS[name] + (f"({parameters})" if parameters else "")


def _target_label(
    operation: Operation, legend: list[tuple[str, npt.NDArray[np.complex128]]]
) -> str:
    match operation.name:
        case "swap":
            return _SWAP
        case "x" if operation.controls:
            return "⊕"
        case _:
            return gate_label(operation, legend)


def _custom_label(
    matrix: npt.NDArray[np.complex128], legend: list[tuple[str, npt.NDArray[np.complex128]]]
) -> str:
    for label, known in legend:
        if np.allclose(matrix, known, rtol=0.0, atol=CUSTOM_MATRIX_TOLERANCE):
            return label
    label = f"U{len(legend) + 1}"
    legend.append((label, matrix))
    return label


def _glyph(cell: Cell) -> str:
    match cell.kind:
        case "target":
            return cell.label or ""
        case "control":
            return _CONTROL
        case "cross":
            return _CROSS
        case "wire":
            return _WIRE


def _width(column: list[Cell]) -> int:
    return max(len(_glyph(cell)) for cell in column)


def _wire_row(qubit: int, cells: list[Cell], columns: list[list[Cell]]) -> str:
    row = f"q{qubit}: "
    for cell, column in zip(cells, columns, strict=True):
        width = _width(column)
        if cell.kind == "wire":
            row += _WIRE * (width + 2)
            continue
        glyph = _glyph(cell)
        left = (width - len(glyph)) // 2
        row += _WIRE * (1 + left) + glyph + _WIRE * (1 + width - len(glyph) - left)
    return row


def _connector_row(qubit: int, columns: list[list[Cell]]) -> str:
    row = " " * _PREFIX_WIDTH
    for column in columns:
        width = _width(column)
        involved = [i for i, cell in enumerate(column) if cell.kind in ("target", "control")]
        spans = min(involved) <= qubit < max(involved)
        if spans:
            centre = (width - 1) // 2
            row += " " * (1 + centre) + _CONNECTOR + " " * (width - centre)
        else:
            row += " " * (width + 2)
    return row
