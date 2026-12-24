"""Matplotlib figures of circuits, states and sample counts; needs `ketforge[plot]`."""

from __future__ import annotations

import math
from collections.abc import Mapping
from typing import TYPE_CHECKING, Literal

try:
    import matplotlib
    import matplotlib.pyplot as plt
    from matplotlib.axes import Axes
    from matplotlib.cm import ScalarMappable
    from matplotlib.colors import Normalize
    from matplotlib.patches import Circle, Rectangle
except ImportError as error:
    raise ImportError(
        "ketforge.plot needs matplotlib: run `just setup`, or `pip install matplotlib`"
    ) from error

import numpy as np
import numpy.typing as npt

from ketforge._format import matrix_text
from ketforge._ketforge import StateVector
from ketforge.draw import layout as circuit_layout
from ketforge.explain import explain as explain_circuit

if TYPE_CHECKING:
    from matplotlib.figure import Figure, SubFigure

    from ketforge.circuit import Circuit

_COLUMN_SPACING = 1.0
_BOX_HEIGHT = 0.6
_CHARACTER_WIDTH = 0.13
_BOX_PADDING = 0.25
_DOT_RADIUS = 0.1
_TARGET_RADIUS = 0.2
_SWAP_RADIUS = 0.13
_BLACK = "black"
_PHASE_COLORMAP = "twilight"
_TWO_PI = 2 * math.pi
_MIN_FIGURE_WIDTH = 7.0
_CIRCUIT_ROW = 0.6
_PANEL_HEIGHT = 3.2
_TEXT_LINE_HEIGHT = 0.17
_TEXT_CHAR_WIDTH = 0.085
_COLORBAR_ALLOWANCE = 2.0
_BASIS_ROW = 0.3
_SIDE_WIDTH = 3.0


def plot_circuit(circuit: Circuit, ax: Axes | None = None) -> Axes:
    """Draws `circuit` on `ax`, or on a new figure, from the same layout as `print(circuit)`."""
    diagram = circuit_layout(circuit)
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
                case "target" if cell.label == "×":
                    _draw_swap_target(ax, x, -qubit)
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


def _draw_swap_target(ax: Axes, x: float, y: float) -> None:
    across = [x - _SWAP_RADIUS, x + _SWAP_RADIUS]
    for slope in (1, -1):
        up = [y - slope * _SWAP_RADIUS, y + slope * _SWAP_RADIUS]
        ax.plot(across, up, color=_BLACK, linewidth=1.5, zorder=4, gid="swap")


def plot_state(state: StateVector | npt.ArrayLike, ax: Axes | None = None) -> Axes:
    """Draws probabilities as bars coloured by phase, with little-endian basis labels.

    Raises:
        ValueError: If the number of amplitudes is not a power of two of at least 2.
    """
    if ax is None:
        _, ax = plt.subplots()
    _draw_state(ax, state)
    _add_phase_colorbar(ax.figure, [ax])
    return ax


def _draw_state(ax: Axes, state: StateVector | npt.ArrayLike, *, horizontal: bool = False) -> None:
    amplitudes = np.asarray(state, dtype=np.complex128)
    size = len(amplitudes)
    if size < 2 or size & (size - 1):
        raise ValueError(f"state length must be a power of two of at least 2, got {size}")
    width = size.bit_length() - 1
    phase = np.angle(amplitudes) % _TWO_PI
    kets = [_ket(index, width) for index in range(size)]
    bars = ax.barh if horizontal else ax.bar

    bars(
        range(size),
        np.abs(amplitudes) ** 2,
        color=matplotlib.colormaps[_PHASE_COLORMAP](phase / _TWO_PI),
        edgecolor=_BLACK,
        linewidth=0.5,
    )
    if horizontal:
        ax.set_yticks(range(size), kets)
        ax.invert_yaxis()
        ax.set_xlim(0, 1)
        ax.set_xlabel("probability")
    else:
        ax.set_xticks(range(size), kets)
        ax.tick_params(axis="x", labelrotation=90 if width > 2 else 0)
        ax.set_ylim(0, 1)
        ax.set_ylabel("probability")


def _add_phase_colorbar(figure: Figure | SubFigure, axes: list[Axes]) -> None:
    mappable = ScalarMappable(
        norm=Normalize(0, _TWO_PI), cmap=matplotlib.colormaps[_PHASE_COLORMAP]
    )
    colorbar = figure.colorbar(mappable, ax=axes, label="phase")
    colorbar.set_ticks([0, math.pi, _TWO_PI], labels=["0", "π", "2π"])


