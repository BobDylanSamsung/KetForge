import numpy as np
import numpy.typing as npt

TOLERANCE = 1e-12


def unitary_2x2(theta: float, phi: float, lam: float) -> npt.NDArray[np.complex128]:
    cos = np.cos(theta / 2)
    sin = np.sin(theta / 2)
    return np.array(
        [
            [cos, -np.exp(1j * lam) * sin],
            [np.exp(1j * phi) * sin, np.exp(1j * (phi + lam)) * cos],
        ],
        dtype=np.complex128,
    )
