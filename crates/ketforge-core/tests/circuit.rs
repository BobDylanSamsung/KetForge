use ketforge_core::{Circuit, Complex64, Error, MAX_QUBITS};
use rstest::rstest;

const TOLERANCE: f64 = 1e-12;
const FRAC_1_SQRT_2: f64 = std::f64::consts::FRAC_1_SQRT_2;

fn real(value: f64) -> Complex64 {
    Complex64::new(value, 0.0)
}

fn basis_state(n_qubits: usize, index: usize) -> Vec<Complex64> {
    let mut amplitudes = vec![real(0.0); 1 << n_qubits];
    amplitudes[index] = real(1.0);
    amplitudes
}

fn assert_amplitudes(circuit: &Circuit, expected: &[Complex64]) {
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
    let state_before = circuit.statevector();

    let _ = circuit.h(2);

    assert_eq!(circuit.statevector(), state_before);
}
