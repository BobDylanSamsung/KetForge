# Python tests

Tests of the public API against analytical results, NumPy Kronecker products and Qiskit. Rust tests live in [`crates/ketforge-core/tests/`](../crates/ketforge-core/tests/).

```sh
just python                  # build, lint, type-check and test
uv run pytest tests/test_explain.py   # one file, after just setup
```

[`common.py`](common.py) holds shared helpers. See [Architecture, Verification](../docs/ARCHITECTURE.md#44-verification).
