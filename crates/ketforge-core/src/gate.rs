use num_complex::Complex64;

/// A single-qubit gate: a 2x2 matrix, independent of the qubit it is applied to.
#[derive(Debug, Clone, PartialEq)]
pub struct Gate {
    pub(crate) matrix: [[Complex64; 2]; 2],
}

impl Gate {
    /// Creates a gate from a 2x2 matrix.
    pub fn new(matrix: [[Complex64; 2]; 2]) -> Gate {
        Gate { matrix }
    }

    /// Hadamard gate.
    pub fn hadamard() -> Gate {
        let h = Complex64::new(std::f64::consts::FRAC_1_SQRT_2, 0.0);
        Gate::new([[h, h], [h, -h]])
    }

    /// Pauli-X (NOT) gate.
    pub fn x() -> Gate {
        todo!()
    }

    /// Pauli-Y gate.
    pub fn y() -> Gate {
        todo!()
    }

    /// Pauli-Z gate.
    pub fn z() -> Gate {
        todo!()
    }

    /// Phase gate `diag(1, i)`.
    pub fn s() -> Gate {
        todo!()
    }

    /// `diag(1, e^(i*pi/4))`.
    pub fn t() -> Gate {
        todo!()
    }

    /// `diag(1, e^(i*theta))`.
    pub fn phase(_theta: f64) -> Gate {
        todo!()
    }

    /// Rotation `exp(-i*theta*X/2)`.
    pub fn rx(_theta: f64) -> Gate {
        todo!()
    }

    /// Rotation `exp(-i*theta*Y/2)`.
    pub fn ry(_theta: f64) -> Gate {
        todo!()
    }

    /// Rotation `exp(-i*theta*Z/2)`.
    pub fn rz(_theta: f64) -> Gate {
        todo!()
    }
}
