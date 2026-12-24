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

/// `f64::sin_cos` can differ in the last bit between platforms, which could change seeded counts.
fn sin_cos(angle: f64) -> (f64, f64) {
    libm::sincos(angle)
}

/// The identity of a gate: a named gate, a parametrised rotation or phase, or a custom matrix.
#[derive(Debug, Clone, PartialEq, Copy)]
pub enum GateKind {
    H,
    X,
    Y,
    Z,
    S,
    T,
    Phase(f64),
    Rx(f64),
    Ry(f64),
    Rz(f64),
    Custom(UnitaryMatrix<2>),
}

/// A single-qubit gate: a 2x2 matrix, independent of the qubit it is applied to.
///
/// Gates are equal when their matrices are equal; `kind` records how a gate was specified.
#[derive(Debug, Clone)]
pub struct Gate {
    pub(crate) matrix: UnitaryMatrix<2>,
    pub(crate) kind: GateKind,
}

impl PartialEq for Gate {
    fn eq(&self, other: &Self) -> bool {
        self.matrix == other.matrix
    }
}

/// The named kind whose matrix `matrix` matches within tolerance, else `Custom`.
fn recognise(matrix: UnitaryMatrix<2>) -> GateKind {
    [
        Gate::hadamard(),
        Gate::x(),
        Gate::y(),
        Gate::z(),
        Gate::s(),
        Gate::t(),
    ]
    .into_iter()
    .find(|named| named.matrix.approx_eq(&matrix))
    .map_or(GateKind::Custom(matrix), |named| named.kind)
}

impl Gate {
    /// Whether the gates' matrices agree within the input tolerance.
    pub fn approx_eq(&self, other: &Gate) -> bool {
        self.matrix.approx_eq(&other.matrix)
    }

    pub fn matrix(&self) -> UnitaryMatrix<2> {
        self.matrix
    }

    pub fn kind(&self) -> &GateKind {
        &self.kind
    }

    /// Creates a gate from a 2x2 unitary matrix.
    ///
    /// The matrix is kept as given; its kind is a named gate if it matches one within tolerance.
    pub fn new(matrix: [[Complex64; 2]; 2]) -> Result<Gate, Error> {
        let matrix = UnitaryMatrix::new(matrix)?;
        Ok(Gate {
            matrix,
            kind: recognise(matrix),
        })
    }

    pub(crate) fn new_unchecked(matrix: [[Complex64; 2]; 2], kind: GateKind) -> Gate {
        Gate {
            matrix: UnitaryMatrix::new_unchecked(matrix),
            kind,
        }
    }

    /// Hadamard gate.
    pub fn hadamard() -> Gate {
        let h = Complex64::new(FRAC_1_SQRT_2, 0.0);
        Gate::new_unchecked([[h, h], [h, -h]], GateKind::H)
    }

    /// Pauli-X (NOT) gate.
    pub fn x() -> Gate {
        Gate::new_unchecked(
            [
                [Complex64::ZERO, Complex64::ONE],
                [Complex64::ONE, Complex64::ZERO],
            ],
            GateKind::X,
        )
    }

    /// Pauli-Y gate.
    pub fn y() -> Gate {
        Gate::new_unchecked(
            [
                [Complex64::ZERO, -Complex64::I],
                [Complex64::I, Complex64::ZERO],
            ],
            GateKind::Y,
        )
    }

    /// Pauli-Z gate.
    pub fn z() -> Gate {
        Gate::new_unchecked(
            [
                [Complex64::ONE, Complex64::ZERO],
                [Complex64::ZERO, -Complex64::ONE],
            ],
            GateKind::Z,
        )
    }

    /// Phase gate `diag(1, i)`.
    pub fn s() -> Gate {
        Self::phase_unchecked(FRAC_PI_2, GateKind::S)
    }

    /// `diag(1, e^(i*pi/4))`.
    pub fn t() -> Gate {
        Self::phase_unchecked(FRAC_PI_4, GateKind::T)
    }

    /// Phase gate `diag(1, e^(i*theta))`. Returns `Error::NonFiniteValue` if `theta` is not finite.
    pub fn phase(theta: f64) -> Result<Gate, Error> {
        ensure_finite(theta)?;
        let kind = match theta {
            FRAC_PI_2 => GateKind::S,
            FRAC_PI_4 => GateKind::T,
            _ => GateKind::Phase(theta),
        };
        Ok(Self::phase_unchecked(theta, kind))
    }

    fn phase_unchecked(theta: f64, kind: GateKind) -> Gate {
        let (sin, cos) = sin_cos(theta);
        Gate::new_unchecked(
            [
                [Complex64::ONE, Complex64::ZERO],
                [Complex64::ZERO, Complex64::new(cos, sin)],
            ],
            kind,
        )
    }

    /// exp(-i*theta*P/2), for a Pauli matrix P.
    fn pauli_rotation(pauli: &Self, theta: f64, kind: GateKind) -> Self {
        let (sin, cos) = sin_cos(theta / 2.0);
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

        Self::new_unchecked(matrix, kind)
    }

    /// Rotation `exp(-i*theta*X/2)`. Returns `Error::NonFiniteValue` if `theta` is not finite.
    ///
    /// ```text
    /// [[ cos(theta/2), -i*sin(theta/2)],
    ///  [-i*sin(theta/2),  cos(theta/2)]]
    /// ```
    pub fn rx(theta: f64) -> Result<Gate, Error> {
        ensure_finite(theta)?;
        Ok(Self::pauli_rotation(&Self::x(), theta, GateKind::Rx(theta)))
    }

    /// Rotation `exp(-i*theta*Y/2)`. Returns `Error::NonFiniteValue` if `theta` is not finite.
    ///
    /// ```text
    /// [[ cos(theta/2), -sin(theta/2)],
    ///  [ sin(theta/2),  cos(theta/2)]]
    /// ```
    pub fn ry(theta: f64) -> Result<Gate, Error> {
        ensure_finite(theta)?;
        Ok(Self::pauli_rotation(&Self::y(), theta, GateKind::Ry(theta)))
    }

    /// Rotation `exp(-i*theta*Z/2)`. Returns `Error::NonFiniteValue` if `theta` is not finite.
    ///
    /// ```text
    /// [[ e^(-i*theta/2), 0],
    ///  [ 0, e^(i*theta/2)]]
    /// ```
    pub fn rz(theta: f64) -> Result<Gate, Error> {
        ensure_finite(theta)?;
        Ok(Self::pauli_rotation(&Self::z(), theta, GateKind::Rz(theta)))
    }
}
