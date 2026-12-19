# KET-0.1: Repository and tooling

Work package 0.1 of `docs/IMPLEMENTATION_PLAN.md`; layout per `docs/ARCHITECTURE.md` 4.9. No Jira ticket exists; `KET-0.1` is a local ID. No simulation logic here (0.2) and no Qiskit (0.3).

Toolchain at planning time: rustc/cargo 1.100.1, Python 3.14.4. `uv`, `maturin`, `ruff`, `pytest` not installed.

- [x] S1: Cargo workspace and `ketforge-core` with a smoke test. Done when `cargo test -p ketforge-core` passes.
  - Install `uv` (user-level) and use it for `maturin` via `uv tool` or the dev group.
  - **Files:** `Cargo.toml` (workspace, members `crates/*`, resolver 2), `rust-toolchain.toml`, `.gitignore` (target, .venv, `__pycache__`, `*.so`), `crates/ketforge-core/{Cargo.toml,src/lib.rs}`.
  - **Changes:** core is a plain lib with no PyO3 dependency; one trivial function and a unit test so the harness runs.
  - **Gotchas:** keep PyO3 out of core so the compiler enforces the boundary.

- [x] S2: `ketforge-py` PyO3 crate, `pyproject.toml` and Python package. Done when `uv run maturin develop && uv run python -c "import ketforge"` succeeds.
  - **Files:** `crates/ketforge-py/{Cargo.toml,src/lib.rs}` (cdylib, `#[pymodule] _ketforge`, depends on `ketforge-core`), `pyproject.toml` (maturin backend, `python-source = "python"`, `module-name = "ketforge._ketforge"`, dev group: pytest, ruff, numpy), `python/ketforge/__init__.py`, `tests/test_import.py`.
  - **Changes:** the module exposes only a trivial value to prove the import path; no `Circuit` yet.
  - **Tests:** `test_import.py` imports `ketforge` and calls the trivial function.
  - **Gotchas:** Python 3.14 may need a recent PyO3; check its supported versions, and set `PYO3_USE_ABI3_FORWARD_COMPATIBILITY` only as a last resort. Build is broken until the pyproject matches the crate name.

- [x] S3: Format, lint and test commands all pass locally. Done when every command below exits 0.
  - Rust: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
  - Python: `uv run maturin develop` (prerequisite), `uv run ruff format --check`, `uv run ruff check`, `uv run mypy`, `uv run pytest`.
  - **Files:** `[tool.ruff]` and `[tool.pytest.ini_options]` in `pyproject.toml`.

- [x] S4: GitHub Actions CI. Done when `.github/workflows/ci.yml` runs the S3 commands, checked by local lint of the YAML; first real run happens on push.
  - Two jobs or one job with steps: Rust checks, then `uv sync`, `maturin develop`, ruff, pytest.
  - **Gotchas:** cache cargo and uv; do not push or create a remote without asking.

- [x] S5: `CLAUDE.md` and `README.md`. Done when every command listed in the README passes.
  - `CLAUDE.md`: brief purpose, scope control (only the current work package), design-before-code, the S3 commands.
  - `README.md`: what KetForge is, setup (rust, uv), the S3 commands, repo layout.
