import importlib
import sys
from math import pi
from pathlib import Path

import matplotlib
import matplotlib.pyplot as plt
import numpy as np
import pytest
from matplotlib.container import BarContainer
from matplotlib.figure import Figure

from ketforge import Circuit, StateVector
from ketforge.explain import explain
from ketforge.plot import plot_circuit, plot_counts, plot_run, plot_state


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


def test_plot_circuit_draws_swap_as_a_cross_on_each_target_without_a_gate_box() -> None:
    ax = plot_circuit(Circuit(3).swap(0, 2))

    crosses = [line for line in ax.lines if line.get_gid() == "swap"]
    assert {float(np.mean(np.asarray(line.get_ydata(), dtype=float))) for line in crosses} == {
        0.0,
        -2.0,
    }
    assert not ax.patches
    assert not ax.texts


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


def test_plot_without_matplotlib_says_how_to_install_it(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setitem(sys.modules, "matplotlib", None)
    monkeypatch.setitem(sys.modules, "matplotlib.axes", None)
    monkeypatch.delitem(sys.modules, "ketforge.plot")

    with pytest.raises(ImportError, match="pip install matplotlib"):
        importlib.import_module("ketforge.plot")


def _bar_heights(ax: matplotlib.axes.Axes) -> list[float]:
    return [bar.get_height() for bar in ax.containers[0]]


def _bar_values(ax: matplotlib.axes.Axes) -> list[float]:
    container = ax.containers[0]
    assert isinstance(container, BarContainer)
    horizontal = container.orientation == "horizontal"
    return [bar.get_width() if horizontal else bar.get_height() for bar in container]


def _is_circuit_panel(ax: matplotlib.axes.Axes) -> bool:
    return any(line.get_gid() == "wire" for line in ax.lines)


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
    assert _tick_labels(ax)[heights.index(max(heights))] == "|01⟩"


def test_plot_state_rejects_a_length_that_is_not_a_power_of_two() -> None:
    with pytest.raises(ValueError, match="power of two"):
        plot_state([1, 0, 0])


def test_plot_counts_shows_every_basis_state_in_order() -> None:
    ax = plot_counts({"11": 3, "00": 5})

    assert _tick_labels(ax) == ["|00⟩", "|01⟩", "|10⟩", "|11⟩"]
    assert _bar_heights(ax) == [5, 0, 0, 3]


def test_plot_counts_rejects_keys_of_unequal_length() -> None:
    with pytest.raises(ValueError, match="equal length"):
        plot_counts({"0": 1, "11": 2})


def _panel(figure: matplotlib.figure.Figure, title: str) -> matplotlib.axes.Axes:
    return next(ax for ax in figure.axes if ax.get_title() == title)


def _panel_titles(figure: matplotlib.figure.Figure) -> list[str]:
    return [ax.get_title() for ax in figure.axes if ax.get_title()]


def test_plot_run_shows_circuit_and_output_by_default() -> None:
    figure = plot_run(Circuit(2).h(0).cx(0, 1))

    assert _panel_titles(figure) == ["output"]
    texts = [text.get_text() for ax in figure.axes for text in ax.texts]
    assert not any(text.startswith("Step") for text in texts)


def test_plot_run_adds_an_input_panel_for_an_initial_state() -> None:
    circuit = Circuit(2).h(0).cx(0, 1)

    figure = plot_run(circuit, initial_state=[0, 1, 0, 0])

    assert _panel_titles(figure) == ["input", "output"]
    np.testing.assert_allclose(_bar_values(_panel(figure, "input")), [0, 1, 0, 0])
    expected = np.abs(np.asarray(circuit.run(initial_state=[0, 1, 0, 0]))) ** 2
    np.testing.assert_allclose(_bar_values(_panel(figure, "output")), expected, atol=1e-12)


def test_plot_run_adds_a_counts_panel_for_shots() -> None:
    figure = plot_run(Circuit(2).h(0).cx(0, 1), shots=100, seed=1)

    assert _panel_titles(figure) == ["output", "counts"]


def test_plot_run_explanation_panel_is_the_explain_text() -> None:
    circuit = Circuit(2).h(0).cx(0, 1)

    figure = plot_run(circuit, initial_state=[0, 1, 0, 0], explain=True)

    texts = [text.get_text() for ax in figure.axes for text in ax.texts]
    assert str(explain(circuit, initial_state=[0, 1, 0, 0])) in texts


def test_plot_run_rejects_seed_without_shots() -> None:
    with pytest.raises(ValueError, match="seed"):
        plot_run(Circuit(1).h(0), seed=1)


def test_plot_run_horizontal_puts_the_circuit_between_input_and_output() -> None:
    figure = plot_run(Circuit(2).h(0).cx(0, 1), initial_state=[0, 1, 0, 0], layout="horizontal")

    input_ax, output_ax = _panel(figure, "input"), _panel(figure, "output")
    circuit_ax = next(ax for ax in figure.axes if _is_circuit_panel(ax))
    assert input_ax.get_position().x0 < circuit_ax.get_position().x0 < output_ax.get_position().x0
    assert [label.get_text() for label in input_ax.get_yticklabels()][0] == "|00⟩"


def test_plot_run_vertical_stacks_and_joins_the_state_panels() -> None:
    figure = plot_run(Circuit(2).h(0).cx(0, 1), initial_state=[0, 1, 0, 0], layout="vertical")

    input_ax, output_ax = _panel(figure, "input"), _panel(figure, "output")
    circuit_ax = next(ax for ax in figure.axes if _is_circuit_panel(ax))
    assert circuit_ax.get_position().y0 > input_ax.get_position().y1
    assert input_ax.get_position().x0 < output_ax.get_position().x0
    assert input_ax.get_shared_y_axes().joined(input_ax, output_ax)
    assert output_ax.get_ylabel() == ""
    assert not any(label.get_visible() for label in output_ax.get_yticklabels())


def test_plot_run_rejects_an_unknown_layout() -> None:
    with pytest.raises(ValueError, match="layout"):
        plot_run(Circuit(1).h(0), layout="diagonal")  # type: ignore[arg-type]
