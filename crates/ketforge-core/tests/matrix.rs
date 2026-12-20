use ketforge_core::{Complex64, Error, UnitaryMatrix};
use rstest::rstest;

fn fourier_3x3() -> [[Complex64; 3]; 3] {
    let omega = Complex64::from_polar(1.0, 2.0 * std::f64::consts::PI / 3.0);
    let omega_sq = omega * omega;
    let scale = Complex64::new(1.0 / 3.0_f64.sqrt(), 0.0);

    [
        [scale, scale, scale],
        [scale, scale * omega, scale * omega_sq],
        [scale, scale * omega_sq, scale * omega],
    ]
}

#[test]
fn unitary_matrix_accepts_a_complex_three_by_three_matrix() {
    let rows = fourier_3x3();

    let matrix = UnitaryMatrix::new(rows).unwrap();

    assert_eq!(matrix.get(2, 1), rows[2][1]);
}

#[test]
fn unitary_matrix_rejects_a_three_by_three_matrix_with_one_bad_entry() {
    let mut rows = fourier_3x3();
    rows[2][1] += Complex64::new(0.1, 0.0);

    let error = UnitaryMatrix::new(rows).unwrap_err();

    assert_eq!(error, Error::NotUnitary);
}

#[rstest]
#[case::nan(Complex64::new(f64::NAN, 0.0))]
#[case::infinite(Complex64::new(f64::INFINITY, 0.0))]
fn unitary_matrix_rejects_a_non_finite_entry(#[case] bad_entry: Complex64) {
    let mut rows = fourier_3x3();
    rows[2][1] = bad_entry;

    let error = UnitaryMatrix::new(rows).unwrap_err();

    assert_eq!(error, Error::NonFiniteValue);
}
