use num_complex::Complex64;

use crate::error::Error;
use crate::gate::Gate;

/// Largest supported qubit count: 2^28 amplitudes x 16 bytes (`Complex64`) = 4 GiB.
/// Each extra qubit doubles memory.
pub const MAX_QUBITS: usize = 28;

/// A pure state of `n_qubits` qubits: always exactly 2^n amplitudes.
#[derive(Debug, Clone, PartialEq)]
pub struct StateVector {
    amplitudes: Vec<Complex64>,
    n_qubits: usize,
}

impl StateVector {
    /// Returns the `|0...0>` state of `n_qubits` qubits.
    pub fn zero(_n_qubits: usize) -> Result<StateVector, Error> {
        todo!()
    }

    /// Wraps amplitudes whose length must be a power of two of at least 2.
    pub fn from_amplitudes(_amplitudes: Vec<Complex64>) -> Result<StateVector, Error> {
        todo!()
    }

    pub fn n_qubits(&self) -> usize {
        self.n_qubits
    }

    pub fn amplitudes(&self) -> &[Complex64] {
        &self.amplitudes
    }

    /// Applies `gate` in place; qubit 0 is the least-significant index bit.
    /// Leaves the state unchanged on error.
    pub fn apply(&mut self, gate: &Gate) -> Result<(), Error> {
        let _ = (&gate.matrix, gate.target);
        todo!()
    }
}
