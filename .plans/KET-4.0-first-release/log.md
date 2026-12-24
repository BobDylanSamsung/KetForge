# KET-4.0 log

## 2026-12-24: S1 deviation

- `ketforge-core` exports `count_qubits`, so the bindings word the negative-index message like the core does, without a second copy of the plural rule.
- S2: `Explanation.latex()` now escapes `_` in the call (`add\_gate`), because KaTeX in marimo rejects a bare underscore in `\text{}`.
