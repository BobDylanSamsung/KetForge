use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

use ketforge_core::{Circuit, Complex64, Error, Gate, GateKind, UnitaryMatrix};
use rstest::rstest;

mod common;
use common::{assert_amplitudes, basis_state, imag, real};

const FRAC_1_SQRT_2: f64 = std::f64::consts::FRAC_1_SQRT_2;

type FixedGate = fn(&mut Circuit, usize) -> Result<(), Error>;
type RotationGate = fn(&mut Circuit, usize, f64) -> Result<(), Error>;

const ANGLE: f64 = 0.7;

fn plus_circuit() -> Circuit {
    let mut circuit = Circuit::new(1).unwrap();
    circuit.h(0).unwrap();
    circuit
}

fn pair(a: Complex64, b: Complex64) -> [Complex64; 2] {
    [a * FRAC_1_SQRT_2, b * FRAC_1_SQRT_2]
}

#[rstest]
#[case::non_unitary(
    [[real(1.0), real(0.0)], [real(0.0), real(1.0 + 1e-8)]],
    Error::NotUnitary
)]
#[case::nan_entry(
    [[real(f64::NAN), real(0.0)], [real(0.0), real(1.0)]],
    Error::NonFiniteValue
)]
#[case::infinite_entry(
    [[real(f64::INFINITY), real(0.0)], [real(0.0), real(1.0)]],
    Error::NonFiniteValue
)]
fn gate_new_rejects_a_non_unitary_or_non_finite_matrix(
    #[case] matrix: [[Complex64; 2]; 2],
    #[case] expected: Error,
) {
    let result = Gate::new(matrix);

    assert_eq!(result.unwrap_err(), expected);
}

#[test]
fn gate_new_accepts_a_matrix_unitary_within_tolerance() {
    let matrix = [[real(1.0), real(0.0)], [real(0.0), real(1.0 + 1e-9)]];

    assert!(Gate::new(matrix).is_ok());
}

#[rstest]
#[case::x(
    [[Complex64::ZERO, Complex64::ONE], [Complex64::ONE, Complex64::ZERO]],
    Gate::x()
)]
#[case::y(
    [[Complex64::ZERO, -Complex64::I], [Complex64::I, Complex64::ZERO]],
    Gate::y()
)]
fn gate_new_accepts_unitary_matrices(#[case] matrix: [[Complex64; 2]; 2], #[case] expected: Gate) {
    let gate = Gate::new(matrix).unwrap();

    assert_eq!(gate.matrix(), expected.matrix());
}

#[rstest]
#[case::y(Circuit::y, pair(imag(-1.0), imag(1.0)))]
#[case::z(Circuit::z, pair(real(1.0), real(-1.0)))]
#[case::s(Circuit::s, pair(real(1.0), imag(1.0)))]
#[case::t(
    Circuit::t,
    pair(real(1.0), Complex64::from_polar(1.0, std::f64::consts::FRAC_PI_4))
)]
fn fixed_gate_maps_plus_to_its_known_state(
    #[case] gate: FixedGate,
    #[case] expected: [Complex64; 2],
) {
    let mut circuit = plus_circuit();

    gate(&mut circuit, 0).unwrap();

    assert_amplitudes(&circuit, &expected);
}

#[test]
fn x_on_the_middle_qubit_flips_its_bit() {
    let mut circuit = Circuit::new(3).unwrap();

    circuit.x(1).unwrap();

    assert_amplitudes(&circuit, &basis_state(3, 2));
}

#[test]
fn phase_applies_e_to_the_i_theta_to_the_one_amplitude() {
    let mut circuit = plus_circuit();

    circuit.phase(0, ANGLE).unwrap();

    assert_amplitudes(
        &circuit,
        &pair(real(1.0), Complex64::from_polar(1.0, ANGLE)),
    );
}

#[rstest]
#[case::rx_on_zero(Circuit::rx, false, [real((ANGLE / 2.0).cos()), imag(-(ANGLE / 2.0).sin())])]
#[case::rx_on_plus(Circuit::rx, true, [Complex64::from_polar(FRAC_1_SQRT_2, -ANGLE / 2.0); 2])]
#[case::ry_on_zero(Circuit::ry, false, [real((ANGLE / 2.0).cos()), real((ANGLE / 2.0).sin())])]
#[case::ry_on_plus(
    Circuit::ry,
    true,
    pair(real((ANGLE / 2.0).cos() - (ANGLE / 2.0).sin()), real((ANGLE / 2.0).cos() + (ANGLE / 2.0).sin()))
)]
#[case::rz_on_plus(
    Circuit::rz,
    true,
    pair(Complex64::from_polar(1.0, -ANGLE / 2.0), Complex64::from_polar(1.0, ANGLE / 2.0))
)]
fn rotation_matches_its_closed_form(
    #[case] gate: RotationGate,
    #[case] start_in_plus: bool,
    #[case] expected: [Complex64; 2],
) {
    let mut circuit = if start_in_plus {
        plus_circuit()
    } else {
        Circuit::new(1).unwrap()
    };

    gate(&mut circuit, 0, ANGLE).unwrap();

    assert_amplitudes(&circuit, &expected);
}

