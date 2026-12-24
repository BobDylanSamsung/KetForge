use std::f64::consts::FRAC_1_SQRT_2;

use ketforge_core::{Circuit, Complex64, Error, Gate, GateOperation, StateVector};
use rstest::rstest;

mod common;
use common::{assert_states_close, normalized_state, real};

fn controlled_ry() -> Circuit {
    let mut circuit = Circuit::new(3).unwrap();
    let gate = Gate::ry(0.7).unwrap();
    circuit
        .add_gate(GateOperation::controlled(3, gate, 0, &[2]).unwrap())
        .unwrap();
    circuit
}

fn swap() -> Circuit {
    let mut circuit = Circuit::new(3).unwrap();
    circuit.swap(0, 2).unwrap();
    circuit
}

#[rstest]
#[case::controlled_gate(controlled_ry())]
#[case::swap(swap())]
fn amplitude_flows_to_each_basis_state_sum_to_the_next_state(#[case] circuit: Circuit) {
    let before = normalized_state(3);
    let mut after = before.clone();
    circuit.run_on(&mut after).unwrap();

    let flows = circuit.operations()[0].amplitude_flows(&before).unwrap();

    let mut sums = vec![Complex64::ZERO; 8];
    for flow in flows {
        sums[flow.to] += flow.amplitude;
    }
    assert_states_close(&sums, after.amplitudes());
}

#[test]
fn hadamard_on_minus_gives_two_flows_to_zero_that_cancel() {
    let minus =
        StateVector::from_amplitudes(vec![real(FRAC_1_SQRT_2), real(-FRAC_1_SQRT_2)]).unwrap();
    let mut circuit = Circuit::new(1).unwrap();
    circuit.h(0).unwrap();

    let flows = circuit.operations()[0].amplitude_flows(&minus).unwrap();

    let paths: Vec<_> = flows.iter().map(|flow| (flow.from, flow.to)).collect();
    let amplitudes: Vec<_> = flows.iter().map(|flow| flow.amplitude).collect();
    assert_eq!(paths, [(0, 0), (0, 1), (1, 0), (1, 1)]);
    assert_states_close(&amplitudes, &[real(0.5), real(0.5), real(-0.5), real(0.5)]);
}

#[test]
fn amplitude_flows_omit_paths_with_zero_amplitude() {
    let mut circuit = Circuit::new(1).unwrap();
    circuit.x(0).unwrap();
    let zero = StateVector::zero(1).unwrap();

    let flows = circuit.operations()[0].amplitude_flows(&zero).unwrap();

    let paths: Vec<_> = flows.iter().map(|flow| (flow.from, flow.to)).collect();
    assert_eq!(paths, [(0, 1)]);
}

#[rstest]
#[case::above_the_step_limit(13, Error::TooManyQubits { requested: 13, max: 12 })]
#[case::too_small_for_the_operation(2, Error::QubitOutOfRange { qubit: 2, n_qubits: 2 })]
fn amplitude_flows_reject_an_unsuitable_state(#[case] n_qubits: usize, #[case] expected: Error) {
    let state = StateVector::zero(n_qubits).unwrap();

    let error = swap().operations()[0].amplitude_flows(&state).unwrap_err();

    assert_eq!(error, expected);
}
