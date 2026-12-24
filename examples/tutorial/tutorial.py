"""KetForge tutorial: build, run, explain and plot small circuits."""

import marimo

__generated_with = "0.26.1"
app = marimo.App(width="medium")


@app.cell
def _():
    import marimo as mo
    import matplotlib.pyplot as plt
    import numpy as np

    from ketforge import Circuit, explain
    from ketforge.plot import plot_state

    return Circuit, explain, mo, np, plot_state, plt


@app.cell
def _(mo):
    mo.md(r"""
    # KetForge tutorial

    ## 1. Build a circuit

    A Hadamard followed by a controlled-X makes a Bell pair. Qubit 0 is the top wire.
    """)


@app.cell
def _(Circuit, mo):
    bell = Circuit(2).rx(1, 0.5, controls=[0]).h(0).cx(0, 1)
    mo.plain_text(str(bell))
    return (bell,)


@app.cell
def _(mo):
    mo.md(r"""
    ## 2. Run it

    `run` returns a `StateVector`. In a ket such as $|10\rangle$ qubit 0 is the rightmost bit.
    """)


@app.cell
def _(bell, mo):
    state = bell.run()
    mo.plain_text(
        f"amplitudes:    {state.amplitudes().round(3)}\n"
        f"probabilities: {state.probabilities().round(3)}"
    )
    return (state,)


@app.cell
def _(mo):
    mo.md(r"""
    ## 3. Measure it

    Sampling draws outcomes with those probabilities. A seed makes the counts reproducible.
    """)


@app.cell
def _(bell, mo, state):
    mo.vstack([state.sample(1000, seed=7), bell.plot_sample(1000, seed=7)])


@app.cell
def _(mo):
    mo.md(r"""
    ## 4. See the maths

    `explain` shows each gate, its full-system operator and the state before and after.
    """)


@app.cell
def _(bell, explain):
    explain(bell)


@app.cell
def _(mo):
    mo.md(r"""
    ## 5. Phase, and a different input

    Starting from $|01\rangle$ gives the same probabilities as before but a minus sign.
    Bar height is probability and colour is phase.
    """)


@app.cell
def _(bell):
    bell.plot(initial_state=[0, 1, 0, 0])


@app.cell
def _(mo):
    mo.md(r"""
    ## 6. Rotate a qubit

    Drag the slider. $R_y(\theta)$ and $R_x(\theta)$ both move probability from $|0\rangle$ to
    $|1\rangle$, but give $|1\rangle$ a different phase (colour). $R_z(\theta)$ changes only phase,
    so it follows a Hadamard here: the two bars keep their height while their colours drift apart.
    """)


@app.cell
def _(mo, np):
    theta = mo.ui.slider(0.0, float(np.pi), step=0.05, value=1.0, label="θ (radians)")
    return (theta,)


@app.cell
def _(Circuit, mo, plot_state, plt, theta):
    _rotations = {
        "Ry(θ)": Circuit(1).ry(0, theta.value),
        "Rx(θ)": Circuit(1).rx(0, theta.value),
        "H then Rz(θ)": Circuit(1).h(0).rz(0, theta.value),
    }
    _figure, _axes = plt.subplots(1, len(_rotations), figsize=(12, 3.5), layout="constrained")
    for _ax, (_title, _circuit) in zip(_axes, _rotations.items(), strict=True):
        plot_state(_circuit.run(), _ax).set_title(_title)
    mo.vstack([theta, _figure])


@app.cell
def _(mo):
    mo.md(r"""
    ## 7. Your own gate

    Any 2×2 unitary matrix can be a gate. This one is the square root of X: applying it twice
    flips the qubit.
    """)


@app.cell
def _(Circuit, mo, np):
    sqrt_x = np.array([[1 + 1j, 1 - 1j], [1 - 1j, 1 + 1j]]) / 2
    twice = Circuit(1).add_gate(sqrt_x, 0).add_gate(sqrt_x, 0)
    mo.plain_text(str(twice))
    return (twice,)


@app.cell
def _(explain, twice):
    explain(twice)


if __name__ == "__main__":
    app.run()
