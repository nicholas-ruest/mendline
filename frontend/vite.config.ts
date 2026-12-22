import { defineConfig } from "vite";
export default defineConfig({ root: ".", base: "./", build: { outDir: "../dist", emptyOutDir: true }, test: { include: ["src/**/*.test.ts"] } });
