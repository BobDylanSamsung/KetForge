# KET-0.2: Core kernel (TDD)

Work package 0.2 of `docs/IMPLEMENTATION_PLAN.md`. Test-first: show the suite, see it fail, then implement.

- [x] S1 (RED): Test suite plus compiling `todo!()` stubs. Satisfies R1-R5, R7. Done when the suite is reviewed and `cargo test -p ketforge-core` compiles with the new tests failing.
  - **Files:** `crates/ketforge-core/Cargo.toml` (+`num-complex`, dev: `rstest`, `rstest_reuse`), `src/{lib,error,state_vector,gate}.rs` (`StateVector` in `state_vector.rs`, kernel to live there), `tests/kernel.rs` (public API only, `rstest` + `rstest_reuse` dev-deps, test-local Kronecker reference).
  - **Tests (parameterised over 1-3 qubits and every target):** zero state (R1); 0 and 29 qubits rejected, message names 28 (R2); rotation matrix vs Kronecker reference (R3); X flips target bit of every index (R3); H on zero state (R3, R5); HH = identity (R5); out-of-range target errors, state unchanged (R4); `from_amplitudes` accepts powers of two and rejects other lengths (R7).
- [x] S2 (GREEN): Implement. Satisfies R1-R7. Done when `just rust` passes and `cargo tree -p ketforge-core -e normal | grep -Ei 'pyo3|numpy'` is empty.
  - Kernel lives in `StateVector::apply`; `Gate::matrix` is `pub(crate)`; target is an argument to `apply`. Check qubit count before `vec!`; stride loop `for base in (0..len).step_by(2*stride)`, `for off in 0..stride`. Do not edit tests to pass.
- [x] S3: Record D1 as `DEC-001` in `docs/DECISIONS.md` (done; deferred items are in `docs/BACKLOG.md`). Done when `just check` passes.
