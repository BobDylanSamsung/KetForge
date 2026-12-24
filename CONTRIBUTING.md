# Contributing

## Setup

Install [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/) and [just](https://just.systems), then run `just setup`. Python 3.11 or later is needed; uv fetches one if you have none.

The web app also needs [Node.js](https://nodejs.org) 26 or later. `just web-setup` installs its dependencies, a test browser and a matching `wasm-bindgen`. On Linux the browser may need system libraries: `npx playwright install-deps chromium`. Nothing else needs Node except `just check` and `just fix`.

## Commands

```sh
just            # list recipes
just setup      # install dependencies and build the extension
just check      # all Rust, Python and web checks
just rust       # fmt, clippy, cargo test
just python     # build, ruff, mypy, pytest
just web        # build, Biome, Vitest, browser tests, Python parity
just web-build  # build the static site into web/dist
just web-dev    # serve the web app locally
just fix        # apply formatting and lint fixes
just examples   # run every example and the tutorial, rewriting their figures
just tutorial   # open the tutorial notebook
just bench      # compare speed with Qiskit
```

After changing Rust code, `just setup` rebuilds the extension.

## Layout

```text
crates/ketforge-core/   Rust simulation core (no Python dependency)
crates/ketforge-py/     PyO3 bindings
crates/ketforge-wasm/   WebAssembly bindings
python/ketforge/        Python package and type stubs
tests/                  Python tests
web/                    browser circuit builder (React, TypeScript)
examples/               one folder per example
benchmarks/             speed comparison with Qiskit
docs/                   user documentation; docs/dev/ for project records
.plans/                 spec, plan and log of each work package
```

[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) explains what each part owns.

## Making a change

The working rules are in [`CLAUDE.md`](CLAUDE.md); they apply to people as well as to Claude Code. In short:

- Agree the design before writing code, and the tests before implementing.
- Keep `ketforge-core` free of PyO3, NumPy and WebAssembly.
- Update `python/ketforge/_ketforge.pyi` by hand when `ketforge-py` changes; mypy cannot see inside the compiled module.
- Record decisions that outlive the work in [`docs/dev/DECISIONS.md`](docs/dev/DECISIONS.md), and deferred work in [`docs/dev/BACKLOG.md`](docs/dev/BACKLOG.md).

CI runs the checks on Python 3.11 and 3.14, the examples on 3.14, and the web checks on the Node version in `web/.node-version`. When all of them pass on `main`, it publishes the circuit builder to GitHub Pages.
