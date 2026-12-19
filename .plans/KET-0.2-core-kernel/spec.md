# KET-0.2: Core kernel

**Ticket:** KET-0.2 (local ID, as KET-0.1)

## Goal / non-goals
Goal: a tested n-qubit uncontrolled gate kernel and Hadamard in `ketforge-core`, developed test-first.
Non-goals: controls (`BL-001`), custom-matrix validation (`BL-002`), multi-target unitaries (`BL-004`), `Circuit`, Python bindings (0.3), sampling.

## Requirements
- R1: `StateVector::zero(n)` shall return a state of 2^n amplitudes with `[0] = 1` and the rest 0, for 1 <= n <= 28.
- R2: If n is 0 or greater than 28, then `StateVector::zero` shall return an error naming the limit before allocating.
- R3: When a gate is applied to target k to an n-qubit state, the kernel shall transform each pair (i, i + 2^k) with bit k of i clear (qubit 0 is the least-significant bit).
- R4: If `target` is >= n, then `StateVector::apply` shall return an error and leave the state unchanged.
- R7: A `StateVector` shall always hold exactly 2^n amplitudes; If `StateVector::from_amplitudes` receives a length that is not a power of two of at least 2, then it shall return an error.
- R5: `Gate::hadamard()` applied to any target shall apply H and preserve the norm within 1e-12.
- R6: `ketforge-core` shall not depend on PyO3 or NumPy.

## Decisions
- D1: Chose a matrix-only `Gate { matrix }` with the target passed to `StateVector::apply`, over the architecture's `Gate { matrix, target, controls }`. A gate is the matrix; where it acts is placement, so one `Gate` can be applied to any qubit. Controls are Milestone 1 and would be dead code now. Recorded as `DEC-001` in `docs/DECISIONS.md`.
- D2: Chose `num-complex` (`Complex64`) as the only new dependency.
- D3: Chose `Result<_, Error>` with a hand-written `Error` enum over panics, so Python can map errors to exceptions in 0.3.
- D4: Chose a `StateVector` type that owns its amplitudes over a bare `Vec<Complex64>` / `&mut [Complex64]`, because it enforces length 2^n by construction, makes `state.apply(&gate, target)` read as the state changing, and matches `ARCHITECTURE.md` (`Gate, StateVector, apply`). Supersedes the earlier "plain Vec" choice.
- D5: Length is validated once, in `StateVector::from_amplitudes`; `apply` can no longer see an invalid length.

## Design
```rust
pub const MAX_QUBITS: usize = 28;
impl StateVector {
    pub fn zero(n_qubits: usize) -> Result<StateVector, Error>;
    pub fn from_amplitudes(amplitudes: Vec<Complex64>) -> Result<StateVector, Error>;
    pub fn n_qubits(&self) -> usize;
    pub fn amplitudes(&self) -> &[Complex64];
    pub fn apply(&mut self, gate: &Gate, target: usize) -> Result<(), Error>; // in place
}
impl Gate {
    pub fn new(matrix: [[Complex64; 2]; 2]) -> Gate;
    pub fn hadamard() -> Gate;
}
```

## Risks
Matrix validation (finite, unitary, 1e-8) is deferred to Milestone 1.
