use num_complex::Complex64;

/// A single-qubit gate acting on one target qubit.
#[derive(Debug, Clone, PartialEq)]
pub struct Gate {
    pub(crate) matrix: [[Complex64; 2]; 2],
    pub(crate) target: usize,
}

impl Gate {
    /// Creates a gate from a 2x2 matrix and a target qubit.
    pub fn new(matrix: [[Complex64; 2]; 2], target: usize) -> Gate {
        Gate { matrix, target }
    }

    /// Hadamard gate on `target`.
    pub fn hadamard(_target: usize) -> Gate {
        todo!()
    }
}
