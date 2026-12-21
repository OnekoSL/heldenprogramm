import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

const root = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "../..",
);

function requiredEnvironment(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`${name} fehlt für den privaten E2E-Lauf.`);
  return path.resolve(value);
}

const application = path.join(root, "target", "release", "heldenprogramm.exe");
const spec = requiredEnvironment("HELDENPROGRAMM_E2E_SPEC");
requiredEnvironment("HELDENPROGRAMM_RULEPACK");
requiredEnvironment("HELDENPROGRAMM_E2E_TEMP");

export const config = {
  runner: "local",
  specs: [spec],
  maxInstances: 1,
  services: [
    [
      "@wdio/tauri-service",
      {
        appBinaryPath: application,
        driverProvider: "embedded",
        embeddedPort: 4445,
        startTimeout: 120_000,
        captureBackendLogs: false,
        captureFrontendLogs: false,
      },
    ],
  ],
  capabilities: [
    {
      browserName: "tauri",
      "tauri:options": { application },
    },
  ],
  logLevel: "warn",
  bail: 0,
  waitforTimeout: 10_000,
  connectionRetryTimeout: 120_000,
  connectionRetryCount: 0,
  framework: "mocha",
  reporters: ["spec"],
  mochaOpts: {
    ui: "bdd",
    // Vollständige Referenzhelden samt Dateirundlauf benötigen bis zu zehn Minuten.
    // WDIO liest das Runnable-Limit vor Testbeginn; ein this.timeout(...) im
    // Testkörper verlängert seinen bereits gestarteten Timer nicht.
    // Vorab registrierte kleinere .timeout(...)-Grenzen bleiben wirksam.
    timeout: 600_000,
    retries: 0,
    grep: process.env.HELDENPROGRAMM_E2E_GREP,
  },
};
