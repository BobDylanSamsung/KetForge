# KET-4.0 log

## 2026-12-24: S1 deviation

- `ketforge-core` exports `count_qubits`, so the bindings word the negative-index message like the core does, without a second copy of the plural rule.
- S2: `Explanation.latex()` now escapes `_` in the call (`add\_gate`), because KaTeX in marimo rejects a bare underscore in `\text{}`.
- S3: `bell.py` writes the SVG without a date and with a fixed hash salt, so reruns leave it unchanged.
- S3: CI is unverified until the branch is pushed.
- S3: the minimum Python is now 3.11 (spec D6). 3.10 failed type checking (`typing.Self`) and rendered different PNGs. Record it in `DECISIONS.md` in S4.
- S5: `ghz.py` also writes `ghz_overview.png` for the README, which embeds it and `bell_run.png`; the other combined figures are mostly explanation text.
- S5: the plotting `ImportError` and example docs no longer say `pip install 'ketforge[plot]'`, as KetForge is not on PyPI.

## 2026-12-24: S6 and close-out of KET-4.0

- Checked from a fresh GitHub clone of `a6c902f` on Python 3.13: `just setup`, `just examples` (including the tutorial) and `just check` pass, and the committed figures stay unchanged. README and `docs/usage.md` code blocks run with the output shown, and all relative links resolve.
- CI passed on `main` after the merge (Python 3.11 and 3.14), which closes the open point from S3.
- `v0.1.0` is not tagged. The user chose to tag after Milestone 5, so the first tag has the final `Operation.targets` API.
- Follow-up: `BL-024` (prebuilt wheels and PyPI). Milestone 4 acceptance holds.