#[test]
fn rejected_gate_reports_the_qubit_and_leaves_the_circuit_unchanged() {
    let mut circuit = Circuit::new(2).unwrap();
    circuit.h(0).unwrap();
    let state_before = circuit.run();

    let result = circuit.y(2);

    assert_eq!(
        result.unwrap_err(),
        Error::QubitOutOfRange {
            qubit: 2,
            n_qubits: 2
        }
    );
    assert_eq!(circuit.run(), state_before);
}

#[rstest]
#[case::phase(Circuit::phase)]
#[case::rx(Circuit::rx)]
#[case::ry(Circuit::ry)]
#[case::rz(Circuit::rz)]
fn non_finite_angle_is_rejected(#[case] gate: RotationGate) {
    let mut circuit = Circuit::new(1).unwrap();

    let result = gate(&mut circuit, 0, f64::NAN);

    assert_eq!(result.unwrap_err(), Error::NonFiniteValue);
}

fn x_matrix() -> [[Complex64; 2]; 2] {
    [
        [Complex64::ZERO, Complex64::ONE],
        [Complex64::ONE, Complex64::ZERO],
    ]
}

/// A unitary whose largest entry differs from X's by about `delta`.
fn near_x_matrix(delta: f64) -> [[Complex64; 2]; 2] {
    let (sin, cos) = delta.sin_cos();
    [
        [Complex64::new(sin, 0.0), Complex64::new(cos, 0.0)],
        [Complex64::new(cos, 0.0), Complex64::new(-sin, 0.0)],
    ]
}

fn unnamed_matrix() -> [[Complex64; 2]; 2] {
    let (sin, cos) = ANGLE.sin_cos();
    [
        [Complex64::new(cos, 0.0), Complex64::new(-sin, 0.0)],
        [Complex64::new(sin, 0.0), Complex64::new(cos, 0.0)],
    ]
}

#[rstest]
#[case::h(Gate::hadamard(), GateKind::H)]
#[case::x(Gate::x(), GateKind::X)]
#[case::y(Gate::y(), GateKind::Y)]
#[case::z(Gate::z(), GateKind::Z)]
#[case::s(Gate::s(), GateKind::S)]
#[case::t(Gate::t(), GateKind::T)]
#[case::phase(Gate::phase(ANGLE).unwrap(), GateKind::Phase(ANGLE))]
#[case::phase_at_s(Gate::phase(FRAC_PI_2).unwrap(), GateKind::S)]
#[case::phase_at_t(Gate::phase(FRAC_PI_4).unwrap(), GateKind::T)]
#[case::rx(Gate::rx(ANGLE).unwrap(), GateKind::Rx(ANGLE))]
#[case::ry(Gate::ry(ANGLE).unwrap(), GateKind::Ry(ANGLE))]
#[case::rz(Gate::rz(ANGLE).unwrap(), GateKind::Rz(ANGLE))]
fn named_constructors_report_their_kind(#[case] gate: Gate, #[case] expected: GateKind) {
    assert_eq!(gate.kind(), &expected);
}

#[rstest]
#[case::equal_to_x(x_matrix(), GateKind::X)]
#[case::within_tolerance_of_x(near_x_matrix(1e-10), GateKind::X)]
#[case::outside_tolerance_of_x(
    near_x_matrix(1e-6),
    GateKind::Custom(UnitaryMatrix::new(near_x_matrix(1e-6)).unwrap())
)]
#[case::unnamed(
    unnamed_matrix(),
    GateKind::Custom(UnitaryMatrix::new(unnamed_matrix()).unwrap())
)]
fn gate_new_reports_a_named_kind_only_when_the_matrix_matches_one(
    #[case] matrix: [[Complex64; 2]; 2],
    #[case] expected: GateKind,
) {
    let gate = Gate::new(matrix).unwrap();

    assert_eq!(gate.kind(), &expected);
}

#[test]
fn gates_with_equal_matrices_are_equal_whatever_their_kind() {
    let identity_rx = Gate::rx(0.0).unwrap();
    let identity_ry = Gate::ry(0.0).unwrap();

    assert_ne!(identity_rx.kind(), identity_ry.kind());
    assert_eq!(identity_rx, identity_ry);
}

#[test]
fn gates_with_different_matrices_are_not_equal() {
    assert_ne!(Gate::hadamard(), Gate::x());
}

#[rstest]
#[case::within_tolerance(1e-10, true)]
#[case::outside_tolerance(1e-6, false)]
fn gates_are_approximately_equal_within_the_input_tolerance(
    #[case] delta: f64,
    #[case] equal: bool,
) {
    let near_x = Gate::new(near_x_matrix(delta)).unwrap();

    assert_eq!(near_x.approx_eq(&Gate::x()), equal);
}
