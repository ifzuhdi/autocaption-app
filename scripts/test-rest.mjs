// Makes the spoken test clips with Windows' own voice when they are missing, then runs every test.
import { execSync } from "node:child_process";
import { existsSync } from "node:fs";
const run = (cmd) => execSync(cmd, { stdio: "inherit" });
const clips = ["english", "fast", "long-silence", "names", "one-word", "short-silence"];
if (!clips.every((c) => existsSync(`sidecar/tests/fixtures/${c}.wav`))) {
  run("powershell -NoProfile -ExecutionPolicy Bypass -File sidecar/tests/make_fixtures.ps1");
}
run("cargo test --workspace");
run("npm run build");
run("sidecar\\.venv\\Scripts\\python.exe -m pytest -q sidecar/tests");
