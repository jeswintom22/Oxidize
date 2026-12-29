import { readFileSync } from "node:fs";
import { compile } from "./server/compile.mjs";
import { defineConfig } from "vite";

export default defineConfig({
  base: process.env.OXIDIZE_BASE || "/",
  // Package the matching sheet and frame map together, even on subpath deployments.
  define: {
    __FLECK_CLIPS__: JSON.stringify(
      JSON.parse(
        readFileSync(
          new URL("./public/fleck/Fleck.json", import.meta.url),
          "utf8",
        ),
      ).animations,
    ),
    __FLECK_SHEET__: JSON.stringify(
      "data:image/png;base64," +
        readFileSync(
          new URL("./public/fleck/Fleck-Sprites.png", import.meta.url),
          "base64",
        ),
    ),
  },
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
