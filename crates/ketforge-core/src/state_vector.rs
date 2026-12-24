use std::collections::BTreeMap;

use num_complex::Complex64;
use rand_core::Rng;

use crate::error::Error;
use crate::gate::Gate;
use crate::gate_operation::ensure_qubit_in_range;
use crate::limits::{INPUT_TOLERANCE, check_qubit_count};

/// A pure state of `n_qubits` qubits: always exactly 2^n amplitudes.
#[derive(Debug, Clone, PartialEq)]
pub struct StateVector {
    amplitudes: Vec<Complex64>,
    n_qubits: usize,
}

/// Maps a random `u64` to a uniform `f64` in `[0, total)`.
///
/// Keeps the top 53 bits so every value is exactly representable and the result never
/// reaches `total`. Scaling by `total` absorbs the norm drift `from_amplitudes` allows.
fn draw_to_unit_range(draw: u64, total: f64) -> f64 {
    const SCALE: f64 = 1.0 / (1u64 << 53) as f64;
    (draw >> 11) as f64 * SCALE * total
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

    /// Returns the Bloch vector `[x, y, z]` of one qubit, ignoring the others.
    ///
    /// Its length is 1 when the qubit is unentangled and 0 when it is maximally entangled.
    pub fn bloch_vector(&self, qubit: usize) -> Result<[f64; 3], Error> {
        ensure_qubit_in_range(self.n_qubits, qubit)?;
        let bit = 1usize << qubit;
        let mut coherence = Complex64::ZERO;
        let mut z = 0.0;
        for (i, a0) in self.amplitudes.iter().enumerate() {
            if i & bit == 0 {
                let a1 = self.amplitudes[i | bit];
                coherence += a0.conj() * a1;
                z += a0.norm_sqr() - a1.norm_sqr();
            }
        }
        Ok([2.0 * coherence.re, 2.0 * coherence.im, z])
    }

    /// Measures every qubit `shots` times and returns the count of each basis index drawn.
    pub fn sample<R: Rng + ?Sized>(
        &self,
        shots: usize,
        rng: &mut R,
    ) -> Result<BTreeMap<usize, usize>, Error> {
        if shots == 0 {
            return Err(Error::InvalidShots);
        }
        // build cdf function for probabilities
        let mut cdf_values = self.probabilities();
        for i in 1..cdf_values.len() {
            cdf_values[i] += cdf_values[i - 1];
        }
        let total = *cdf_values.last().unwrap();

        let mut result = BTreeMap::new();

        // for each binary search cdf for first value >= u
        for _ in 0..shots {
            let u = draw_to_unit_range(rng.next_u64(), total);

            let mut left = 0;
            let mut right = cdf_values.len();

            while left < right {
                let current = left + (right - left) / 2;
                let v = cdf_values[current];
                if u >= v {
                    left = current + 1;
                } else {
                    right = current;
                }
            }

            *result.entry(left).or_insert(0) += 1;
        }
        Ok(result)
    }

    /// Consumes the state and returns its amplitudes without copying.
    pub fn into_amplitudes(self) -> Vec<Complex64> {
        self.amplitudes
    }

    pub(crate) fn set_basis_state(&mut self, index: usize) {
        self.amplitudes.fill(Complex64::ZERO);
        self.amplitudes[index] = Complex64::ONE;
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

    pub(crate) fn swap_qubits(&mut self, a: usize, b: usize) {
        let (a_bit, b_bit) = (1usize << a, 1usize << b);
        for i in 0..self.amplitudes.len() {
            // Visit each pair once, from the index with a set and b clear.
            if i & a_bit != 0 && i & b_bit == 0 {
                self.amplitudes.swap(i, i ^ a_bit ^ b_bit);
            }
        }
    }
}
