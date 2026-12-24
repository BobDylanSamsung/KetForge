//! Simulation core for KetForge. Has no Python dependency.

mod circuit;
mod error;
mod gate;
mod gate_operation;
mod limits;
mod matrix;
mod operation;
mod state_vector;

pub use circuit::Circuit;
pub use error::{Error, count_qubits};
pub use gate::{Gate, GateKind};
pub use gate_operation::GateOperation;
pub use limits::{MAX_QUBITS, MAX_STEP_QUBITS};
pub use matrix::UnitaryMatrix;
pub use num_complex::Complex64;
pub use operation::{AmplitudeFlow, Operation, SwapOperation};
pub use state_vector::StateVector;

/// Returns the crate version.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_non_empty() {
        assert!(!version().is_empty());
    }
}
