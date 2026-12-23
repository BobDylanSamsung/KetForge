import importlib
import sys
from math import pi
from pathlib import Path

import matplotlib
import matplotlib.pyplot as plt
import numpy as np
import pytest
from matplotlib.figure import Figure

from ketforge import Circuit, StateVector
from ketforge.plot import plot_circuit, plot_counts, plot_state


def test_plot_circuit_labels_gates_in_column_order() -> None:
    ax = plot_circuit(Circuit(2).h(0).cx(0, 1).rx(1, pi / 2))

    # The controlled-X target is drawn as a circled plus, not as a text label.
    assert [text.get_text() for text in ax.texts] == ["H", "Rx(π/2)"]


def test_plot_circuit_puts_qubit_0_on_the_top_wire() -> None:
    ax = plot_circuit(Circuit(3).h(0))

    wires = [line for line in ax.lines if line.get_gid() == "wire"]
    assert len(wires) == 3
    assert [label.get_text() for label in ax.get_yticklabels()] == ["q0", "q1", "q2"]
    assert list(ax.get_yticks()) == sorted(ax.get_yticks(), reverse=True)


def test_plot_circuit_lists_custom_gate_matrices_in_a_legend() -> None:
    quarter_turn = np.sqrt(0.5) * np.array([[1, -1], [1, 1]])

    ax = plot_circuit(Circuit(1).add_gate(quarter_turn, 0))

    assert [text.get_text() for text in ax.texts] == ["U1", "U1 = [[1/√2, -1/√2], [1/√2, 1/√2]]"]


def test_plot_circuit_draws_into_the_given_axes() -> None:
    _, ax = plt.subplots()

    assert plot_circuit(Circuit(1).h(0), ax=ax) is ax


def test_plot_circuit_saves_svg(tmp_path: Path) -> None:
    ax = plot_circuit(Circuit(2).h(0).cx(0, 1))
    path = tmp_path / "circuit.svg"

    assert isinstance(ax.figure, Figure)
    ax.figure.savefig(path)

    assert "<svg" in path.read_text()


def test_plot_without_matplotlib_names_the_extra(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setitem(sys.modules, "matplotlib", None)
    monkeypatch.setitem(sys.modules, "matplotlib.axes", None)
    monkeypatch.delitem(sys.modules, "ketforge.plot")

    with pytest.raises(ImportError, match=r"ketforge\[plot\]"):
        importlib.import_module("ketforge.plot")


def _bar_heights(ax: matplotlib.axes.Axes) -> list[float]:
    return [bar.get_height() for bar in ax.containers[0]]


def _tick_labels(ax: matplotlib.axes.Axes) -> list[str]:
    return [label.get_text() for label in ax.get_xticklabels()]


@pytest.mark.parametrize(
    "state",
    [
        pytest.param(Circuit(2).h(0).ry(1, 1.0).run(), id="state-vector"),
        pytest.param([0.6, 0.8j, 0, 0], id="array-like"),
    ],
)
def test_plot_state_bar_heights_are_probabilities(state: StateVector | list[complex]) -> None:
    ax = plot_state(state)

    np.testing.assert_allclose(_bar_heights(ax), np.abs(np.asarray(state)) ** 2, atol=1e-12)


def test_plot_state_colours_bars_by_phase() -> None:
    ax = plot_state(Circuit(1).h(0).s(0).run())  # amplitudes 1/√2 and i/√2

    colormap = matplotlib.colormaps["twilight"]
    assert ax.containers[0][0].get_facecolor() == pytest.approx(colormap(0.0))
    assert ax.containers[0][1].get_facecolor() == pytest.approx(colormap(0.25))


def test_plot_state_labels_are_little_endian() -> None:
    ax = plot_state(Circuit(2).x(0).run())  # |01>: qubit 0 set, rightmost bit

    heights = _bar_heights(ax)
    assert _tick_labels(ax)[heights.index(max(heights))] == "01"


def test_plot_state_rejects_a_length_that_is_not_a_power_of_two() -> None:
    with pytest.raises(ValueError, match="power of two"):
        plot_state([1, 0, 0])


def test_plot_counts_sorts_keys_and_uses_counts_as_heights() -> None:
    ax = plot_counts({"11": 3, "00": 5})

    assert _tick_labels(ax) == ["00", "11"]
    assert _bar_heights(ax) == [5, 3]
