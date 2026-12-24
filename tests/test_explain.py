import random
from math import pi

import numpy as np
import pytest

from ketforge import Circuit
from ketforge.explain import explain, factored_form
from tests.common import TOLERANCE, apply_ketforge, random_operations

FOUR_QUBIT_EXPLANATION = """\
Step 1: ry(3, π/3)
  Ry(π/3) on qubit 3

  gate      Ry(π/3) = [[√3/2, -1/2],
                       [ 1/2, √3/2]]
  operator  Ry(π/3) ⊗ I ⊗ I ⊗ I
            [[√3/2,    0,    0,    0,    0,    0,    0,    0, -1/2,    0,    0,    0,    0,    0,    0,    0],
             [   0, √3/2,    0,    0,    0,    0,    0,    0,    0, -1/2,    0,    0,    0,    0,    0,    0],
             [   0,    0, √3/2,    0,    0,    0,    0,    0,    0,    0, -1/2,    0,    0,    0,    0,    0],
             [   0,    0,    0, √3/2,    0,    0,    0,    0,    0,    0,    0, -1/2,    0,    0,    0,    0],
             [   0,    0,    0,    0, √3/2,    0,    0,    0,    0,    0,    0,    0, -1/2,    0,    0,    0],
             [   0,    0,    0,    0,    0, √3/2,    0,    0,    0,    0,    0,    0,    0, -1/2,    0,    0],
             [   0,    0,    0,    0,    0,    0, √3/2,    0,    0,    0,    0,    0,    0,    0, -1/2,    0],
             [   0,    0,    0,    0,    0,    0,    0, √3/2,    0,    0,    0,    0,    0,    0,    0, -1/2],
             [ 1/2,    0,    0,    0,    0,    0,    0,    0, √3/2,    0,    0,    0,    0,    0,    0,    0],
             [   0,  1/2,    0,    0,    0,    0,    0,    0,    0, √3/2,    0,    0,    0,    0,    0,    0],
             [   0,    0,  1/2,    0,    0,    0,    0,    0,    0,    0, √3/2,    0,    0,    0,    0,    0],
             [   0,    0,    0,  1/2,    0,    0,    0,    0,    0,    0,    0, √3/2,    0,    0,    0,    0],
             [   0,    0,    0,    0,  1/2,    0,    0,    0,    0,    0,    0,    0, √3/2,    0,    0,    0],
             [   0,    0,    0,    0,    0,  1/2,    0,    0,    0,    0,    0,    0,    0, √3/2,    0,    0],
             [   0,    0,    0,    0,    0,    0,  1/2,    0,    0,    0,    0,    0,    0,    0, √3/2,    0],
             [   0,    0,    0,    0,    0,    0,    0,  1/2,    0,    0,    0,    0,    0,    0,    0, √3/2]]
  before    |0000⟩
  after     √3/2|0000⟩ + 1/2|1000⟩

Step 2: x(0, controls=[3])
  X on qubit 0, controlled by qubit 3

  gate      X = [[0, 1],
                 [1, 0]]
  operator  |0⟩⟨0| ⊗ I ⊗ I ⊗ I + |1⟩⟨1| ⊗ I ⊗ I ⊗ X
            [[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
             [0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
             [0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
             [0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
             [0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
             [0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
             [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
             [0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0],
             [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0],
             [0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0],
             [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0],
             [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0],
             [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0],
             [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0],
             [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
             [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]]
  before    √3/2|0000⟩ + 1/2|1000⟩
  after     √3/2|0000⟩ + 1/2|1001⟩"""  # noqa: E501


def test_run_steps_returns_one_state_vector_per_step() -> None:
    circuit = Circuit(1).h(0)

    steps = circuit.run_steps()

    assert len(steps) == 2
    np.testing.assert_allclose(steps[1], circuit.run(), atol=TOLERANCE)


def test_run_steps_starts_at_initial_state() -> None:
    steps = Circuit(1).x(0).run_steps(initial_state=[0, 1])

    np.testing.assert_allclose(steps[0], [0, 1], atol=TOLERANCE)


def test_run_steps_rejects_more_than_twelve_qubits() -> None:
    with pytest.raises(ValueError, match="12"):
        Circuit(13).run_steps()


@pytest.mark.parametrize(
    ("n_qubits", "seed"),
    [(1, 10), (2, 21), (3, 32), (4, 43)],
)
def test_operator_maps_each_step_state_to_next(n_qubits: int, seed: int) -> None:
    circuit = Circuit(n_qubits)
    for operation in random_operations(random.Random(seed), n_qubits):
        apply_ketforge(circuit, operation)

    for step in explain(circuit).steps:
        assert step.operator is not None
        np.testing.assert_allclose(
            step.operator @ np.asarray(step.before), np.asarray(step.after), atol=TOLERANCE
        )


def test_swap_operator_maps_the_state_before_to_the_state_after() -> None:
    circuit = Circuit(3).ry(0, 0.3).ry(1, 0.7).ry(2, 1.1).swap(0, 2)

    step = explain(circuit).steps[-1]

    assert step.operator is not None
    np.testing.assert_allclose(
        step.operator @ np.asarray(step.before), np.asarray(step.after), atol=TOLERANCE
    )


