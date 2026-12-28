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
      "/api": { target: "http://127.0.0.1:8765", ws: true },
    },
  },
  test: {
    environment: "jsdom",
  },
});
