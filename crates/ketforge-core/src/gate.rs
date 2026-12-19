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
}
