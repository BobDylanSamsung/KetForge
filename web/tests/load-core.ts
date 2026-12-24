import { readFileSync } from "node:fs";
import { initSync } from "../src/wasm/ketforge_wasm.js";

const path = new URL("../src/wasm/ketforge_wasm_bg.wasm", import.meta.url);
initSync({ module: readFileSync(path) });
