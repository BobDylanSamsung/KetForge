# ketforge-py

PyO3 bindings that build the `ketforge._ketforge` extension module.

```sh
just setup   # rebuild after changing Rust code
```

Update [`_ketforge.pyi`](../../python/ketforge/_ketforge.pyi) by hand when the Python-facing API changes. Design: [Architecture, PyO3 bindings](../../docs/ARCHITECTURE.md#42-pyo3-bindings-cratesketforge-py).
