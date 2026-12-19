//! Helpers shared by the integration test binaries.
#![allow(dead_code)]

use ketforge_core::{Circuit, Complex64};

pub const TOLERANCE: f64 = 1e-12;

pub fn real(value: f64) -> Complex64 {
    Complex64::new(value, 0.0)
}

pub fn imag(value: f64) -> Complex64 {
    Complex64::new(0.0, value)
}

pub fn basis_state(n_qubits: usize, index: usize) -> Vec<Complex64> {
    let mut amplitudes = vec![real(0.0); 1 << n_qubits];
    amplitudes[index] = real(1.0);
    amplitudes
}

pub fn assert_amplitudes(circuit: &Circuit, expected: &[Complex64]) {
    let state = circuit.statevector();
    let actual = state.amplitudes();
    assert_eq!(actual.len(), expected.len());
    for (index, (a, e)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (a - e).norm() < TOLERANCE,
            "index {index}: got {a}, expected {e}"
        );
    }
}
