use ketforge_core::{Circuit, Error, MAX_QUBITS, StateVector};
use rstest::rstest;

mod common;
use common::{assert_amplitudes, assert_states_close, basis_state, normalized_state, real};

const FRAC_1_SQRT_2: f64 = std::f64::consts::FRAC_1_SQRT_2;

#[rstest]
#[case(1)]
#[case(MAX_QUBITS)]
fn new_circuit_reports_its_qubit_count(#[case] n_qubits: usize) {
    let circuit = Circuit::new(n_qubits).unwrap();

    assert_eq!(circuit.n_qubits(), n_qubits);
}

#[test]
fn new_circuit_runs_to_the_zero_state() {
    let circuit = Circuit::new(2).unwrap();

    assert_amplitudes(&circuit, &basis_state(2, 0));
}

#[rstest]
#[case::zero(0, Error::InvalidQubitCount, "at least one qubit")]
#[case::above_maximum(
    MAX_QUBITS + 1,
    Error::TooManyQubits { requested: MAX_QUBITS + 1, max: MAX_QUBITS },
    "limit is 28"
)]
fn invalid_qubit_count_is_rejected_with_a_clear_error(
    #[case] n_qubits: usize,
    #[case] expected_error: Error,
    #[case] expected_message_fragment: &str,
) {
    let error = Circuit::new(n_qubits).unwrap_err();

    assert_eq!(error, expected_error);
    assert!(error.to_string().contains(expected_message_fragment));
}

#[rstest]
#[case::qubit_0(0, 1)]
#[case::qubit_1(1, 2)]
#[case::qubit_2(2, 4)]
fn hadamard_populates_index_zero_and_the_targets_bit(
    #[case] target: usize,
    #[case] populated_index: usize,
) {
    let mut circuit = Circuit::new(3).unwrap();
    let mut expected = vec![real(0.0); 8];
    expected[0] = real(FRAC_1_SQRT_2);
    expected[populated_index] = real(FRAC_1_SQRT_2);

    circuit.h(target).unwrap();

    assert_amplitudes(&circuit, &expected);
}

#[test]
fn hadamards_on_different_qubits_accumulate() {
    let mut circuit = Circuit::new(2).unwrap();

    circuit.h(0).unwrap();
    circuit.h(1).unwrap();

    assert_amplitudes(&circuit, &[real(0.5); 4]);
}

#[test]
fn hadamard_on_the_first_out_of_range_qubit_is_rejected() {
    let mut circuit = Circuit::new(2).unwrap();

    let result = circuit.h(2);

    assert_eq!(
        result.unwrap_err(),
        Error::QubitOutOfRange {
            qubit: 2,
            n_qubits: 2
        }
    );
}

#[test]
fn rejected_hadamard_leaves_the_circuit_unchanged() {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.h(0).unwrap();
    let state_before = circuit.run();

    let _ = circuit.h(2);

    assert_eq!(circuit.run(), state_before);
}

#[test]
fn run_on_applies_gates_to_the_given_state() {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.x(1).unwrap();
    let mut state = StateVector::from_amplitudes(basis_state(2, 1)).unwrap();

    circuit.run_on(&mut state).unwrap();

    assert_eq!(state.amplitudes(), basis_state(2, 3).as_slice());
}

#[test]
fn run_on_applies_gates_to_a_superposition_with_complex_amplitudes() {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.h(0).unwrap();
    let mut state = normalized_state(2);
    let a = state.amplitudes().to_vec();
    let expected = [
        (a[0] + a[1]) * FRAC_1_SQRT_2,
        (a[0] - a[1]) * FRAC_1_SQRT_2,
        (a[2] + a[3]) * FRAC_1_SQRT_2,
        (a[2] - a[3]) * FRAC_1_SQRT_2,
    ];

    circuit.run_on(&mut state).unwrap();

    assert_states_close(state.amplitudes(), &expected);
}

#[test]
fn run_on_rejects_a_state_with_a_different_qubit_count() {
    let circuit = Circuit::new(2).unwrap();
    let mut state = StateVector::from_amplitudes(basis_state(1, 0)).unwrap();

    let result = circuit.run_on(&mut state);

    assert_eq!(
        result,
        Err(Error::StateSizeMismatch {
            expected: 2,
            actual: 1
        })
    );
}
