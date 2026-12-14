// Builds the editors' engine (crates/cc-web) as WebAssembly, for the window and its tests.
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const run = (program, ...args) => spawnSync(program, args, { cwd: root, stdio: "inherit" }).status === 0;
const build = () => run("cargo", "build", "-q", "-p", "cc-web", "--target", "wasm32-unknown-unknown", "--profile", "web");

// The first time on a PC Rust may not have this target yet.
if (!build() && !(run("rustup", "target", "add", "wasm32-unknown-unknown") && build())) process.exit(1);
mkdirSync(`${root}/app/src/engine`, { recursive: true });
copyFileSync(`${root}/target/wasm32-unknown-unknown/web/cc_web.wasm`, `${root}/app/src/engine/engine.wasm`);
