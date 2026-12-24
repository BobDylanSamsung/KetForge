use crate::error::Error;
use crate::gate::Gate;
use crate::state_vector::StateVector;

/// A single-qubit gate applied to a target qubit with zero or more control qubits.
#[derive(Debug, Clone)]
pub struct GateOperation {
    gate: Gate,
    target: usize,
    controls: Vec<usize>,
    control_mask: usize,
}

impl GateOperation {
    /// Builds an uncontrolled gate operation, validating the target qubit.
    pub fn new(n_qubits: usize, gate: Gate, target: usize) -> Result<GateOperation, Error> {
        Self::validate_target(n_qubits, target)?;
        Ok(Self::build(gate, target, Vec::new()))
    }

    /// Builds a controlled gate operation, validating target and control qubits.
    pub fn controlled(
        n_qubits: usize,
        gate: Gate,
        target: usize,
        controls: &[usize],
    ) -> Result<GateOperation, Error> {
        Self::validate_qubits(n_qubits, target, controls)?;
        Ok(Self::build(gate, target, controls.to_vec()))
    }

    pub fn gate(&self) -> &Gate {
        &self.gate
    }

    pub fn target(&self) -> usize {
        self.target
    }

    pub fn controls(&self) -> &[usize] {
        &self.controls
    }

    /// Applies the gate to `state`, leaving the state unchanged on error.
    pub fn apply(&self, state: &mut StateVector) -> Result<(), Error> {
        self.validate_for(state.n_qubits())?;
        self.apply_unchecked(state);
        Ok(())
    }

    pub(crate) fn validate_for(&self, n_qubits: usize) -> Result<(), Error> {
        Self::validate_qubits(n_qubits, self.target, &self.controls)
    }

    pub(crate) fn validate_target(n_qubits: usize, target: usize) -> Result<(), Error> {
        ensure_qubit_in_range(n_qubits, target)
    }

    pub(crate) fn validate_qubits(
        n_qubits: usize,
        target: usize,
        controls: &[usize],
    ) -> Result<(), Error> {
        ensure_qubit_in_range(n_qubits, target)?;
        for (index, &control) in controls.iter().enumerate() {
            ensure_qubit_in_range(n_qubits, control)?;
            if control == target || controls[..index].contains(&control) {
                return Err(Error::DuplicateQubit { qubit: control });
            }
        }
        Ok(())
    }

    pub(crate) fn apply_unchecked(&self, state: &mut StateVector) {
        state.apply_masked(&self.gate, self.target, self.control_mask);
    }

    fn build(gate: Gate, target: usize, controls: Vec<usize>) -> GateOperation {
        let control_mask = controls
            .iter()
            .fold(0, |mask, &control| mask | (1 << control));
        GateOperation {
            gate,
            target,
            controls,
            control_mask,
        }
    }
}

pub(crate) fn ensure_qubit_in_range(n_qubits: usize, qubit: usize) -> Result<(), Error> {
    if qubit >= n_qubits {
        return Err(Error::QubitOutOfRange { qubit, n_qubits });
    }
    Ok(())
}
