# ketforge-wasm

WebAssembly bindings that let the web app run `ketforge-core` in the browser.

```sh
just web   # rebuild the module and run its tests
```

The tests are in [`web/tests`](../../web/tests), because they run the compiled module from JavaScript. Design: [Architecture, WebAssembly bindings](../../docs/ARCHITECTURE.md#44-webassembly-bindings-cratesketforge-wasm).
