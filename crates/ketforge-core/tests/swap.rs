use std::f64::consts::FRAC_1_SQRT_2;

use ketforge_core::{Circuit, Error};
use rstest::rstest;

mod common;
use common::{assert_amplitudes, basis_state, complex, real};

const ANGLE: f64 = 0.7;

#[test]
fn swap_moves_a_basis_state_between_qubits() {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.x(0).unwrap();

    circuit.swap(0, 1).unwrap();

    assert_amplitudes(&circuit, &basis_state(2, 2));
}

#[test]
fn swap_exchanges_asymmetric_superposition_amplitudes() {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.h(0).unwrap();
    circuit.x(1).unwrap();
    circuit.phase(0, ANGLE).unwrap();
    let expected = [
        real(0.0),
        real(FRAC_1_SQRT_2),
        real(0.0),
        complex(FRAC_1_SQRT_2 * ANGLE.cos(), FRAC_1_SQRT_2 * ANGLE.sin()),
    ];

    circuit.swap(0, 1).unwrap();

    assert_amplitudes(&circuit, &expected);
}

#[rstest]
#[case::out_of_range(0, 2, Error::QubitOutOfRange { qubit: 2, n_qubits: 2 })]
#[case::duplicate(0, 0, Error::DuplicateQubit { qubit: 0 })]
fn swap_rejects_out_of_range_or_duplicate_qubits_and_leaves_circuit_unchanged(
    #[case] target1: usize,
    #[case] target2: usize,
    #[case] expected: Error,
) {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.h(0).unwrap();
    let state_before = circuit.statevector();

    let error = circuit.swap(target1, target2).unwrap_err();

    assert_eq!(error, expected);
    assert_eq!(circuit.statevector(), state_before);
}
