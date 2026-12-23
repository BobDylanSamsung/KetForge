use ketforge_core::{Circuit, Error, MAX_STEP_QUBITS, StateVector};
use rstest::rstest;

mod common;
use common::{assert_states_close, basis_state, real};

#[test]
fn run_steps_trace_the_bell_circuit() {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.h(0).unwrap();
    circuit.cx(0, 1).unwrap();
    let h = std::f64::consts::FRAC_1_SQRT_2;

    let steps = circuit.run_steps().unwrap();

    assert_eq!(steps.len(), 3);
    assert_states_close(steps[0].amplitudes(), &basis_state(2, 0));
    assert_states_close(
        steps[1].amplitudes(),
        &[real(h), real(h), real(0.0), real(0.0)],
    );
    assert_states_close(
        steps[2].amplitudes(),
        &[real(h), real(0.0), real(0.0), real(h)],
    );
}

#[test]
fn run_steps_from_starts_at_the_given_state() {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.x(0).unwrap();
    let initial = StateVector::from_amplitudes(basis_state(2, 1)).unwrap();

    let steps = circuit.run_steps_from(&initial).unwrap();

    assert_eq!(steps.len(), 2);
    assert_states_close(steps[0].amplitudes(), &basis_state(2, 1));
    assert_states_close(steps[1].amplitudes(), &basis_state(2, 0));
}

#[rstest]
#[case::at_the_limit(MAX_STEP_QUBITS, true)]
#[case::above_the_limit(MAX_STEP_QUBITS + 1, false)]
fn run_steps_enforce_max_step_qubits(#[case] n_qubits: usize, #[case] allowed: bool) {
    let circuit = Circuit::new(n_qubits).unwrap();

    let result = circuit.run_steps().map(|steps| steps.len());

    match allowed {
        true => assert_eq!(result, Ok(1)),
        false => assert_eq!(
            result,
            Err(Error::TooManyQubits {
                requested: MAX_STEP_QUBITS + 1,
                max: MAX_STEP_QUBITS
            })
        ),
    }
}

#[test]
fn run_steps_from_rejects_a_state_of_the_wrong_size() {
    let circuit = Circuit::new(2).unwrap();
    let initial = StateVector::zero(1).unwrap();

    let result = circuit.run_steps_from(&initial).map(|steps| steps.len());

    assert_eq!(
        result,
        Err(Error::StateSizeMismatch {
            expected: 2,
            actual: 1
        })
    );
}
