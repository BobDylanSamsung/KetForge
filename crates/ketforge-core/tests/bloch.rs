use ketforge_core::{Circuit, Error, StateVector};
use rstest::rstest;

mod common;
use common::TOLERANCE;

fn assert_bloch(actual: [f64; 3], expected: [f64; 3]) {
    let close = actual
        .iter()
        .zip(expected)
        .all(|(a, e)| (a - e).abs() < TOLERANCE);
    assert!(close, "got {actual:?}, expected {expected:?}");
}

#[rstest]
#[case::plus_points_along_x(0, [1.0, 0.0, 0.0])]
#[case::plus_i_points_along_y(1, [0.0, 1.0, 0.0])]
#[case::one_points_along_negative_z(2, [0.0, 0.0, -1.0])]
fn bloch_vector_of_a_product_state_points_along_that_qubits_state(
    #[case] qubit: usize,
    #[case] expected: [f64; 3],
) {
    let mut circuit = Circuit::new(3).unwrap();
    circuit.h(0).unwrap();
    circuit.h(1).unwrap();
    circuit.s(1).unwrap();
    circuit.x(2).unwrap();

    let vector = circuit.run().bloch_vector(qubit).unwrap();

    assert_bloch(vector, expected);
}

#[test]
fn bloch_vector_of_a_maximally_entangled_qubit_is_zero() {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.h(0).unwrap();
    circuit.cx(0, 1).unwrap();

    let vector = circuit.run().bloch_vector(0).unwrap();

    assert_bloch(vector, [0.0; 3]);
}

#[test]
fn bloch_vector_rejects_an_out_of_range_qubit() {
    let state = StateVector::zero(2).unwrap();

    let error = state.bloch_vector(2).unwrap_err();

    assert_eq!(
        error,
        Error::QubitOutOfRange {
            qubit: 2,
            n_qubits: 2
        }
    );
}
