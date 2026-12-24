use num_complex::Complex64;

use crate::error::Error;
use crate::gate_operation::{GateOperation, ensure_qubit_in_range};
use crate::matrix::UnitaryMatrix;
use crate::state_vector::StateVector;

/// One step of a circuit.
#[derive(Debug, Clone)]
pub enum Operation {
    Gate(GateOperation),
    Swap(SwapOperation),
}

impl Operation {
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
