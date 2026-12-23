# KET-2.2 plan

Requirements and decisions are in `spec.md`. Test-first in every step: write the tests and compiling stubs, show them failing, get review, then implement. Do not edit tests to pass.

- [x] S1 (RED, core): Tests plus compiling stubs. Satisfies R1, R2.
  - **Files:**
    - `crates/ketforge-core/Cargo.toml`: add the `rand_core` 0.10 dependency and the `rand_chacha` 0.10 dev-dependency.
    - `src/error.rs`: add `InvalidShots` and its message.
    - `src/state_vector.rs`: stub `pub fn sample<R: Rng + ?Sized>(&self, shots: usize, rng: &mut R) -> Result<BTreeMap<usize, usize>, Error>` (`todo!()`).
  - **Tests** in the new `crates/ketforge-core/tests/sampling.rs`, with a local `ScriptedRng` (fixed `u64` draws, implements `TryRng<Error = Infallible>`):
    - `sample_rejects_zero_shots`: gives `InvalidShots` (R2).
    - `sample_maps_a_drawn_value_to_its_basis_index`, parameterised over `(u64, expected index)`. The state has probabilities ≈ `[0, ½, 0, ½]` with a total of `1 − 5e-9`, which `from_amplitudes` accepts. One shot per case; asserts `{index: 1}` (R1).
      - `0` (u = 0) → 1. Catches a `<` comparator, which returns the zero-probability index 0.
      - `u64::MAX` (u just below 1) → 3. Catches a missing `· total` scale, or a 64-bit conversion reaching 1.0; either indexes out of range.
    - `sample_frequencies_match_probabilities`: `normalized_state(3)` with a seeded `ChaCha8Rng` and 100 000 shots. Each count is within 5σ of `shots·p` and the counts sum to `shots`. Catches sampling by `|a|` instead of `|a|²`, or a skewed `u` (R1).
  - **Done when:** the tests are reviewed and `cargo test -p ketforge-core` compiles, with the new tests failing and existing ones passing.

- [x] S2 (GREEN, core): Implement `sample` as in D3. Satisfies R1, R2.
  - Return `InvalidShots` early when `shots == 0`. Build prefix sums in place over `probabilities()`. Per shot, `partition_point` and `*counts.entry(i).or_default() += 1`.
  - **Done when:** `just rust` passes.

- [x] S3 (RED, Python): Stub and tests. Satisfies R3.
  - **Files:**
    - `crates/ketforge-py/Cargo.toml`: add `rand_chacha` 0.10, and `getrandom` 0.4 with `sys_rng`.
    - `src/lib.rs`: on `StateVector`, stub `#[pyo3(signature = (shots, *, seed = None))] fn sample(&self, py, shots: isize, seed: Option<u64>) -> PyResult<BTreeMap<String, usize>>` (`todo!()`).
    - `python/ketforge/_ketforge.pyi`: add `def sample(self, shots: int, *, seed: int | None = None) -> dict[str, int]: ...`.
  - **Tests** in the new `tests/test_sampling.py`:
    - `test_sample_keys_put_qubit_zero_rightmost`: `Circuit(3).x(0).run().sample(10) == {"001": 10}`. Catches reversed or unpadded keys.
    - `test_sample_with_seed_reproduces_pinned_counts`: `list(Circuit(2).h(0).h(1).run().sample(100, seed=7).items())` equals the pinned ordered pairs. Catches a changed generator or seeding, an ignored seed, and unordered keys. The values are pinned in S4 from the first green run; the hand check is only that they sum to 100 at roughly 25 each.
    - `test_sample_without_seed_returns_all_shots`: counts for `h(0)` sum to `shots`. Catches a broken entropy path.
    - `test_sample_rejects_non_positive_shots`, parameterised over `[0, -1]`, raises `ValueError`. 0 checks the core error mapping; −1 checks the negative-to-0 route rather than `OverflowError`.
  - **Done when:** `just python` builds, the new tests fail, existing ones pass, and ruff and mypy are clean.

- [ ] S4 (GREEN, Python): Implement the binding (D1, D4, D5). Satisfies R3.
  - `usize::try_from(shots).unwrap_or(0)`, then build the RNG, call `self.inner.sample` in `py.detach`, map errors with `to_py_err`, and format keys with `{i:0width$b}`, where `width = n_qubits`.
  - Pin the golden counts in the test, showing them to the user first.
  - **Done when:** `just check` passes.

- [ ] S5 (docs): Satisfies R4.
  - `docs/DECISIONS.md`: `DEC-009` summarising D1 to D6.
  - `ARCHITECTURE.md` §4.4, §4.7 and §5: `sample(shots, *, seed=None)`; the core takes an RNG and the bindings seed ChaCha8.
  - `LAYERS.md`: the bindings own seeding; drop "sampling is not yet implemented".
  - README: a sampling sentence and example.
  - `IMPLEMENTATION_PLAN.md` §5: update the signature.
  - **Done when:** `just check` passes and a grep finds no stale `sample(shots, seed=None)` forms.
