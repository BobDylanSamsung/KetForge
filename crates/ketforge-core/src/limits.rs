use crate::error::Error;

/// Largest supported qubit count: 2^28 amplitudes x 16 bytes (`Complex64`) = 4 GiB.
/// Each extra qubit doubles memory.
pub const MAX_QUBITS: usize = 28;

/// Largest circuit whose per-step states `Circuit::run_steps` keeps.
pub const MAX_STEP_QUBITS: usize = 12;

/// Absolute tolerance for user-supplied matrices (unitarity) and states (norm).
pub(crate) const INPUT_TOLERANCE: f64 = 1e-8;

/// Checks `1 <= n_qubits <= MAX_QUBITS` without allocating.
pub(crate) fn check_qubit_count(n_qubits: usize) -> Result<(), Error> {
    if n_qubits == 0 {
        return Err(Error::InvalidQubitCount);
    }
    if n_qubits > MAX_QUBITS {
        return Err(Error::TooManyQubits {
            requested: n_qubits,
            max: MAX_QUBITS,
        });
    }
    Ok(())
}

/// Checks `n_qubits <= MAX_STEP_QUBITS` without allocating.
pub(crate) fn check_step_qubits(n_qubits: usize) -> Result<(), Error> {
    if n_qubits > MAX_STEP_QUBITS {
        return Err(Error::TooManyQubits {
            requested: n_qubits,
            max: MAX_STEP_QUBITS,
        });
    }
    Ok(())
}
