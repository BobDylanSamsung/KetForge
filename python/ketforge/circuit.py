"""The public `Circuit`."""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal

import numpy.typing as npt

from ketforge import _ketforge
from ketforge.draw import render
from ketforge.explain import Explanation
from ketforge.explain import explain as _explain

if TYPE_CHECKING:
    from matplotlib.axes import Axes
    from matplotlib.figure import Figure

    from ketforge._ketforge import StateVector


class Circuit(_ketforge.Circuit):
    """A quantum circuit; `str(circuit)` is a text diagram.

    A subclass because a compiled class cannot gain Python methods after it is
    defined, and the native module must not import the Python package.
    """

    def __str__(self) -> str:
        return render(self)

    def __repr__(self) -> str:
        return f"Circuit(n_qubits={self.n_qubits}, operations={len(self.operations)})"

    def explain(
        self, *, initial_state: StateVector | npt.ArrayLike | None = None, decimals: int = 3
    ) -> Explanation:
        """Explains each operation with its operator and the states around it."""
        return _explain(self, initial_state=initial_state, decimals=decimals)

    def plot_circuit(self, ax: Axes | None = None) -> Axes:
        """Draws the circuit with matplotlib."""
        from ketforge import plot

        return plot.plot_circuit(self, ax)

    def plot_state(
        self, *, initial_state: StateVector | npt.ArrayLike | None = None, ax: Axes | None = None
    ) -> Axes:
        """Plots the state after running the circuit."""
        from ketforge import plot

        return plot.plot_state(self.run(initial_state=initial_state), ax)

    def plot_sample(
        self,
        shots: int,
        *,
        seed: int | None = None,
        initial_state: StateVector | npt.ArrayLike | None = None,
        ax: Axes | None = None,
    ) -> Axes:
        """Plots measurement counts from `shots` samples of the final state."""
        from ketforge import plot

        counts = self.run(initial_state=initial_state).sample(shots, seed=seed)
        return plot.plot_counts(counts, ax)

    def plot(
        self,
        *,
        initial_state: StateVector | npt.ArrayLike | None = None,
        shots: int | None = None,
        seed: int | None = None,
        explain: bool = False,
        layout: Literal["horizontal", "vertical"] = "horizontal",
    ) -> Figure:
        """Plots the circuit with its input and output states, and optionally counts and text."""
        from ketforge import plot

        return plot.plot_run(
            self,
            initial_state=initial_state,
            shots=shots,
            seed=seed,
            explain=explain,
            layout=layout,
        )
