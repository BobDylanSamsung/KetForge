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

# Install web deps, a test browser and the wasm-bindgen CLI matching Cargo.lock
web-setup:
    npm --prefix web ci
    npm --prefix web exec -- playwright install chromium-headless-shell
    cargo install --quiet --locked --root target/tools wasm-bindgen-cli --version "$(cargo pkgid wasm-bindgen | sed 's/.*@//')"

# Compile the core to WebAssembly for the web app
_wasm: web-setup
    cargo build --release --target wasm32-unknown-unknown -p ketforge-wasm
    target/tools/bin/wasm-bindgen --target web --out-dir web/src/wasm target/wasm32-unknown-unknown/release/ketforge_wasm.wasm

# Build the static site into web/dist
web-build: _wasm
    npm --prefix web run build

# Serve the web app locally, reloading on changes
web-dev: _wasm
    npm --prefix web run dev

# Web checks, including running the generated Python
web: web-build setup
    npm --prefix web run lint
    npm --prefix web test
    npm --prefix web run e2e
    uv run pytest web/parity

# All checks
check: rust python web

# Run every example and the tutorial, rewriting their figures
examples: setup
    for script in examples/*/*.py; do MPLBACKEND=Agg uv run python "$script" || exit 1; done

# Compare speed with Qiskit, using an optimised build
bench:
    uv sync --group bench
    uv run --no-sync maturin develop --release
    uv run --no-sync python benchmarks/compare.py

# Open the tutorial notebook
tutorial: setup
    uv run marimo edit examples/tutorial/tutorial.py

# Apply formatting and lint fixes
fix:
    cargo fmt --all
    uv run ruff format
    uv run ruff check --fix
    npm --prefix web run fix
