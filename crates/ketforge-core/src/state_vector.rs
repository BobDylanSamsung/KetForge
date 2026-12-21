use num_complex::Complex64;

use crate::error::Error;
use crate::gate::Gate;
use crate::limits::{INPUT_TOLERANCE, check_qubit_count};

/// A pure state of `n_qubits` qubits: always exactly 2^n amplitudes.
#[derive(Debug, Clone, PartialEq)]
pub struct StateVector {
    amplitudes: Vec<Complex64>,
    n_qubits: usize,
}

impl StateVector {
    /// Returns the `|0...0>` state of `n_qubits` qubits.
    pub fn zero(n_qubits: usize) -> Result<StateVector, Error> {
        check_qubit_count(n_qubits)?;
        let mut amplitudes = vec![Complex64::new(0.0, 0.0); 1 << n_qubits];
        amplitudes[0] = Complex64::new(1.0, 0.0);
        Ok(StateVector {
            amplitudes,
            n_qubits,
        })
    }

    /// Wraps finite, normalised amplitudes whose length must be a power of two of at least 2.
    pub fn from_amplitudes(amplitudes: Vec<Complex64>) -> Result<StateVector, Error> {
        let len = amplitudes.len();
        if len < 2 || !len.is_power_of_two() {
            return Err(Error::InvalidStateLength { len });
        }
        if amplitudes.iter().any(|x| !x.is_finite()) {
            return Err(Error::NonFiniteValue);
        }
        let norm_sqr: f64 = amplitudes.iter().map(|x| x.norm_sqr()).sum();
        if (norm_sqr - 1.0).abs() > INPUT_TOLERANCE {
            return Err(Error::NotNormalised);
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

    /// Returns the Born-rule probability `|a_i|^2` of each basis state.
    pub fn probabilities(&self) -> Vec<f64> {
        self.amplitudes.iter().map(|x| x.norm_sqr()).collect()
    }

    /// Consumes the state and returns its amplitudes without copying.
    pub fn into_amplitudes(self) -> Vec<Complex64> {
        self.amplitudes
    }

    pub(crate) fn apply_masked(&mut self, gate: &Gate, target: usize, control_mask: usize) {
        let m = &gate.matrix;
        let (m00, m01) = (m.get(0, 0), m.get(0, 1));
        let (m10, m11) = (m.get(1, 0), m.get(1, 1));
        let stride = 1usize << target;
        for base in (0..self.amplitudes.len()).step_by(2 * stride) {
            for off in 0..stride {
                let i = base + off;
                if (i & control_mask) != control_mask {
                    continue;
                }
                let (a0, a1) = (self.amplitudes[i], self.amplitudes[i + stride]);
                self.amplitudes[i] = m00 * a0 + m01 * a1;
                self.amplitudes[i + stride] = m10 * a0 + m11 * a1;
            }
        }
    }
}
