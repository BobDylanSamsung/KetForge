use num_complex::Complex64;

use crate::error::Error;
use crate::limits::INPUT_TOLERANCE;

/// A square matrix that passed finiteness and unitarity checks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitaryMatrix<const N: usize>([[Complex64; N]; N]);

impl<const N: usize> UnitaryMatrix<N> {
    /// Validates a finite, unitary `N` x `N` matrix.
    pub fn new(matrix: [[Complex64; N]; N]) -> Result<Self, Error> {
        let entries = matrix.as_flattened();
        if !is_finite(entries) {
            return Err(Error::NonFiniteValue);
        }
        if !is_unitary(N, entries, INPUT_TOLERANCE) {
            return Err(Error::NotUnitary);
        }
        Ok(Self(matrix))
    }

    pub(crate) fn new_unchecked(matrix: [[Complex64; N]; N]) -> Self {
        Self(matrix)
    }

    /// Whether every entry differs from `other`'s by at most the input tolerance.
    pub fn approx_eq(&self, other: &Self) -> bool {
        self.0
            .as_flattened()
            .iter()
            .zip(other.0.as_flattened())
            .all(|(a, b)| (a - b).norm() <= INPUT_TOLERANCE)
    }

    pub fn get(&self, row: usize, col: usize) -> Complex64 {
        self.0[row][col]
    }
}

fn is_finite(entries: &[Complex64]) -> bool {
    entries.iter().all(|entry| entry.is_finite())
}

fn is_unitary(size: usize, entries: &[Complex64], tolerance: f64) -> bool {
    debug_assert_eq!(entries.len(), size * size);

    for row in 0..size {
        for col in row..size {
            let mut product = Complex64::ZERO;
            for k in 0..size {
                product += entries[k * size + row].conj() * entries[k * size + col];
            }
            let delta = if row == col {
                Complex64::ONE
            } else {
                Complex64::ZERO
            };
            if (product - delta).norm() > tolerance {
                return false;
            }
        }
    }

    true
}
