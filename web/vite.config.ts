import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  // Relative URLs let the built site be served from any path.
  base: "./",
  plugins: [react()],
});
