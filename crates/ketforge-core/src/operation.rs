use num_complex::Complex64;

use crate::error::Error;
use crate::gate_operation::{GateOperation, ensure_qubit_in_range};
use crate::limits::check_step_qubits;
use crate::matrix::UnitaryMatrix;
use crate::state_vector::StateVector;

/// One step of a circuit.
#[derive(Debug, Clone)]
pub enum Operation {
    Gate(GateOperation),
    Swap(SwapOperation),
}

/// The amplitude an operation carries from one basis state to another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmplitudeFlow {
    pub from: usize,
    pub to: usize,
    pub amplitude: Complex64,
}

impl Operation {
    /// Splits the operation's effect on `state` into flows between basis states.
    ///
    /// The flows into a basis state sum to its next amplitude. Zero flows are omitted, and the
    /// rest are ordered by `from`, then `to`.
    ///
    /// Returns `Error::TooManyQubits` above `MAX_STEP_QUBITS`, or `Error::QubitOutOfRange` if the
    /// operation does not fit `state`.
    pub fn amplitude_flows(&self, state: &StateVector) -> Result<Vec<AmplitudeFlow>, Error> {
        check_step_qubits(state.n_qubits())?;
        self.validate_for(state.n_qubits())?;

        let mut image = StateVector::zero(state.n_qubits())?;
        let mut flows = Vec::new();
        for (from, &source) in state.amplitudes().iter().enumerate() {
            if source == Complex64::ZERO {
                continue;
            }
            image.set_basis_state(from);
            self.apply_unchecked(&mut image);
            for (to, &entry) in image.amplitudes().iter().enumerate() {
                let amplitude = source * entry;
                if amplitude != Complex64::ZERO {
                    flows.push(AmplitudeFlow {
                        from,
                        to,
                        amplitude,
                    });
                }
            }
        }
        Ok(flows)
    }

    fn validate_for(&self, n_qubits: usize) -> Result<(), Error> {
        match self {
            Operation::Gate(operation) => operation.validate_for(n_qubits),
            Operation::Swap(SwapOperation { targets }) => targets
                .iter()
                .try_for_each(|&target| ensure_qubit_in_range(n_qubits, target)),
        }
    }

    pub(crate) fn apply_unchecked(&self, state: &mut StateVector) {
        match self {
            Operation::Gate(operation) => operation.apply_unchecked(state),
            Operation::Swap(SwapOperation { targets: [a, b] }) => state.swap_qubits(*a, *b),
        }
    }
}

/// An exchange of two distinct qubits.
#[derive(Debug, Clone)]
pub struct SwapOperation {
    targets: [usize; 2],
}

impl SwapOperation {
    /// Builds a swap, validating both qubits.
    pub fn new(n_qubits: usize, target1: usize, target2: usize) -> Result<SwapOperation, Error> {
        ensure_qubit_in_range(n_qubits, target1)?;
        ensure_qubit_in_range(n_qubits, target2)?;
        if target1 == target2 {
            return Err(Error::DuplicateQubit { qubit: target2 });
        }
        Ok(SwapOperation {
            targets: [target1, target2],
        })
    }

    pub fn targets(&self) -> [usize; 2] {
        self.targets
    }

    /// The 4x4 matrix on the two targets; symmetric in their order.
    pub fn matrix(&self) -> UnitaryMatrix<4> {
        let (o, l) = (Complex64::ZERO, Complex64::ONE);
        UnitaryMatrix::new_unchecked([[l, o, o, o], [o, o, l, o], [o, l, o, o], [o, o, o, l]])
    }
}
