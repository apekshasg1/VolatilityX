import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Dev server on :5173 proxies /api to the Rust backend on :8080.
export default defineConfig({
  plugins: [react()],
  server: { port: 5173, proxy: { "/api": "http://127.0.0.1:8080" } },
});
