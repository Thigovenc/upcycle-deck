import { defineConfig } from "vitest/config";

// The agent serves the built panel at /panel/. In development, Vite proxies the API to a local agent.
export default defineConfig({
  base: "/panel/",
  build: {
    // Old phones: Android 7+ with an updated "Android System WebView".
    target: ["es2019", "chrome70"],
    outDir: "dist",
  },
  server: {
    proxy: {
      // The agent signs its own certificate; this only skips the check for the local dev proxy.
      "/api": { target: "https://127.0.0.1:8765", ws: true, secure: false },
      "/pair": { target: "https://127.0.0.1:8765", secure: false },
    },
  },
  test: {
    environment: "jsdom",
    css: true, // the theme tests read the real files
  },
});
