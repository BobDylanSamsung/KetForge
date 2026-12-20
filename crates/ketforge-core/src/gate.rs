use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4};

use num_complex::Complex64;

use crate::error::Error;
use crate::matrix::UnitaryMatrix;

fn ensure_finite(theta: f64) -> Result<(), Error> {
    if theta.is_finite() {
        Ok(())
    } else {
        Err(Error::NonFiniteValue)
    }
}

/// A single-qubit gate: a 2x2 matrix, independent of the qubit it is applied to.
#[derive(Debug, Clone, PartialEq)]
pub struct Gate {
    pub(crate) matrix: UnitaryMatrix<2>,
}

impl Gate {
    /// Creates a gate from a 2x2 unitary matrix.
    pub fn new(matrix: [[Complex64; 2]; 2]) -> Result<Gate, Error> {
        Ok(Gate {
            matrix: UnitaryMatrix::new(matrix)?,
        })
    }

    pub(crate) fn new_unchecked(matrix: [[Complex64; 2]; 2]) -> Gate {
        Gate {
            matrix: UnitaryMatrix::new_unchecked(matrix),
        }
    }

    /// Hadamard gate.
    pub fn hadamard() -> Gate {
        let h = Complex64::new(FRAC_1_SQRT_2, 0.0);
        Gate::new_unchecked([[h, h], [h, -h]])
    }

    /// Pauli-X (NOT) gate.
    pub fn x() -> Gate {
        Gate::new_unchecked([
            [Complex64::ZERO, Complex64::ONE],
            [Complex64::ONE, Complex64::ZERO],
        ])
    }

    /// Pauli-Y gate.
    pub fn y() -> Gate {
        Gate::new_unchecked([
            [Complex64::ZERO, -Complex64::I],
            [Complex64::I, Complex64::ZERO],
        ])
    }

    /// Pauli-Z gate.
    pub fn z() -> Gate {
        Gate::new_unchecked([
            [Complex64::ONE, Complex64::ZERO],
            [Complex64::ZERO, -Complex64::ONE],
        ])
    }

    /// Phase gate `diag(1, i)`.
    pub fn s() -> Gate {
        Self::phase_unchecked(FRAC_PI_2)
    }

    /// `diag(1, e^(i*pi/4))`.
    pub fn t() -> Gate {
        Self::phase_unchecked(FRAC_PI_4)
    }

    /// Phase gate `diag(1, e^(i*theta))`. Returns `Error::NonFiniteValue` if `theta` is not finite.
    pub fn phase(theta: f64) -> Result<Gate, Error> {
        ensure_finite(theta)?;
        Ok(Self::phase_unchecked(theta))
    }

    fn phase_unchecked(theta: f64) -> Gate {
        Gate::new_unchecked([
            [Complex64::ONE, Complex64::ZERO],
            [Complex64::ZERO, Complex64::from_polar(1.0, theta)],
        ])
    }

    /// exp(-i*theta*P/2), for a Pauli matrix P.
    fn pauli_rotation(pauli: &Self, theta: f64) -> Self {
        let (sin, cos) = (theta / 2.0).sin_cos();
        let factor = -Complex64::I * sin;

        let mut matrix = [[Complex64::ZERO; 2], [Complex64::ZERO; 2]];

        for (row, matrix_row) in matrix.iter_mut().enumerate() {
            for (col, entry) in matrix_row.iter_mut().enumerate() {
                *entry = factor * pauli.matrix.get(row, col);

                if row == col {
                    *entry += cos;
                }
            }
        }

        Self::new_unchecked(matrix)
    }

    /// Rotation `exp(-i*theta*X/2)`. Returns `Error::NonFiniteValue` if `theta` is not finite.
    ///
    /// ```text
    /// [[ cos(theta/2), -i*sin(theta/2)],
    ///  [-i*sin(theta/2),  cos(theta/2)]]
    /// ```
    pub fn rx(theta: f64) -> Result<Gate, Error> {
        ensure_finite(theta)?;
        Ok(Self::pauli_rotation(&Self::x(), theta))
    }

    /// Rotation `exp(-i*theta*Y/2)`. Returns `Error::NonFiniteValue` if `theta` is not finite.
    ///
    /// ```text
    /// [[ cos(theta/2), -sin(theta/2)],
    ///  [ sin(theta/2),  cos(theta/2)]]
    /// ```
    pub fn ry(theta: f64) -> Result<Gate, Error> {
        ensure_finite(theta)?;
        Ok(Self::pauli_rotation(&Self::y(), theta))
    }

    /// Rotation `exp(-i*theta*Z/2)`. Returns `Error::NonFiniteValue` if `theta` is not finite.
    ///
    /// ```text
    /// [[ e^(-i*theta/2), 0],
    ///  [ 0, e^(i*theta/2)]]
    /// ```
    pub fn rz(theta: f64) -> Result<Gate, Error> {
        ensure_finite(theta)?;
        Ok(Self::pauli_rotation(&Self::z(), theta))
    }
}
