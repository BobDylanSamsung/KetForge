use ketforge_core::{Complex64, Error, Gate, GateOperation, MAX_QUBITS, StateVector};
use rstest::rstest;
use rstest_reuse::{self, *};

mod common;
use common::{TOLERANCE, assert_states_close, norm_sqr, normalized_state, real};

/// Qubit counts and targets covering each distinct shape of the kernel loop:
/// a single pair (1 qubit), the lowest target (stride 1), the highest target
/// (one block), and a middle target (several blocks and stride > 1).
#[template]
#[rstest]
#[case::one_qubit_target_0(1, 0)]
#[case::two_qubits_target_0(2, 0)]
#[case::two_qubits_target_1(2, 1)]
#[case::three_qubits_target_0(3, 0)]
#[case::three_qubits_target_1(3, 1)]
#[case::three_qubits_target_2(3, 2)]
fn qubit_count_and_target_shapes(#[case] n_qubits: usize, #[case] target_qubit: usize) {}

fn apply_gate(state: &mut StateVector, gate: Gate, target: usize) {
    GateOperation::new(state.n_qubits(), gate, target)
        .unwrap()
        .apply(state)
        .unwrap();
}

/// Independent reference: builds the full 2^n x 2^n matrix
/// `I x ... x gate_matrix x ... x I` (gate on `target_qubit`) with Kronecker
/// products, then multiplies it with the state.
///
/// Qubit 0 is the least-significant bit, so the leftmost Kronecker factor is
/// the highest qubit.
fn apply_via_kronecker_product(
    gate_matrix: [[Complex64; 2]; 2],
    target_qubit: usize,
    state: &[Complex64],
) -> Vec<Complex64> {
    let n_qubits = state.len().trailing_zeros() as usize;
    let identity = [[real(1.0), real(0.0)], [real(0.0), real(1.0)]];

    let mut full_matrix = vec![vec![real(1.0)]];
    for qubit in (0..n_qubits).rev() {
        let factor = if qubit == target_qubit {
            gate_matrix
        } else {
            identity
        };
        let size = full_matrix.len();
        let mut enlarged = vec![vec![real(0.0); size * 2]; size * 2];
        for (row, matrix_row) in full_matrix.iter().enumerate() {
            for (column, &entry) in matrix_row.iter().enumerate() {
                for factor_row in 0..2 {
                    for factor_column in 0..2 {
                        enlarged[row * 2 + factor_row][column * 2 + factor_column] =
                            entry * factor[factor_row][factor_column];
                    }
                }
            }
        }
        full_matrix = enlarged;
    }

    full_matrix
        .iter()
        .map(|matrix_row| {
            matrix_row
                .iter()
                .zip(state)
                .map(|(entry, amplitude)| entry * amplitude)
                .sum()
        })
        .collect()
}

/// A fresh n-qubit register is |0...0>: amplitude 1 at index 0, zero elsewhere.
#[rstest]
fn zero_state_has_amplitude_one_at_index_zero_and_zero_elsewhere(
    #[values(1, 2, 3, 4)] n_qubits: usize,
) {
    let expected_length = 1 << n_qubits;

    let state = StateVector::zero(n_qubits).unwrap();

    assert_eq!(state.n_qubits(), n_qubits);
    assert_eq!(state.amplitudes().len(), expected_length);
    assert_eq!(state.amplitudes()[0], real(1.0));
    assert!(
        state.amplitudes()[1..]
            .iter()
            .all(|amplitude| *amplitude == real(0.0))
    );
}

/// A register with no qubits is rejected.
#[test]
fn zero_state_rejects_zero_qubits() {
    let n_qubits = 0;

    let result = StateVector::zero(n_qubits);

    assert_eq!(result, Err(Error::InvalidQubitCount));
}

/// Asking for more than the qubit limit fails with an error that names the limit.
#[test]
fn zero_state_rejects_more_qubits_than_the_limit_and_names_the_limit() {
    let n_qubits = MAX_QUBITS + 1;

    let error = StateVector::zero(n_qubits).unwrap_err();

    assert_eq!(
        error,
        Error::TooManyQubits {
            requested: 29,
            max: 28
        }
    );
    assert!(error.to_string().contains("28"));
}

/// An asymmetric unitary matrix (a rotation) applied to a general state agrees
/// with a dense Kronecker-product matrix built independently in the test.
/// Hadamard and X are symmetric, so only this test would catch swapped
/// off-diagonal entries.
#[apply(qubit_count_and_target_shapes)]
fn custom_gate_matches_dense_kronecker_product_reference(n_qubits: usize, target_qubit: usize) {
    let matrix = [[real(0.6), real(-0.8)], [real(0.8), real(0.6)]];
    let input = normalized_state(n_qubits);
    let mut state = input.clone();
    let expected = apply_via_kronecker_product(matrix, target_qubit, input.amplitudes());

    apply_gate(&mut state, Gate::new(matrix).unwrap(), target_qubit);

    assert_states_close(state.amplitudes(), &expected);
}

/// An X gate on the target qubit moves every amplitude to the index with the
/// target bit flipped (qubit 0 is the least-significant bit).
#[apply(qubit_count_and_target_shapes)]
fn x_gate_flips_the_target_bit_of_every_basis_state_index(n_qubits: usize, target_qubit: usize) {
    let pauli_x = [[real(0.0), real(1.0)], [real(1.0), real(0.0)]];
    let input = normalized_state(n_qubits);
    let mut state = input.clone();
    let target_bit = 1usize << target_qubit;
    let expected: Vec<Complex64> = (0..input.amplitudes().len())
        .map(|index| input.amplitudes()[index ^ target_bit])
        .collect();

    apply_gate(&mut state, Gate::new(pauli_x).unwrap(), target_qubit);

    assert_eq!(state.amplitudes(), expected.as_slice());
}

/// Hadamard on the zero state gives amplitude 1/sqrt(2) at index 0 and at
/// index 2^target.
#[apply(qubit_count_and_target_shapes)]
fn hadamard_on_zero_state_splits_amplitude_between_index_0_and_2_to_the_target(
    n_qubits: usize,
    target_qubit: usize,
) {
    let one_over_sqrt_2 = std::f64::consts::FRAC_1_SQRT_2;
    let mut state = StateVector::zero(n_qubits).unwrap();
    let mut expected = vec![real(0.0); 1 << n_qubits];
    expected[0] = real(one_over_sqrt_2);
    expected[1 << target_qubit] = real(one_over_sqrt_2);

    apply_gate(&mut state, Gate::hadamard(), target_qubit);

    assert_states_close(state.amplitudes(), &expected);
}

/// Applying Hadamard twice on the same qubit restores the original state.
#[apply(qubit_count_and_target_shapes)]
fn hadamard_applied_twice_restores_the_original_state(n_qubits: usize, target_qubit: usize) {
    let input = normalized_state(n_qubits);
    let mut state = input.clone();

    apply_gate(&mut state, Gate::hadamard(), target_qubit);
    apply_gate(&mut state, Gate::hadamard(), target_qubit);

    assert_states_close(state.amplitudes(), input.amplitudes());
}

/// Hadamard on every qubit of a 10-qubit register keeps the norm at 1, which
/// exercises strides and block counts beyond the small shapes above.
#[test]
fn hadamard_on_every_qubit_of_a_ten_qubit_state_preserves_the_norm() {
    let n_qubits = 10;
    let mut state = normalized_state(n_qubits);

    for target_qubit in 0..n_qubits {
        apply_gate(&mut state, Gate::hadamard(), target_qubit);
    }

    assert!((norm_sqr(state.amplitudes()) - 1.0).abs() < TOLERANCE);
}

/// A target qubit beyond the register size is an error and the state is untouched.
#[test]
fn gate_operation_on_out_of_range_qubit_errors_and_leaves_state_unchanged() {
    let input = normalized_state(3);
    let state = input.clone();

    let error = GateOperation::new(state.n_qubits(), Gate::hadamard(), 3).unwrap_err();

    assert_eq!(
        error,
        Error::QubitOutOfRange {
            qubit: 3,
            n_qubits: 3
        }
    );
    assert_eq!(state, input);
}

#[test]
fn into_amplitudes_returns_the_state_amplitudes() {
    let state = normalized_state(2);
    let amplitudes = state.amplitudes().to_vec();

    let consumed = state.into_amplitudes();

    assert_eq!(consumed, amplitudes);
}

/// Amplitudes whose length is a power of two become a state with the matching qubit count.
#[rstest]
fn state_from_amplitudes_keeps_the_amplitudes_and_infers_the_qubit_count(
    #[values(1, 2, 3, 4)] n_qubits: usize,
) {
    let amplitudes = normalized_state(n_qubits).into_amplitudes();

    let state = StateVector::from_amplitudes(amplitudes.clone()).unwrap();

    assert_eq!(state.n_qubits(), n_qubits);
    assert_eq!(state.amplitudes(), amplitudes.as_slice());
}

/// Amplitudes whose length is not a power of two (so not a qubit register) are rejected.
#[rstest]
fn state_from_amplitudes_rejects_a_non_power_of_two_length(#[values(0, 1, 3, 6)] length: usize) {
    let amplitudes = vec![real(1.0); length];

    let result = StateVector::from_amplitudes(amplitudes);

    assert_eq!(result, Err(Error::InvalidStateLength { len: length }));
}

#[test]
fn state_from_amplitudes_rejects_a_non_finite_amplitude() {
    let amplitudes = vec![real(f64::NAN), real(0.0)];

    let result = StateVector::from_amplitudes(amplitudes);

    assert_eq!(result, Err(Error::NonFiniteValue));
}

/// The squared norm may differ from 1 by at most the input tolerance of 1e-8.
#[rstest]
#[case::within_tolerance(0.5e-8, Ok(()))]
#[case::beyond_tolerance(2e-8, Err(Error::NotNormalised))]
fn state_from_amplitudes_checks_the_norm_at_the_tolerance(
    #[case] excess: f64,
    #[case] expected: Result<(), Error>,
) {
    let amplitudes = vec![real((1.0 + excess).sqrt()), real(0.0)];

    let result = StateVector::from_amplitudes(amplitudes);

    assert_eq!(result.map(|_| ()), expected);
}

#[test]
fn probabilities_are_squared_magnitudes_in_basis_order() {
    let state = normalized_state(3);

    let probabilities = state.probabilities();

    let expected: Vec<f64> = state.amplitudes().iter().map(|a| a.norm_sqr()).collect();
    assert_eq!(probabilities, expected);
}
