use std::collections::BTreeMap;
use std::convert::Infallible;

use ketforge_core::{Error, StateVector};
use rand_chacha::ChaCha8Rng;
use rand_core::{SeedableRng, TryRng};
use rstest::rstest;

mod common;
use common::{normalized_state, real};

/// Returns a fixed sequence of `u64` draws, so tests can pick exact points on the CDF.
struct ScriptedRng<'a>(std::iter::Copied<std::slice::Iter<'a, u64>>);

impl<'a> ScriptedRng<'a> {
    fn new(draws: &'a [u64]) -> Self {
        ScriptedRng(draws.iter().copied())
    }
}

impl TryRng for ScriptedRng<'_> {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        unimplemented!("sampling draws u64 only")
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        Ok(self.0.next().expect("script exhausted"))
    }

    fn try_fill_bytes(&mut self, _dst: &mut [u8]) -> Result<(), Infallible> {
        unimplemented!("sampling draws u64 only")
    }
}

#[test]
fn sample_rejects_zero_shots() {
    let state = StateVector::zero(1).unwrap();

    let result = state.sample(0, &mut ScriptedRng::new(&[]));

    assert_eq!(result, Err(Error::InvalidShots));
}

/// Probabilities `[0, p, 0, p]` with a total of `1 - 5e-9`, inside the input tolerance.
/// `0` must skip the leading zero-probability index; `u64::MAX` must stay in range
/// although `u` approaches 1, above the total.
#[rstest]
#[case::lowest_draw_skips_zero_probability(0, 1)]
#[case::highest_draw_stays_below_the_total(u64::MAX, 3)]
fn sample_maps_a_drawn_value_to_its_basis_index(#[case] draw: u64, #[case] expected: usize) {
    let amplitude = real(((1.0 - 5e-9) / 2.0_f64).sqrt());
    let zero = real(0.0);
    let state = StateVector::from_amplitudes(vec![zero, amplitude, zero, amplitude]).unwrap();

    let counts = state.sample(1, &mut ScriptedRng::new(&[draw])).unwrap();

    assert_eq!(counts, BTreeMap::from([(expected, 1)]));
}

#[test]
fn sample_frequencies_match_probabilities() {
    let shots = 100_000;
    let state = normalized_state(3);
    let mut rng = ChaCha8Rng::seed_from_u64(2026);

    let counts = state.sample(shots, &mut rng).unwrap();

    assert_eq!(counts.values().sum::<usize>(), shots);
    for (index, probability) in state.probabilities().into_iter().enumerate() {
        let expected = shots as f64 * probability;
        let sigma = (expected * (1.0 - probability)).sqrt();
        let count = counts.get(&index).copied().unwrap_or(0) as f64;
        assert!(
            (count - expected).abs() <= 5.0 * sigma,
            "index {index}: got {count}, expected {expected} ± {}",
            5.0 * sigma
        );
    }
}
