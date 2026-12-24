# KET-4.0 log

## 2026-12-24: S1 deviation

- `ketforge-core` exports `count_qubits`, so the bindings word the negative-index message like the core does, without a second copy of the plural rule.
- S2: `Explanation.latex()` now escapes `_` in the call (`add\_gate`), because KaTeX in marimo rejects a bare underscore in `\text{}`.
- S3: `bell.py` writes the SVG without a date and with a fixed hash salt, so reruns leave it unchanged.
- S3: CI is unverified until the branch is pushed.
- S3: the minimum Python is now 3.11 (spec D6). 3.10 failed type checking (`typing.Self`) and rendered different PNGs. Record it in `DECISIONS.md` in S4.
