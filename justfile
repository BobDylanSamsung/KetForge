default:
    @just --list

# Install Python deps and build the extension into the venv
setup:
    uv sync
    uv run maturin develop

# Rust checks
rust:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

# Python checks (rebuilds the extension first)
python: setup
    uv run ruff format --check
    uv run ruff check
    uv run mypy
    uv run pytest

# All checks
check: rust python

# Open the tutorial notebook
tutorial: setup
    uv run marimo edit examples/tutorial/tutorial.py

# Apply formatting and lint fixes
fix:
    cargo fmt --all
    uv run ruff format
    uv run ruff check --fix
