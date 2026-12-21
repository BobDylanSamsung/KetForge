use ketforge_core::{Circuit, Complex64, Error, Gate, GateOperation, StateVector};
use rstest::rstest;

mod common;
use common::{assert_states_close, normalized_state, real};

const ANGLE: f64 = 0.7;

fn hadamard_triple() -> Circuit {
    let mut circuit = Circuit::new(3).unwrap();
    circuit.h(0).unwrap();
    circuit.h(1).unwrap();
    circuit.h(2).unwrap();
    circuit
}

#[rstest]
#[case::control_above_target(2, 0, &[1])]
#[case::control_below_target(2, 1, &[0])]
#[case::controls_around_target(3, 1, &[0, 2])]
fn gate_operation_flips_target_only_when_all_controls_are_one(
    #[case] n_qubits: usize,
    #[case] target: usize,
    #[case] controls: &[usize],
) {
    let input = normalized_state(n_qubits);
    let mask = controls
        .iter()
        .fold(0, |mask, &control| mask | (1 << control));
    let target_bit = 1usize << target;
    let expected: Vec<Complex64> = (0..input.amplitudes().len())
        .map(|index| {
            if index & mask == mask {
                input.amplitudes()[index ^ target_bit]
            } else {
                input.amplitudes()[index]
            }
        })
        .collect();
    let mut state = input;
    let operation = GateOperation::controlled(n_qubits, Gate::x(), target, controls).unwrap();

    operation.apply(&mut state).unwrap();

    assert_states_close(state.amplitudes(), &expected);
}

#[test]
fn controlled_rotation_applies_its_matrix_only_to_the_active_pair() {
    let input = normalized_state(2);
    let (sin, cos) = (ANGLE / 2.0).sin_cos();
    let mut expected = input.amplitudes().to_vec();
    let (a0, a1) = (input.amplitudes()[2], input.amplitudes()[3]);
    expected[2] = real(cos) * a0 - real(sin) * a1;
    expected[3] = real(sin) * a0 + real(cos) * a1;
    let mut state = input;
    let operation = GateOperation::controlled(2, Gate::ry(ANGLE).unwrap(), 0, &[1]).unwrap();

    operation.apply(&mut state).unwrap();

    assert_states_close(state.amplitudes(), &expected);
}

#[rstest]
#[case::target_out_of_range(3, &[1], Error::QubitOutOfRange { qubit: 3, n_qubits: 3 })]
#[case::control_out_of_range(0, &[3], Error::QubitOutOfRange { qubit: 3, n_qubits: 3 })]
#[case::control_equals_target(0, &[0], Error::DuplicateQubit { qubit: 0 })]
#[case::duplicate_controls(0, &[1, 2, 1], Error::DuplicateQubit { qubit: 1 })]
#[case::range_before_duplicate(0, &[3, 3], Error::QubitOutOfRange { qubit: 3, n_qubits: 3 })]
#[case::duplicate_before_later_range(0, &[1, 1, 3], Error::DuplicateQubit { qubit: 1 })]
fn gate_operation_rejects_invalid_qubits(
    #[case] target: usize,
    #[case] controls: &[usize],
    #[case] expected: Error,
) {
    let error = GateOperation::controlled(3, Gate::x(), target, controls).unwrap_err();

    assert_eq!(error, expected);
}

#[test]
fn gate_operation_apply_rejects_a_state_too_small_for_its_qubits_and_leaves_it_unchanged() {
    let operation = GateOperation::controlled(3, Gate::x(), 0, &[2]).unwrap();
    let input = StateVector::zero(2).unwrap();
    let mut state = input.clone();

    let error = operation.apply(&mut state).unwrap_err();

    assert_eq!(
        error,
        Error::QubitOutOfRange {
            qubit: 2,
            n_qubits: 2
        }
    );
    assert_eq!(state, input);
}

#[derive(Clone, Copy)]
enum Wrapper {
    Cx,
    Cz,
    Cp,
    Ccx,
}

impl Wrapper {
    fn apply(self, circuit: &mut Circuit) -> Result<(), Error> {
        match self {
            Wrapper::Cx => circuit.cx(2, 0),
            Wrapper::Cz => circuit.cz(2, 0),
            Wrapper::Cp => circuit.cp(2, 0, ANGLE),
            Wrapper::Ccx => circuit.ccx(1, 2, 0),
        }
    }

    fn apply_expected(self, circuit: &mut Circuit) -> Result<(), Error> {
        let (gate, controls): (Gate, Vec<usize>) = match self {
            Wrapper::Cx => (Gate::x(), vec![2]),
            Wrapper::Cz => (Gate::z(), vec![2]),
            Wrapper::Cp => (Gate::phase(ANGLE).unwrap(), vec![2]),
            Wrapper::Ccx => (Gate::x(), vec![1, 2]),
        };
        let operation = GateOperation::controlled(3, gate, 0, &controls).unwrap();
        circuit.add_gate(operation)
    }
}

#[rstest]
#[case::cx(Wrapper::Cx)]
#[case::cz(Wrapper::Cz)]
#[case::cp(Wrapper::Cp)]
#[case::ccx(Wrapper::Ccx)]
fn controlled_wrappers_match_gate_operations(#[case] wrapper: Wrapper) {
    let mut actual = hadamard_triple();
    let mut expected = hadamard_triple();

    wrapper.apply(&mut actual).unwrap();
    wrapper.apply_expected(&mut expected).unwrap();

    assert_eq!(actual.statevector(), expected.statevector());
}

#[test]
fn circuit_add_gate_rejects_a_gate_operation_for_a_larger_circuit_and_leaves_circuit_unchanged() {
    let operation = GateOperation::controlled(3, Gate::x(), 0, &[2]).unwrap();
    let mut circuit = Circuit::new(2).unwrap();
    circuit.h(0).unwrap();
    let state_before = circuit.statevector();

    let error = circuit.add_gate(operation).unwrap_err();

    assert_eq!(
        error,
        Error::QubitOutOfRange {
            qubit: 2,
            n_qubits: 2
        }
    );
    assert_eq!(circuit.statevector(), state_before);
}

#[test]
fn controlled_wrapper_rejects_duplicate_qubits_and_leaves_circuit_unchanged() {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.h(0).unwrap();
    let state_before = circuit.statevector();

    let error = circuit.cx(0, 0).unwrap_err();

    assert_eq!(error, Error::DuplicateQubit { qubit: 0 });
    assert_eq!(circuit.statevector(), state_before);
}

#[test]
fn core_gate_qubit_errors_precede_non_finite_angle() {
    let mut circuit = Circuit::new(2).unwrap();

    let phase_error = circuit.phase(2, f64::NAN).unwrap_err();
    let cp_error = circuit.cp(0, 0, f64::NAN).unwrap_err();

    assert_eq!(
        phase_error,
        Error::QubitOutOfRange {
            qubit: 2,
            n_qubits: 2
        }
    );
    assert_eq!(cp_error, Error::DuplicateQubit { qubit: 0 });
}
