# KetForge

An educational quantum-circuit state-vector simulator. The simulation core is written in Rust and used through a Python interface. See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) and [`docs/IMPLEMENTATION_PLAN.md`](docs/IMPLEMENTATION_PLAN.md).

The project is at the tooling stage: the package builds and imports, and the simulator itself is not yet implemented.

## Setup

Requires [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/) and [just](https://just.systems).

```sh
just setup
uv run python -c "import ketforge; print(ketforge.core_version())"
```

## Checks

```sh
just check   # all Rust and Python checks
just rust    # fmt, clippy, cargo test
just python  # build, ruff, mypy, pytest
just fix     # apply formatting and lint fixes
```

## Project structure

```text
crates/ketforge-core/   Rust simulation core (no Python dependency)
crates/ketforge-py/     PyO3 bindings that expose the core to Python
python/ketforge/        Python package, type stubs and user-facing API
tests/                  Python tests: analytical, NumPy and Qiskit references
docs/                   architecture, implementation plan and layer guide
justfile                one-command setup, checks and fixes
```

KetForge has three layers that run in one process: a Rust core that does the numerical work, a thin PyO3 binding layer, and a Python package that users import. Python builds a circuit, hands it to Rust in a single call, and receives a NumPy array or a dictionary of counts back. See [`docs/LAYERS.md`](docs/LAYERS.md) for what each layer owns and how they communicate, and [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the design decisions.