@pytest.mark.parametrize(
    ("circuit", "expected"),
    [
        pytest.param(Circuit(3).h(0), "I ⊗ I ⊗ H", id="uncontrolled"),
        pytest.param(Circuit(2).cx(0, 1), "I ⊗ |0⟩⟨0| + X ⊗ |1⟩⟨1|", id="one-control"),
        pytest.param(
            Circuit(3).ccx(0, 1, 2),
            "I ⊗ I ⊗ I − I ⊗ |1⟩⟨1| ⊗ |1⟩⟨1| + X ⊗ |1⟩⟨1| ⊗ |1⟩⟨1|",
            id="several-controls",
        ),
        pytest.param(
            Circuit(3).swap(0, 2),
            "|0⟩⟨0| ⊗ I ⊗ |0⟩⟨0| + |1⟩⟨1| ⊗ I ⊗ |1⟩⟨1| + |0⟩⟨1| ⊗ I ⊗ |1⟩⟨0| + |1⟩⟨0| ⊗ I ⊗ |0⟩⟨1|",
            id="swap",
        ),
    ],
)
def test_factored_form(circuit: Circuit, expected: str) -> None:
    operation = circuit.operations[0]

    assert factored_form(operation, circuit.n_qubits) == expected


@pytest.mark.parametrize(
    ("n_qubits", "has_dense_operator"),
    [pytest.param(4, True, id="at-limit"), pytest.param(5, False, id="above-limit")],
)
def test_dense_operator_shown_up_to_max_operator_qubits(
    n_qubits: int, has_dense_operator: bool
) -> None:
    step = explain(Circuit(n_qubits).h(0)).steps[0]

    assert (step.operator is not None) == has_dense_operator


def test_explanation_text_shows_operator_and_kets() -> None:
    text = str(explain(Circuit(2).h(0).cx(0, 1)))

    assert "I ⊗ |0⟩⟨0| + X ⊗ |1⟩⟨1|" in text
    assert "1/√2|00⟩ + 1/√2|11⟩" in text


def test_explanation_renders_latex() -> None:
    latex = explain(Circuit(2).cx(0, 1))._repr_latex_()

    assert latex.startswith("$$")
    assert r"\otimes" in latex
    assert r"\begin{pmatrix}" in latex


@pytest.mark.parametrize(
    ("circuit", "header", "description"),
    [
        pytest.param(Circuit(1).h(0), "Step 1: h(0)", "H on qubit 0", id="h"),
        pytest.param(Circuit(1).x(0), "Step 1: x(0)", "X on qubit 0", id="x"),
        pytest.param(Circuit(1).y(0), "Step 1: y(0)", "Y on qubit 0", id="y"),
        pytest.param(Circuit(1).z(0), "Step 1: z(0)", "Z on qubit 0", id="z"),
        pytest.param(Circuit(1).s(0), "Step 1: s(0)", "S on qubit 0", id="s"),
        pytest.param(Circuit(1).t(0), "Step 1: t(0)", "T on qubit 0", id="t"),
        pytest.param(
            Circuit(1).phase(0, pi / 3), "Step 1: phase(0, π/3)", "P(π/3) on qubit 0", id="phase"
        ),
        pytest.param(Circuit(1).rx(0, pi / 3), "Step 1: rx(0, π/3)", "Rx(π/3) on qubit 0", id="rx"),
        pytest.param(Circuit(1).ry(0, pi / 4), "Step 1: ry(0, π/4)", "Ry(π/4) on qubit 0", id="ry"),
        pytest.param(Circuit(1).rz(0, pi / 6), "Step 1: rz(0, π/6)", "Rz(π/6) on qubit 0", id="rz"),
        pytest.param(
            Circuit(2).rx(1, pi / 2, controls=[0]),
            "Step 1: rx(1, π/2, controls=[0])",
            "Rx(π/2) on qubit 1, controlled by qubit 0",
            id="parameter-and-control",
        ),
        pytest.param(
            Circuit(3).swap(2, 0), "Step 1: swap(2, 0)", "SWAP on qubits 2 and 0", id="swap"
        ),
        pytest.param(
            Circuit(1).add_gate(np.eye(2), 0),
            "Step 1: add_gate(U1, 0)",
            "U1 on qubit 0",
            id="custom",
        ),
    ],
)
def test_explanation_step_names_the_call_and_describes_it(
    circuit: Circuit, header: str, description: str
) -> None:
    lines = str(explain(circuit)).splitlines()

    assert lines[0] == header
    assert lines[1].strip() == description


def test_explanation_places_a_distant_control_on_four_qubits() -> None:
    # Control on the leftmost qubit, target on the rightmost, two idle qubits between.
    explanation = explain(Circuit(4).ry(3, pi / 3).x(0, controls=[3]))

    assert str(explanation) == FOUR_QUBIT_EXPLANATION


def test_latex_escapes_underscores_in_the_call() -> None:
    circuit = Circuit(1).add_gate([[0.5 + 0.5j, 0.5 - 0.5j], [0.5 - 0.5j, 0.5 + 0.5j]], 0)

    source = explain(circuit).latex()

    assert r"add\_gate(U1, 0)" in source
