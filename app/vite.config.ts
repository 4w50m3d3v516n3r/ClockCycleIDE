import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vitest/config";

const purify = fileURLToPath(new URL("./node_modules/dompurify/dist/purify.es.mjs", import.meta.url));

export default defineConfig({
  plugins: [
    svelte(),
    {
      // Monaco 0.58 has its own copy of DOMPurify 3.4.17, with known holes.
      name: "newer-dompurify",
      enforce: "pre",
      resolveId: (id, from) => (id.endsWith("dompurify/dompurify.js") && from?.includes("monaco-editor") ? purify : null),
    },
    {
      // The IDE has menus, no command palette: F1 and the context menu of Monaco would open one.
      name: "no-palette",
      enforce: "pre",
      resolveId: (id, from) => (/\/quickAccess\/standalone\w+QuickAccess\.js$/.test(id) && from?.includes("register.all") ? "\0nothing" : null),
      load: (id) => (id === "\0nothing" ? "export {}" : null),
    },
  ],
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  optimizeDeps: { exclude: ["monaco-editor"] },
  build: { target: "es2022", chunkSizeWarningLimit: 5000 },
  test: { include: ["src/**/*.test.ts"] },
});
