# KetForge

Educational quantum-circuit state-vector simulator: a Rust core used through a Python interface. Read `docs/ARCHITECTURE.md` and `docs/IMPLEMENTATION_PLAN.md` before changing anything.

## Working rules

- Work on one work package at a time. Do not build features from later milestones.
- Design before code: agree the concept, the smallest change, alternatives and tests first.
- Do not change the agreed architecture silently. Record non-obvious decisions in `docs/NOTES.md`.
- `ketforge-core` must not depend on PyO3 or NumPy.
- Little-endian qubit indexing everywhere: qubit 0 is the least-significant bit.
- Keep `python/ketforge/_ketforge.pyi` in step with the functions exposed by `ketforge-py`.

## Commands

Use the `justfile`; run `just` to list recipes. `just check` runs everything.
