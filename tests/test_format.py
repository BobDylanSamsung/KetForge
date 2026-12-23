from math import pi

import numpy as np
import pytest
from ketforge._format import format_angle, format_complex, matrix_text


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
        (0.3 + 0.4j, "0.3+0.4i"),
    ],
)
def test_format_complex(value: complex, expected: str) -> None:
    assert format_complex(value) == expected


def test_matrix_text_is_one_line_row_major() -> None:
    assert matrix_text(np.array([[1, 0], [0, -1j]])) == "[[1, 0], [0, -i]]"
