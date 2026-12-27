import { compile } from "./server/compile.mjs";
import { defineConfig } from "vite";

export default defineConfig({
  base: process.env.OXIDIZE_BASE || "/",
  plugins: [
    {
      name: "oxidize-compile",
      configureServer(s) {
        s.middlewares.use("/api/compile", compile);
      },
      configurePreviewServer(s) {
        s.middlewares.use("/api/compile", compile);
      },
    },
  ],
  build: {
    rollupOptions: {
      output: {
        manualChunks(id) {
          if (id.includes("/node_modules/monaco-editor/")) return "monaco";
        },
      },
    },
  },
});
