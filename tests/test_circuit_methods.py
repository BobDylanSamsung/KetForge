import subprocess
import sys

import numpy as np
import pytest
from matplotlib.axes import Axes

import ketforge
from ketforge import Circuit
from ketforge.plot import plot_run

INITIAL = [0, 1, 0, 0]


def _bar_heights(ax: Axes) -> list[float]:
    return [bar.get_height() for bar in ax.containers[0]]


def test_explain_method_passes_initial_state() -> None:
    explanation = Circuit(2).h(0).cx(0, 1).explain(initial_state=INITIAL)

    np.testing.assert_allclose(np.asarray(explanation.steps[0].before), INITIAL)


def test_plot_circuit_method_draws_the_circuit() -> None:
    ax = Circuit(1).h(0).plot_circuit()

    assert [text.get_text() for text in ax.texts] == ["H"]


def test_plot_state_method_plots_the_output_state() -> None:
    circuit = Circuit(2).h(0).cx(0, 1)

    ax = circuit.plot_state(initial_state=INITIAL)

    expected = np.abs(np.asarray(circuit.run(initial_state=INITIAL))) ** 2
    np.testing.assert_allclose(_bar_heights(ax), expected, atol=1e-12)


def test_plot_sample_method_is_seeded() -> None:
    circuit = Circuit(2).h(0).cx(0, 1)

    first = _bar_heights(circuit.plot_sample(100, seed=3))
    second = _bar_heights(circuit.plot_sample(100, seed=3))

    assert first == second
    assert sum(first) == 100


def test_plot_method_matches_plot_run() -> None:
    circuit = Circuit(2).h(0).cx(0, 1)

    figure = circuit.plot(shots=100, seed=1)

    titles = [ax.get_title() for ax in figure.axes]
    assert titles == [ax.get_title() for ax in plot_run(circuit, shots=100, seed=1).axes]


def test_import_and_explain_do_not_load_matplotlib() -> None:
    code = (
        "import sys, ketforge\n"
        "ketforge.Circuit(1).h(0).explain()\n"
        "assert 'matplotlib' not in sys.modules"
    )

    subprocess.run([sys.executable, "-I", "-c", code], check=True)


def test_plot_methods_without_matplotlib_say_how_to_install_it(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setitem(sys.modules, "matplotlib", None)
    monkeypatch.setitem(sys.modules, "matplotlib.axes", None)
    monkeypatch.delitem(sys.modules, "ketforge.plot")
    monkeypatch.delattr(ketforge, "plot")

    with pytest.raises(ImportError, match="pip install matplotlib"):
        Circuit(1).h(0).plot_circuit()


def test_plot_method_passes_layout() -> None:
    with pytest.raises(ValueError, match="layout"):
        Circuit(1).h(0).plot(layout="diagonal")  # type: ignore[arg-type]
