//! Helpers shared by the integration test binaries.
#![allow(dead_code)]

use ketforge_core::{Circuit, Complex64, StateVector};

pub const TOLERANCE: f64 = 1e-12;

pub fn complex(real_part: f64, imaginary_part: f64) -> Complex64 {
    Complex64::new(real_part, imaginary_part)
}

pub fn real(value: f64) -> Complex64 {
    complex(value, 0.0)
}

pub fn imag(value: f64) -> Complex64 {
    complex(0.0, value)
}

pub fn basis_state(n_qubits: usize, index: usize) -> Vec<Complex64> {
    let mut amplitudes = vec![real(0.0); 1 << n_qubits];
    amplitudes[index] = real(1.0);
    amplitudes
}

/// Builds a normalised state with distinct, asymmetric amplitudes so that any
/// index mix-up changes the result.
pub fn normalized_state(n_qubits: usize) -> StateVector {
    let mut amplitudes: Vec<Complex64> = (0..1usize << n_qubits)
        .map(|index| complex(1.0 + index as f64, 0.5 * (index * index) as f64 - 1.0))
        .collect();
    let norm = norm_sqr(&amplitudes).sqrt();
    amplitudes
        .iter_mut()
        .for_each(|amplitude| *amplitude /= norm);
    StateVector::from_amplitudes(amplitudes).unwrap()
}

pub fn norm_sqr(state: &[Complex64]) -> f64 {
    state.iter().map(|amplitude| amplitude.norm_sqr()).sum()
}

pub fn assert_states_close(actual: &[Complex64], expected: &[Complex64]) {
    assert_eq!(actual.len(), expected.len());
    for (index, (actual_amplitude, expected_amplitude)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (actual_amplitude - expected_amplitude).norm() < TOLERANCE,
            "index {index}: got {actual_amplitude}, expected {expected_amplitude}"
        );
    }
}

pub fn assert_amplitudes(circuit: &Circuit, expected: &[Complex64]) {
    let state = circuit.statevector();
    assert_states_close(state.amplitudes(), expected);
}
