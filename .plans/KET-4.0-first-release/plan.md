# KET-4.0 plan

Requirements and decisions are in `spec.md`.

## Steps

Each step stops for review. Code steps write tests first and get them agreed.

- [x] S1: API polish. Satisfies R1 to R5.
  - `crates/ketforge-py/src/lib.rs`: `target_index` and `control_indices` reject negatives with `IndexError` naming the value and qubit count; `new` and `zero` take `isize` and map negatives to 0 (as `sample` does for shots, `DEC-009` D5); add `Operation.__repr__`.
  - `crates/ketforge-core/src/error.rs`: singular "qubit" in `QubitOutOfRange` and `StateSizeMismatch`.
  - `python/ketforge/__init__.py`, `_ketforge.pyi`, `circuit.py`: `__version__` from the native `core_version`, which leaves `__all__`; `Circuit.__repr__`.
  - Tests: negative target and control message; negative count; singular message; `__version__` (replaces `tests/test_import.py`); both reprs.
  - `seed=-1` keeps `OverflowError` (`DEC-009` D6).
  - Done when: `just check` passes.

- [ ] S2: marimo tutorial. Satisfies R7.
  - `examples/tutorial/tutorial.py`: circuit and diagram, run and amplitudes, sampling, `explain`, plots, custom gate, initial state. Fixed seeds.
  - `pyproject.toml`: `marimo` in the dev group (update `uv.lock`); exclude notebook-specific lint noise only if ruff needs it.
  - `justfile`: `tutorial` recipe (`uv run marimo edit examples/tutorial/tutorial.py`).
  - Done when: `uv run python examples/tutorial/tutorial.py` exits 0 and the notebook renders correctly in `marimo edit` (LaTeX and figures).

- [ ] S3: Install and CI. Satisfies R6.
  - `pyproject.toml`: `readme`, `[project.urls]`.
  - `justfile`: standalone `examples` recipe running all example scripts and the tutorial. Not part of `setup` or `check`.
  - `.github/workflows/ci.yml`: test matrix 3.10 and 3.14; run the example scripts and tutorial once, on one version.
  - Check once by hand that `just examples` works on 3.10.
  - Running examples rewrites committed figures; confirm the tree stays clean or note which files differ by platform.
  - Done when: `just check` and `just examples` pass locally, and both also pass in a clean clone on 3.10. CI is confirmed after a push, which needs your go-ahead.

- [ ] S4: Restructure docs. Satisfies R8.
  - `git mv` `DECISIONS.md`, `BACKLOG.md` and `IMPLEMENTATION_PLAN.md` (as `ROADMAP.md`) into `docs/dev/`.
  - Merge `LAYERS.md` into `ARCHITECTURE.md` as in Design and delete it. Fix §4.3: `Gate` stores both matrix and kind (`DEC-010` D1).
  - New `docs/README.md`, `docs/usage.md` (from the README reference), `CONTRIBUTING.md`.
  - `CLAUDE.md`: paths in the intro, "Where things go" table and working rules.
  - `DEC-013`: the layout and the move (D4, D5).
  - Done when: every relative link resolves (checked by script) and `grep -r LAYERS` finds only `.plans/` and `DECISIONS.md`.

- [ ] S5: README and directory READMEs. Satisfies R8, R9.
  - README: short; embed `examples/bell/bell_circuit.svg`, `examples/bell/bell_run.png`, `examples/ghz/ghz_horizontal.png`; link to usage and architecture.
  - New `README.md` in `examples/` (index, including the tutorial), `crates/ketforge-core/`, `crates/ketforge-py/`, `tests/`. A few lines each, linking rather than restating.
  - Done when: links resolve and every README code block runs with the shown output.

- [ ] S6: Release check. Satisfies R6.
  - Follow the README from a fresh clone; run all examples and the tutorial.
  - Close the package: `log.md`, move follow-ups to the backlog, mark Milestone 4 done in `ROADMAP.md`.
  - Tag `v0.1.0` only after you say so.
  - Done when: the Milestone 4 acceptance holds from the fresh clone.

## Verification

`just check` after each step, plus `just examples` from S3 on; S6 repeats the whole user path from a fresh clone in the scratchpad directory.
