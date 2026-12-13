import { build } from "esbuild";
import { copyFile, mkdir, rm } from "node:fs/promises";

await rm("dist", { recursive: true, force: true });
await mkdir("dist", { recursive: true });

await build({
  entryPoints: ["src/main.ts"],
  bundle: true,
  outdir: "dist",
  entryNames: "main",
  format: "esm",
  platform: "browser",
  target: "chrome110",
  minify: true,
  sourcemap: false,
  logLevel: "info",
});

await copyFile("index.html", "dist/index.html");
