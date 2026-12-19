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
    pub fn zero(n_qubits: usize) -> Result<StateVector, Error> {
        if n_qubits == 0 {
            return Err(Error::InvalidQubitCount);
        }
        if n_qubits > MAX_QUBITS {
            return Err(Error::TooManyQubits {
                requested: n_qubits,
                max: MAX_QUBITS,
            });
        }
        let mut amplitudes = vec![Complex64::new(0.0, 0.0); 1 << n_qubits];
        amplitudes[0] = Complex64::new(1.0, 0.0);
        Ok(StateVector {
            amplitudes,
            n_qubits,
        })
    }

    /// Wraps amplitudes whose length must be a power of two of at least 2.
    pub fn from_amplitudes(amplitudes: Vec<Complex64>) -> Result<StateVector, Error> {
        let len = amplitudes.len();
        if len < 2 || !len.is_power_of_two() {
            return Err(Error::InvalidStateLength { len });
        }
        Ok(StateVector {
            n_qubits: len.trailing_zeros() as usize,
            amplitudes,
        })
    }

    pub fn n_qubits(&self) -> usize {
        self.n_qubits
    }

    pub fn amplitudes(&self) -> &[Complex64] {
        &self.amplitudes
    }

    /// Applies `gate` to `target` in place; qubit 0 is the least-significant index bit.
    /// Leaves the state unchanged on error.
    pub fn apply(&mut self, gate: &Gate, target: usize) -> Result<(), Error> {
        if target >= self.n_qubits {
            return Err(Error::QubitOutOfRange {
                qubit: target,
                n_qubits: self.n_qubits,
            });
        }
        let m = &gate.matrix;
        let stride = 1usize << target;
        for base in (0..self.amplitudes.len()).step_by(2 * stride) {
            for off in 0..stride {
                let i = base + off;
                let (a0, a1) = (self.amplitudes[i], self.amplitudes[i + stride]);
                self.amplitudes[i] = m[0][0] * a0 + m[0][1] * a1;
                self.amplitudes[i + stride] = m[1][0] * a0 + m[1][1] * a1;
            }
        }
        Ok(())
    }
}
