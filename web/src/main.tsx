import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.tsx";
import "@fontsource-variable/inter";
import "@fontsource/ibm-plex-mono/500.css";
import "@fontsource/spectral/600.css";
import "./styles.css";
import init from "./wasm/ketforge_wasm.js";

const root = document.getElementById("root");
if (!root) throw new Error("index.html has no #root element");

await init();
createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
