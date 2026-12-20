use crate::error::Error;
use crate::gate::Gate;
use crate::state_vector::StateVector;

/// A single-qubit gate applied to a target qubit with zero or more control qubits.
#[derive(Debug, Clone)]
pub struct GateOperation {
    gate: Gate,
    target: usize,
    controls: Vec<usize>,
}

impl GateOperation {
    /// Validates the qubits on an `n_qubits` circuit and builds a gate operation.
    pub fn new(
        _n_qubits: usize,
        _gate: Gate,
        _target: usize,
        _controls: &[usize],
    ) -> Result<GateOperation, Error> {
        todo!()
    }

    /// Applies the gate to `state`, leaving the state unchanged on error.
    pub fn apply(&self, _state: &mut StateVector) -> Result<(), Error> {
        let _ = (&self.gate, self.target, &self.controls);
        todo!()
    }
}
