# KET-2.2 log

## 2026-12-22: S1 deviations

- `ScriptedRng` lives in `tests/sampling.rs`, not `tests/common/mod.rs`, because only that file uses it.
- The comparator case draws `0` instead of `1 << 63`. With a total of `1 − 5e-9`, `u = ½ · total` is not exactly on a CDF step, so the `1 << 63` case would depend on rounding. `0` catches the same `<` bug, which returns the zero-probability index 0.
