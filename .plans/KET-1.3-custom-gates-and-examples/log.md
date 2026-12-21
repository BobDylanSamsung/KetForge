# KET-1.3 log

## 2026-12-21

- S0 (agreed during S1 review, committed before S1): `statevector` became a `Circuit` method (`circuit.statevector()`), removing the module-level function; recorded as `DEC-006`. Updated bindings, stub, `__init__`, example, tests, README, `ARCHITECTURE.md`, `LAYERS.md` and `IMPLEMENTATION_PLAN.md`. Package outcomes decision renumbered from `DEC-006` to `DEC-007`.
- S1 tests now import shared `TOLERANCE` from `tests/common.py`; each test owns its gate angles. S1 changes stashed before committing S0.
