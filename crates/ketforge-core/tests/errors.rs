use ketforge_core::Error;
use rstest::rstest;

#[rstest]
#[case::one_qubit_circuit(
    Error::QubitOutOfRange { qubit: 5, n_qubits: 1 },
    "qubit 5 is out of range for 1 qubit"
)]
#[case::one_qubit_state(
    Error::StateSizeMismatch { expected: 2, actual: 1 },
    "state has 1 qubit; the circuit has 2"
)]
#[case::several_qubits(
    Error::QubitOutOfRange { qubit: 5, n_qubits: 2 },
    "qubit 5 is out of range for 2 qubits"
)]
fn message_counts_qubits_grammatically(#[case] error: Error, #[case] expected: &str) {
    let message = error.to_string();

    assert_eq!(message, expected);
}