def plot_counts(counts: Mapping[str, int], ax: Axes | None = None) -> Axes:
    """Draws sample counts for every basis state in ascending order, zero if unobserved.

    Raises:
        ValueError: If `counts` is empty or its keys are not bitstrings of equal length.
    """
    width = max(map(len, counts), default=0)
    basis = [f"{index:0{width}b}" for index in range(2**width)] if width else []
    if not basis or not counts.keys() <= set(basis):
        raise ValueError("counts must be non-empty bitstrings of equal length")
    if ax is None:
        _, ax = plt.subplots()

    ax.bar(range(len(basis)), [counts.get(key, 0) for key in basis])
    ax.set_xticks(range(len(basis)), [f"|{key}⟩" for key in basis])
    ax.tick_params(axis="x", labelrotation=90 if width > 2 else 0)
    ax.set_ylabel("counts")
    return ax


def _ket(index: int, width: int) -> str:
    return f"|{index:0{width}b}⟩"


def plot_run(
    circuit: Circuit,
    *,
    initial_state: StateVector | npt.ArrayLike | None = None,
    shots: int | None = None,
    seed: int | None = None,
    explain: bool = False,
    layout: Literal["horizontal", "vertical"] = "horizontal",
) -> Figure:
    """Draws the circuit with its input and output states, and optionally counts and text.

    `layout="horizontal"` puts the circuit between the input (left) and output (right) states;
    `layout="vertical"` stacks the circuit above them.

    Raises:
        ValueError: If `seed` is given without `shots`, or `layout` is not recognised.
    """
    if layout not in ("horizontal", "vertical"):
        raise ValueError(f"layout must be 'horizontal' or 'vertical', got {layout!r}")
    if seed is not None and shots is None:
        raise ValueError("seed needs shots: pass shots=... to sample")
    output = circuit.run(initial_state=initial_state)
    text = str(explain_circuit(circuit, initial_state=initial_state)) if explain else None
    has_input = initial_state is not None
    horizontal = layout == "horizontal"

    n_qubits = circuit.n_qubits
    circuit_width = len(circuit_layout(circuit).columns) + 1.5
    circuit_height = _CIRCUIT_ROW * n_qubits + 0.8
    side_height = min(max(_BASIS_ROW * 2**n_qubits, 2.5), 8.0)
    if horizontal:
        heights = [max(circuit_height, side_height)]
        width_ratios = [circuit_width, _SIDE_WIDTH]
        if has_input:
            width_ratios.insert(0, _SIDE_WIDTH)
        width = sum(width_ratios) + 1.0
    else:
        heights = [circuit_height, _PANEL_HEIGHT]
        width_ratios = [1.0, 1.0]
        width = max(_MIN_FIGURE_WIDTH, circuit_width + 1.5)
    top_rows = len(heights)
    if shots is not None:
        heights.append(_PANEL_HEIGHT)
    lines = text.split("\n") if text is not None else []
    if text is not None:
        heights.append(_TEXT_LINE_HEIGHT * len(lines) + 0.4)
        width = max(width, _TEXT_CHAR_WIDTH * max(map(len, lines)) + _COLORBAR_ALLOWANCE)

    figure = plt.figure(figsize=(width, sum(heights)), layout="constrained")
    grid = figure.add_gridspec(len(heights), len(width_ratios), height_ratios=heights)
    grid.set_width_ratios(width_ratios)

    state_axes = []
    if horizontal:
        columns = iter(range(len(width_ratios)))
        input_ax = figure.add_subplot(grid[0, next(columns)]) if has_input else None
        circuit_ax = figure.add_subplot(grid[0, next(columns)])
        output_ax = figure.add_subplot(grid[0, next(columns)])
    else:
        circuit_ax = figure.add_subplot(grid[0, :])
        input_ax = figure.add_subplot(grid[1, 0]) if has_input else None
        output_ax = (
            figure.add_subplot(grid[1, 1], sharey=input_ax)
            if input_ax is not None
            else figure.add_subplot(grid[1, :])
        )
    plot_circuit(circuit, circuit_ax)
    if input_ax is not None:
        assert initial_state is not None
        _draw_state(input_ax, initial_state, horizontal=horizontal)
        input_ax.set_title("input")
        state_axes.append(input_ax)
    _draw_state(output_ax, output, horizontal=horizontal)
    output_ax.set_title("output")
    state_axes.append(output_ax)
    if input_ax is not None and not horizontal:
        output_ax.set_ylabel("")
        output_ax.tick_params(labelleft=False)
    _add_phase_colorbar(figure, state_axes)

    row = top_rows
    if shots is not None:
        counts_ax = figure.add_subplot(grid[row, :])
        plot_counts(output.sample(shots, seed=seed), counts_ax)
        counts_ax.set_title("counts")
        row += 1
    if text is not None:
        text_ax = figure.add_subplot(grid[row, :])
        text_ax.axis("off")
        text_ax.text(0, 1, text, family="monospace", va="top")
    return figure
