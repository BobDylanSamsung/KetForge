use std::fmt;

/// Formats a qubit count with its unit, as used in error messages.
pub fn count_qubits(n_qubits: usize) -> String {
    match n_qubits {
        1 => "1 qubit".to_string(),
        _ => format!("{n_qubits} qubits"),
    }
}

/// Errors raised by the simulation core.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// More qubits requested than `MAX_QUBITS`.
    TooManyQubits { requested: usize, max: usize },
    /// A circuit needs at least one qubit.
    InvalidQubitCount,
    /// A qubit index is not below the number of qubits.
    QubitOutOfRange { qubit: usize, n_qubits: usize },
    /// A control or target qubit appears more than once in one gate application.
    DuplicateQubit { qubit: usize },
    /// A state length is not a power of two (at least 2).
    InvalidStateLength { len: usize },
    /// A gate parameter, matrix entry or amplitude is NaN or infinite.
    NonFiniteValue,
    /// A gate matrix is not unitary.
    NotUnitary,
    /// A state's squared norm differs from 1 by more than the input tolerance.
    NotNormalised,
    /// A state's qubit count differs from the circuit's.
    StateSizeMismatch { expected: usize, actual: usize },
    /// Sampling was asked for zero shots.
    InvalidShots,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::TooManyQubits { requested, max } => {
                write!(f, "{requested} qubits requested; the limit is {max}")
            }
            Error::InvalidQubitCount => write!(f, "at least one qubit is required"),
            Error::QubitOutOfRange { qubit, n_qubits } => {
                let count = count_qubits(*n_qubits);
                write!(f, "qubit {qubit} is out of range for {count}")
            }
            Error::DuplicateQubit { qubit } => {
                write!(f, "qubit {qubit} appears more than once")
            }
            Error::InvalidStateLength { len } => {
                write!(f, "state length {len} is not a power of two of at least 2")
            }
            Error::NonFiniteValue => write!(f, "input values must be finite"),
            Error::NotUnitary => write!(f, "gate matrix is not unitary"),
            Error::NotNormalised => write!(f, "state is not normalised"),
            Error::StateSizeMismatch { expected, actual } => {
                let actual = count_qubits(*actual);
                write!(f, "state has {actual}; the circuit has {expected}")
            }
            Error::InvalidShots => write!(f, "shots must be at least 1"),
        }
    }
}

impl std::error::Error for Error {}
