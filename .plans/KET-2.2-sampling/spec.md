# KET-2.2: Sampling

Ticket: `KET-2.2` (local ID). Work package 2.2 of Milestone 2 in `docs/IMPLEMENTATION_PLAN.md`.

## Goal

Sample measurement outcomes of all qubits from a `StateVector`, in Rust and Python, so that a seed reproduces exact counts for a given KetForge version.

## Non-goals

- Mid-circuit or partial measurement (`ARCHITECTURE.md` §7).
- A `Circuit.sample` shortcut; read-outs live on the state (`DEC-008` D7).
- A `Counts` wrapper type, marginals or plotting helpers (Milestone 3).
- Accepting a NumPy `Generator` or other Python RNG; Rust owns sampling.
- Mapping out-of-range seeds (negative or ≥ 2^64) to `ValueError`; PyO3 raises `OverflowError`, as for `Circuit(-1)`.
- `StateVector` equality, hashing and pickling (`BL-006`).

## Requirements

- R1: `StateVector::sample<R: rand_core::Rng + ?Sized>(&self, shots: usize, rng: &mut R) -> Result<BTreeMap<usize, usize>, Error>` shall return how many times each basis index was drawn, each shot drawn with probability `|a_i|²` relative to the state's total probability. Only drawn indices appear, counts sum to `shots`, and an index with zero probability is never returned.
- R2: If `shots == 0`, `sample` shall return the new `Error::InvalidShots`.
- R3: Python `StateVector.sample(shots, *, seed=None) -> dict[str, int]` shall return counts whose keys are `n_qubits`-character bitstrings with qubit 0 rightmost, inserted in ascending basis-index order.
  - With an integer `seed`, the same seed, state and KetForge version give identical counts. With `seed=None`, the generator is seeded from OS entropy.
  - `shots <= 0` raises `ValueError`.
  - The GIL is released while sampling.
- R4: `_ketforge.pyi`, README, `ARCHITECTURE.md`, `LAYERS.md` and `IMPLEMENTATION_PLAN.md` shall match the code. `DEC-009` records the decisions. `just check` passes.

## Decisions

- D1: Chose a caller-supplied `rng: &mut R` in the core over `seed: Option<u64>`. It is idiomatic Rust, keeps the core RNG-agnostic (it depends only on `rand_core`), and lets future random features (mid-circuit measurement, noise) share one stream. The bindings own the seeding policy: ChaCha8 from `seed` or from OS entropy.
- D2: Chose `rand_chacha::ChaCha8Rng` 0.10 with `SeedableRng::seed_from_u64` over `StdRng`, whose algorithm may change. ChaCha8 is rand's recommended reproducible, non-cryptographic generator and is fast. Chose it over the `chacha20` crate because `rand_chacha` is RNG-focused and lighter.
- D3: Chose inverse-CDF sampling.
  - Build prefix sums of `probabilities()` once.
  - Per shot, draw `u = (next_u64() >> 11) · 2⁻⁵³ · total` and pick `partition_point(|&c| c <= u)`.
  - The core converts `u64` to `f64` itself, so exact counts depend only on ChaCha8 and this code, not on rand's distribution implementations (rules out `WeightedIndex` and `rand_distr`).
  - Scaling by `total` absorbs the `1e-8` norm drift that `from_amplitudes` allows. `<=` skips zero-probability indices. Exactly one `u64` is drawn per shot.
  - Rejected the alias method and multinomial-by-binomials: faster for huge shot counts, but more code or external distributions.
- D4: Chose a sparse `BTreeMap<usize, usize>` keyed by basis index over a dense `Vec` (2^n entries) or `String` keys (presentation in the core). Its size is bounded by `min(shots, 2^n)`, iteration is sorted and deterministic, and little-endian order is already part of the index. The bindings format keys with `format!("{i:0n$b}")`, which puts qubit 0 rightmost.
- D5: Chose an error for `shots == 0` over returning `{}`, because a zero shot count is almost always a caller bug. The bindings take `shots` as `isize` and map negatives to 0, so they hit the same core error and raise `ValueError` rather than `OverflowError`, mirroring `target_index`.
- D6: Chose keyword-only `seed` (`sample(1000, seed=7)`), matching `controls=` and `initial_state=`, so `sample(1000, 7)` cannot be misread.

## Design

- **Core:** `state_vector.rs` gains `sample`; `error.rs` gains `InvalidShots` ("shots must be at least 1"). `Cargo.toml` adds the dependency `rand_core = "0.10"` and the dev-dependency `rand_chacha = "0.10"`.
- **Bindings:** `StateVector.sample(shots, *, seed=None)` builds a `ChaCha8Rng` (`seed_from_u64(seed)`, or `try_from_rng(&mut getrandom::SysRng)` when `seed` is None), calls the core inside `py.detach`, and converts the result to a `BTreeMap<String, usize>`, which becomes a dict in insertion order. Padded strings sort lexicographically in index order. New dependencies: `rand_chacha = "0.10"` and `getrandom = { version = "0.4", features = ["sys_rng"] }`.
- **Memory:** one 2^n `f64` prefix-sum buffer (2 GiB at 28 qubits), plus a map of at most `min(shots, 2^n)` entries.

## Open questions / risks

- rand_core 0.10 renamed its traits (`Rng`, `TryRng`). Confirm the blanket impls when writing the scripted test RNG.
