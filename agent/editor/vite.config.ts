import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

// Two pages: the editor, and the phone preview it shows in a frame. The frame keeps the panel's
// own CSS and orientation rules away from the editor's.
export default defineConfig({
  plugins: [react()],
  build: { rollupOptions: { input: ["index.html", "preview.html"] } },
});
