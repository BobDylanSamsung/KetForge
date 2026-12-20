# KET-1.1 log

## 2026-12-20

- Deviation (S1): `Error::NonFiniteValue` was added in S1, not S3, because the S1 tests for a non-finite angle need it. S3 adds only `Error::NotUnitary`. No design change.
- Deviation (S2): `Gate::phase/rx/ry/rz` take `theta` and return `Result<Gate, Error>`, rejecting non-finite angles, instead of `Circuit` doing the finiteness check. `Circuit` propagates with `?`. This closes D3's "no public route to an invalid gate". `s`/`t` use a private unchecked phase helper.
- Deviation (S2, D2): `Circuit::push` is infallible and takes the crate-private validated newtype `Target`; each gate method validates at entry with `validate_target`. `ops` stores `(Gate, Target)`, so an out-of-range target cannot be stored.
- Deviation (S3): added exported `UnitaryMatrix<const N: usize>` newtype wrapping an `N` x `N` array; `Gate` stores `UnitaryMatrix<2>` and `Gate::new` still takes the 2x2 array. Validation lives in private slice helpers `is_finite` and `is_unitary(size, entries, tolerance)` (upper triangle, per-element tolerance), tested in `tests/matrix.rs` with a 3x3 Fourier matrix. `StateVector::apply` reads entries via `UnitaryMatrix::get`, hoisted into four locals.
