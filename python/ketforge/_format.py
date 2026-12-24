"""Number and matrix formatting shared by the presentation modules."""

from math import gcd, pi

import numpy as np
import numpy.typing as npt

_PI_STEP = pi / 12
_EXACT_TOLERANCE = 1e-9
_INV_SQRT2 = float(np.sqrt(0.5))
_HALF_SQRT3 = float(np.sqrt(3) / 2)
_EXACT_VALUES = ((0.0, "0"), (1.0, "1"), (_INV_SQRT2, "1/√2"), (0.5, "1/2"), (_HALF_SQRT3, "√3/2"))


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
    """Formats a complex number, showing 0, ±1, ±i, ±1/2, ±1/√2 and ±√3/2 exactly."""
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


def matrix_block(matrix: npt.ArrayLike, decimals: int = 3) -> str:
    """Formats a 2-D array one row per line with columns padded to equal width."""
    rows = [[format_complex(entry, decimals) for entry in row] for row in np.asarray(matrix)]
    widths = [max(len(row[column]) for row in rows) for column in range(len(rows[0]))]
    lines = [
        "[" + ", ".join(entry.rjust(width) for entry, width in zip(row, widths, strict=True)) + "]"
        for row in rows
    ]
    return "[" + ",\n ".join(lines) + "]"


def matrix_latex(matrix: npt.ArrayLike, decimals: int = 3) -> str:
    """Formats a 2-D array as a LaTeX `pmatrix`."""
    rows = [
        " & ".join(latex(format_complex(entry, decimals)) for entry in row)
        for row in np.asarray(matrix)
    ]
    return r"\begin{pmatrix}" + r" \\ ".join(rows) + r"\end{pmatrix}"


def latex(text: str) -> str:
    """Converts text produced by this module (kets, `⊗`, `π`, `1/√2`) to LaTeX."""
    replacements = (
        ("√3i/2", r"\tfrac{\sqrt{3}\,i}{2}"),
        ("√3/2", r"\tfrac{\sqrt{3}}{2}"),
        ("i/√2", r"\tfrac{i}{\sqrt{2}}"),
        ("1/√2", r"\tfrac{1}{\sqrt{2}}"),
        ("i/2", r"\tfrac{i}{2}"),
        ("1/2", r"\tfrac{1}{2}"),
        ("⊗", r"\otimes"),
        ("⟩", r"\rangle"),
        ("⟨", r"\langle"),
        ("π", r"\pi"),
        ("−", "-"),
    )
    for old, new in replacements:
        text = text.replace(old, new)
    return text


def format_ket(state: npt.ArrayLike, decimals: int = 3) -> str:
    """Formats a state as a sum of kets with qubit 0 rightmost: `1/√2|00⟩ + 1/√2|11⟩`."""
    amplitudes = np.asarray(state, dtype=np.complex128)
    width = len(amplitudes).bit_length() - 1
    text = ""
    for index, amplitude in enumerate(amplitudes):
        if abs(amplitude) < _EXACT_TOLERANCE:
            continue
        coefficient = format_complex(amplitude, decimals)
        if (
            amplitude.real
            and amplitude.imag
            and abs(amplitude.real) >= _EXACT_TOLERANCE <= abs(amplitude.imag)
        ):
            coefficient = f"({coefficient})"
        negative = coefficient.startswith("-")
        body = coefficient.removeprefix("-")
        body = "" if body == "1" else body
        ket = f"{body}|{index:0{width}b}⟩"
        match (text, negative):
            case ("", True):
                text = f"-{ket}"
            case ("", False):
                text = ket
            case (_, True):
                text += f" - {ket}"
            case _:
                text += f" + {ket}"
    return text


def _round(value: float, decimals: int) -> str:
    text = f"{value:.{decimals}f}".rstrip("0").rstrip(".")
    return "0" if text in ("", "-0") else text


def _real(value: float, decimals: int) -> str:
    for exact, text in _EXACT_VALUES:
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
        case "1/2":
            return f"{text[:-3]}i/2"
        case "√3/2":
            return f"{text[:-4]}√3i/2"
        case _:
            return f"{text}i"
