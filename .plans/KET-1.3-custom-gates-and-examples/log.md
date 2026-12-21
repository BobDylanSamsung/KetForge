# KET-1.3 log

## 2026-12-21

- S0 (agreed during S1 review, committed before S1): `statevector` became a `Circuit` method (`circuit.statevector()`), removing the module-level function; recorded as `DEC-006`. Updated bindings, stub, `__init__`, example, tests, README, `ARCHITECTURE.md`, `LAYERS.md` and `IMPLEMENTATION_PLAN.md`. Package outcomes decision renumbered from `DEC-006` to `DEC-007`.
- S1 tests now import shared `TOLERANCE` from `tests/common.py`; each test owns its gate angles. S1 changes stashed before committing S0.
- S2: enabled pyo3's `num-complex` feature in `ketforge-py` because `PyArrayLike2<Complex64, AllowTypeChange>` requires `Complex64: FromPyObject` through `Vec<T>: FromPyObject`; `Cargo.lock` gains `num-complex` under pyo3.
- S5 review: removed the wrapper gate category from `tests/test_random_circuits.py`; controlled gates are generated uniformly as a random fixed/parametrised/custom family with `controls=`, with kind and controlledness as separate parameters. Controlled gate methods `cx`/`cz`/`cp`/`ccx` remain covered by `tests/test_controls.py`.
- Closeout: S0 to S6 complete; `just check` passes and both example scripts run; `DEC-006` and `DEC-007` recorded; no follow-ups.
