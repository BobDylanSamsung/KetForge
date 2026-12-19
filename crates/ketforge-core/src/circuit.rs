use crate::error::Error;
use crate::gate::Gate;
use crate::state_vector::StateVector;

/// An ordered list of validated single-qubit gate applications.
#[derive(Debug, Clone)]
pub struct Circuit {
    n_qubits: usize,
    ops: Vec<(Gate, usize)>,
}

impl Circuit {
    /// Creates an empty circuit on `n_qubits` qubits.
    pub fn new(_n_qubits: usize) -> Result<Circuit, Error> {
        todo!()
    }

    pub fn n_qubits(&self) -> usize {
        todo!()
    }

    /// Appends a Hadamard on `target`, leaving the circuit unchanged on error.
    pub fn h(&mut self, _target: usize) -> Result<(), Error> {
        todo!()
    }

    /// Runs the circuit on `|0...0>`.
    pub fn statevector(&self) -> StateVector {
        todo!()
    }
}
