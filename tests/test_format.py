from math import pi

import numpy as np
import pytest

from ketforge import Circuit
from ketforge._format import (
    format_angle,
    format_complex,
    format_ket,
    latex,
    matrix_block,
    matrix_text,
)


@pytest.mark.parametrize(
    ("theta", "expected"),
    [
        (pi / 2, "π/2"),
        (-pi / 4, "-π/4"),
        (pi, "π"),
        (0.0, "0"),
        (1.0, "1"),
    ],
)
def test_format_angle(theta: float, expected: str) -> None:
    assert format_angle(theta) == expected


@pytest.mark.parametrize(
    ("value", "expected"),
    [
        (0, "0"),
        (-1, "-1"),
        (1j, "i"),
        (-1j, "-i"),
        (np.sqrt(0.5), "1/√2"),
        (-np.sqrt(0.5), "-1/√2"),
        (0.5, "1/2"),
        (-np.sqrt(3) / 2, "-√3/2"),
        (0.5j, "i/2"),
        (-np.sqrt(3) / 2 * 1j, "-√3i/2"),
        (0.3 + 0.4j, "0.3+0.4i"),
    ],
)
def test_format_complex(value: complex, expected: str) -> None:
    assert format_complex(value) == expected


def test_matrix_text_is_one_line_row_major() -> None:
    assert matrix_text(np.array([[1, 0], [0, -1j]])) == "[[1, 0], [0, -i]]"


def test_format_ket_is_little_endian() -> None:
    assert format_ket(Circuit(2).x(0).run()) == "|01⟩"


def test_format_ket_joins_terms_with_coefficients() -> None:
    assert format_ket(Circuit(2).h(0).cx(0, 1).run()) == "1/√2|00⟩ + 1/√2|11⟩"


def test_matrix_block_pads_columns_to_the_widest_entry() -> None:
    h = np.array([[1, 1], [1, -1]]) / np.sqrt(2)

    assert matrix_block(h) == "[[1/√2,  1/√2],\n [1/√2, -1/√2]]"


@pytest.mark.parametrize(
    ("text", "expected"),
    [
        ("1/√2", r"\tfrac{1}{\sqrt{2}}"),
        ("-i/√2", r"-\tfrac{i}{\sqrt{2}}"),
        ("1/2", r"\tfrac{1}{2}"),
        ("i/2", r"\tfrac{i}{2}"),
        ("√3/2", r"\tfrac{\sqrt{3}}{2}"),
        ("√3i/2", r"\tfrac{\sqrt{3}\,i}{2}"),
    ],
)
def test_latex_writes_exact_fractions(text: str, expected: str) -> None:
    assert latex(text) == expected
