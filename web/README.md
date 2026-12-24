# KetForge web app

The browser circuit builder: React and TypeScript over the Rust core compiled to WebAssembly.

```sh
just web-dev     # serve locally; rerun after changing Rust code
just web-build   # build the static site into web/dist
just web         # build, lint and test
```

Design: [Architecture, web app](../docs/ARCHITECTURE.md#45-web-app-web).
