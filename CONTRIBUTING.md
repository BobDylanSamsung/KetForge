# Contributing

## Setup

Install [Rust](https://rustup.rs), [uv](https://docs.astral.sh/uv/) and [just](https://just.systems), then run `just setup`. Python 3.11 or later is needed; uv fetches one if you have none.

## Commands

```sh
just            # list recipes
just setup      # install dependencies and build the extension
just check      # all Rust and Python checks
just rust       # fmt, clippy, cargo test
just python     # build, ruff, mypy, pytest
just fix        # apply formatting and lint fixes
just examples   # run every example and the tutorial, rewriting their figures
just tutorial   # open the tutorial notebook
```

After changing Rust code, `just setup` rebuilds the extension.

## Layout

```text
crates/ketforge-core/   Rust simulation core (no Python dependency)
crates/ketforge-py/     PyO3 bindings
python/ketforge/        Python package and type stubs
tests/                  Python tests
examples/               one folder per example
docs/                   user documentation; docs/dev/ for project records
.plans/                 spec, plan and log of each work package
```

[`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) explains what each part owns.

## Making a change

The working rules are in [`CLAUDE.md`](CLAUDE.md); they apply to people as well as to Claude Code. In short:

- Agree the design before writing code, and the tests before implementing.
- Keep `ketforge-core` free of PyO3 and NumPy.
- Update `python/ketforge/_ketforge.pyi` by hand when `ketforge-py` changes; mypy cannot see inside the compiled module.
- Record decisions that outlive the work in [`docs/dev/DECISIONS.md`](docs/dev/DECISIONS.md), and deferred work in [`docs/dev/BACKLOG.md`](docs/dev/BACKLOG.md).

CI runs the checks on Python 3.11 and 3.14, and the examples on 3.14.
