# KET-2.2 log

## 2026-12-22: S1 deviations

- `ScriptedRng` lives in `tests/sampling.rs`, not `tests/common/mod.rs`, because only that file uses it.
- The comparator case draws `0` instead of `1 << 63`. With a total of `1 − 5e-9`, `u = ½ · total` is not exactly on a CDF step, so the `1 << 63` case would depend on rounding. `0` catches the same `<` bug, which returns the zero-probability index 0.

## 2026-12-23: Close out

- `ScriptedRng` borrows its slice (`Copied<slice::Iter<'a, u64>>`) instead of owning a `Vec`, because clippy `-D warnings` rejected `to_vec().into_iter()`.
- S2 was implemented before the S1 RED run was reviewed, so the tests were never shown failing against the `todo!()` stub.
- The seeded golden counts for `sample(100, seed=7)` on `Circuit(2).h(0).h(1)` were pinned before review: `00: 25, 01: 30, 10: 23, 11: 22`.
- Docs also touched: README sampling paragraph and example.
- No follow-ups; nothing moved to `docs/BACKLOG.md`.
