"""Number and matrix formatting shared by the presentation modules."""

from math import gcd, pi

import numpy as np
import numpy.typing as npt

_PI_STEP = pi / 12
_EXACT_TOLERANCE = 1e-9
_INV_SQRT2 = float(np.sqrt(0.5))


def format_angle(theta: float, decimals: int = 3) -> str:
    """Formats an angle, showing multiples of pi/12 exactly and rounding the rest."""
    steps = round(theta / _PI_STEP)
    if abs(theta - steps * _PI_STEP) >= _EXACT_TOLERANCE:
        return _round(theta, decimals)
    if steps == 0:
        return "0"
    divisor = gcd(abs(steps), 12)
    numerator, denominator = abs(steps) // divisor, 12 // divisor
    text = "π" if numerator == 1 else f"{numerator}π"
    if denominator != 1:
        text += f"/{denominator}"
    return f"-{text}" if steps < 0 else text


def format_complex(value: complex, decimals: int = 3) -> str:
    """Formats a complex number, showing 0, ±1, ±i and ±1/√2 exactly."""
    value = complex(value)
    real = _real(value.real, decimals)
    imag = _imaginary(value.imag, decimals)
    match (real, imag):
        case (_, None):
            return real
        case ("0", _):
            return imag
        case _:
            return real + (imag if imag.startswith("-") else f"+{imag}")


def matrix_text(matrix: npt.ArrayLike, decimals: int = 3) -> str:
    """Formats a 2-D array on one line, row by row: `[[1, 0], [0, -i]]`."""
    rows = [
        "[" + ", ".join(format_complex(entry, decimals) for entry in row) + "]"
        for row in np.asarray(matrix)
    ]
    return "[" + ", ".join(rows) + "]"


def _round(value: float, decimals: int) -> str:
    text = f"{value:.{decimals}f}".rstrip("0").rstrip(".")
    return "0" if text in ("", "-0") else text


def _real(value: float, decimals: int) -> str:
    for exact, text in ((0.0, "0"), (1.0, "1"), (_INV_SQRT2, "1/√2")):
        if abs(abs(value) - exact) < _EXACT_TOLERANCE:
            return f"-{text}" if value < 0 and exact != 0.0 else text
    return _round(value, decimals)


def _imaginary(value: float, decimals: int) -> str | None:
    """The imaginary term as text (`i`, `-i/√2`, `0.4i`), or `None` when it is zero."""
    text = _real(value, decimals)
    match text.lstrip("-"):
        case "0":
            return None
        case "1":
            return f"{text[:-1]}i"
        case "1/√2":
            return f"{text[:-4]}i/√2"
        case _:
            return f"{text}i"
