from math import pi

import numpy as np

from ketforge import Circuit

PHASE_MINUS_I = np.array([[1, 0], [0, -1j]])
RY_QUARTER_TURN = np.sqrt(0.5) * np.array([[1, -1], [1, 1]])


def _lines(*lines: str) -> str:
    return "\n".join(lines)


def test_draw_bell() -> None:
    circuit = Circuit(2).h(0).cx(0, 1)

    assert str(circuit) == _lines(
        "q0: ─H──●─",
        "        │",
        "q1: ────⊕─",
    )


def test_draw_control_crosses_middle_wire() -> None:
    circuit = Circuit(3).x(0, controls=[2])

    assert str(circuit) == _lines(
        "q0: ─⊕─",
        "     │",
        "q1: ─┼─",
        "     │",
        "q2: ─●─",
    )


def test_draw_pads_columns_to_widest_label() -> None:
    circuit = Circuit(2).rx(0, pi / 2).h(1)

    assert str(circuit) == _lines(
        "q0: ─Rx(π/2)────",
        "",
        "q1: ──────────H─",
    )


def test_draw_custom_gate_gets_a_numbered_label_and_legend() -> None:
    circuit = Circuit(1).add_gate(PHASE_MINUS_I, 0)

    assert str(circuit) == _lines(
        "q0: ─U1─",
        "",
        "U1 = [[1, 0], [0, -i]]",
    )


def test_draw_distinct_custom_gates_get_distinct_labels() -> None:
    circuit = Circuit(1).add_gate(PHASE_MINUS_I, 0).add_gate(RY_QUARTER_TURN, 0)

    assert str(circuit) == _lines(
        "q0: ─U1──U2─",
        "",
        "U1 = [[1, 0], [0, -i]]",
        "U2 = [[1/√2, -1/√2], [1/√2, 1/√2]]",
    )


def test_draw_repeated_custom_gate_reuses_its_label_within_tolerance() -> None:
    nearly_the_same = np.array([[1, 0], [0, -1j * (1 + 1e-10)]])
    circuit = Circuit(2).add_gate(PHASE_MINUS_I, 0).add_gate(nearly_the_same, 1)

    assert str(circuit) == _lines(
        "q0: ─U1─────",
        "",
        "q1: ─────U1─",
        "",
        "U1 = [[1, 0], [0, -i]]",
    )


def test_draw_three_qubit_circuit_with_controls_above_and_below() -> None:
    circuit = Circuit(3).h(0).cx(0, 1).ccx(0, 1, 2).t(2).cz(2, 0).ry(1, -pi / 4).cp(1, 2, pi / 3)

    assert str(circuit) == _lines(
        "q0: ─H──●──●─────Z───────────────────",
        "        │  │     │",
        "q1: ────⊕──●─────┼──Ry(-π/4)────●────",
        "           │     │              │",
        "q2: ───────⊕──T──●────────────P(π/3)─",
    )


def test_draw_four_qubit_circuit_records_swap_as_three_cnots() -> None:
    circuit = Circuit(4).h(0).h(1).cx(1, 3).s(2).rz(3, pi).ccx(3, 0, 1).swap(0, 3)

    assert str(circuit) == _lines(
        "q0: ─H──────────────────●──●──⊕──●─",
        "                        │  │  │  │",
        "q1: ────H──●────────────⊕──┼──┼──┼─",
        "           │            │  │  │  │",
        "q2: ───────┼──S─────────┼──┼──┼──┼─",
        "           │            │  │  │  │",
        "q3: ───────⊕─────Rz(π)──●──⊕──●──⊕─",
    )
