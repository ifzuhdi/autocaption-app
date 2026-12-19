// Type-checks and builds the interface, then runs the transcriber tests when they exist.
import { execSync } from "node:child_process";
import { existsSync } from "node:fs";
const run = (cmd) => execSync(cmd, { stdio: "inherit" });
run("npm run build");
if (existsSync("sidecar/tests")) run("sidecar\\.venv\\Scripts\\python.exe -m pytest -q sidecar/tests");
