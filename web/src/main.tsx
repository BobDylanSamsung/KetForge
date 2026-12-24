import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import init from "./wasm/ketforge_wasm.js";

const root = document.getElementById("root");
if (!root) throw new Error("index.html has no #root element");

await init();
createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
