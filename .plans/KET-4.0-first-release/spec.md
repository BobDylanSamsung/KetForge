# KET-4.0: First release

Ticket: `KET-4.0` (local ID). Milestone 4 in `docs/IMPLEMENTATION_PLAN.md`.

## Context

Milestone 4 (`docs/IMPLEMENTATION_PLAN.md` §7): a new user can install KetForge, run the examples and reproduce the results. `just check` passes today, but the API has rough edges, nothing runs the examples or tests the minimum Python, and the docs mix user, design and project material.

## Non-goals

- Prebuilt wheels and PyPI.
- New simulator features; backlog items stay deferred.

## Requirements

- R1: When a negative qubit index is given, the error shall show the index as passed (today: `qubit 18446744073709551615`).
- R2: When `Circuit` or `StateVector.zero` gets a negative qubit count, it shall raise `ValueError` (today: `OverflowError`).
- R3: Error messages shall use "1 qubit" for one.
- R4: `ketforge.__version__` shall give the version, replacing `ketforge.core_version()`.
- R5: `repr` of `Circuit` and `Operation` shall show their contents.
- R6: After `just setup`, which only installs and builds, `just examples` shall run every example and the tutorial on the user's installed Python (3.11 or later).
- R7: A marimo notebook shall teach the Milestone 3 features.
- R8: Docs shall be split by reader, with each fact in one place.
- R9: The README shall show rendered plots.

## Decisions

- D1: Clone and `just setup` is the only install route, as it meets acceptance with the least work.
- D2: Small breaking API fixes are allowed, since nothing is released.
- D3: marimo over Jupyter: notebooks are plain `.py` files that diff and run as scripts.
- D4: `ARCHITECTURE.md` stays in `docs/`, not `docs/dev/`, because users of an educational simulator read it too.
- D5: Old `DEC` entries keep their old paths and section numbers; one new entry records the move.
- D6: Require Python 3.11, up from 3.10: no `typing_extensions` workaround in the stubs, and the same matplotlib, so the same figures, on every supported version.

## Design

```text
README.md            pitch, plots, install, quickstart, short overview, links
CONTRIBUTING.md      setup, checks, tooling, repo layout, workflow
docs/README.md       index by reader
docs/usage.md        API reference
docs/ARCHITECTURE.md merged with LAYERS.md
docs/dev/            DECISIONS.md, ROADMAP.md, BACKLOG.md
```

`ARCHITECTURE.md` runs general to detailed, in present tense: overview and layers; how a circuit runs; conventions (qubit order, dtype, limits, errors); internals. Rationale moves to `DECISIONS.md`, deferred work to `BACKLOG.md`, API detail to `usage.md`, and Rust struct listings are dropped.

## Risks

- The minimum Python version has never been tested.
- marimo supports `_repr_latex_`, but its maths renderer may not handle all of `explain`'s LaTeX. Check by eye; fall back to the text form.

