"""Matplotlib figures of circuits; needs the optional `ketforge[plot]` extra."""

from __future__ import annotations

from typing import TYPE_CHECKING

try:
    import matplotlib.pyplot as plt
    from matplotlib.axes import Axes
    from matplotlib.patches import Circle, Rectangle
except ImportError as error:
    raise ImportError("ketforge.plot needs matplotlib: pip install 'ketforge[plot]'") from error

from ketforge._format import matrix_text
from ketforge.draw import layout

if TYPE_CHECKING:
    from ketforge.circuit import Circuit

_COLUMN_SPACING = 1.0
_BOX_HEIGHT = 0.6
_CHARACTER_WIDTH = 0.13
_BOX_PADDING = 0.25
_DOT_RADIUS = 0.1
_TARGET_RADIUS = 0.2
_BLACK = "black"


def plot_circuit(circuit: Circuit, ax: Axes | None = None) -> Axes:
    """Draws `circuit` on `ax`, or on a new figure, from the same layout as `print(circuit)`."""
    diagram = layout(circuit)
    n_qubits = circuit.n_qubits
    n_columns = len(diagram.columns)
    if ax is None:
        _, ax = plt.subplots(figsize=(max(3.0, n_columns + 1.5), max(1.5, 0.9 * n_qubits)))

    for qubit in range(n_qubits):
        ax.plot(
            [0.5, n_columns + 0.5],
            [-qubit, -qubit],
            color=_BLACK,
            linewidth=1,
            zorder=1,
            gid="wire",
        )
    for index, column in enumerate(diagram.columns):
        x = (index + 1) * _COLUMN_SPACING
        involved = [-q for q, cell in enumerate(column) if cell.kind in ("target", "control")]
        ax.plot([x, x], [min(involved), max(involved)], color=_BLACK, linewidth=1, zorder=2)
        for qubit, cell in enumerate(column):
            match cell.kind:
                case "control":
                    ax.add_patch(Circle((x, -qubit), _DOT_RADIUS, color=_BLACK, zorder=3))
                case "target" if cell.label == "⊕":
                    _draw_not_target(ax, x, -qubit)
                case "target":
                    _draw_gate_box(ax, x, -qubit, cell.label or "")

    if diagram.legend:
        entries = "\n".join(f"{label} = {matrix_text(matrix)}" for label, matrix in diagram.legend)
        ax.text(0.5, -n_qubits + 0.4, entries, ha="left", va="top")

    ax.set_xlim(0.5, n_columns + 0.5)
    ax.set_ylim(-n_qubits + 0.5 - (0.3 * len(diagram.legend)), 0.7)
    ax.set_aspect("equal")
    ax.set_xticks([])
    ax.set_yticks([-qubit for qubit in range(n_qubits)], [f"q{q}" for q in range(n_qubits)])
    ax.tick_params(left=False)
    for spine in ax.spines.values():
        spine.set_visible(False)
    return ax


def _draw_gate_box(ax: Axes, x: float, y: float, label: str) -> None:
    width = max(_BOX_HEIGHT, _CHARACTER_WIDTH * len(label) + _BOX_PADDING)
    box = Rectangle(
        (x - width / 2, y - _BOX_HEIGHT / 2),
        width,
        _BOX_HEIGHT,
        facecolor="white",
        edgecolor=_BLACK,
        zorder=3,
    )
    ax.add_patch(box)
    ax.text(x, y, label, ha="center", va="center", zorder=4)


def _draw_not_target(ax: Axes, x: float, y: float) -> None:
    ax.add_patch(Circle((x, y), _TARGET_RADIUS, facecolor="white", edgecolor=_BLACK, zorder=3))
    ax.plot([x - _TARGET_RADIUS, x + _TARGET_RADIUS], [y, y], color=_BLACK, linewidth=1, zorder=4)
    ax.plot([x, x], [y - _TARGET_RADIUS, y + _TARGET_RADIUS], color=_BLACK, linewidth=1, zorder=4)
