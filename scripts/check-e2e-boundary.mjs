import { execFileSync } from "node:child_process";
import { readFile, readdir } from "node:fs/promises";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const readJson = async (relativePath) =>
  JSON.parse(await readFile(path.join(root, relativePath), "utf8"));

const [productionConfig, productionCapability, e2eConfig, e2eCapability] =
  await Promise.all([
    readJson("apps/desktop/src-tauri/tauri.conf.json"),
    readJson("apps/desktop/src-tauri/capabilities/default.json"),
    readJson("apps/desktop/src-tauri/tauri.e2e.conf.json"),
    readJson("apps/desktop/src-tauri/e2e/capability.json"),
  ]);

if (productionConfig.app?.withGlobalTauri === true) {
  errors.push("Die Produktionskonfiguration aktiviert withGlobalTauri.");
}
if (e2eConfig.app?.withGlobalTauri !== true) {
  errors.push("Die E2E-Konfiguration aktiviert withGlobalTauri nicht.");
}
if (
  JSON.stringify(e2eConfig.app?.security?.capabilities) !==
  JSON.stringify(["e2e-main"])
) {
  errors.push(
    "Die E2E-Konfiguration verwendet nicht exklusiv die Test-Capability.",
  );
}

const permissionName = (permission) =>
  typeof permission === "string" ? permission : permission.identifier;
const productionPermissions =
  productionCapability.permissions.map(permissionName);
const e2ePermissions = e2eCapability.permissions.map(permissionName);
const testPermissions = [
  "wdio-webdriver:default",
  "wdio:allow-execute",
  "wdio:allow-get-window-states",
];

for (const permission of productionPermissions) {
  if (!e2ePermissions.includes(permission)) {
    errors.push(`Die E2E-Capability verliert Produktionsrecht ${permission}.`);
  }
}
for (const permission of e2ePermissions) {
  if (
    !productionPermissions.includes(permission) &&
    !testPermissions.includes(permission)
  ) {
    errors.push(`Unerwartetes zusätzliches E2E-Recht ${permission}.`);
  }
}
for (const permission of testPermissions) {
  if (!e2ePermissions.includes(permission)) {
    errors.push(`Das erforderliche E2E-Recht ${permission} fehlt.`);
  }
}
if (productionPermissions.some((permission) => permission.startsWith("wdio"))) {
  errors.push("Die Produktions-Capability enthält ein WDIO-Recht.");
}

const cargoManifest = await readFile(
  path.join(root, "apps/desktop/src-tauri/Cargo.toml"),
  "utf8",
);
for (const dependency of ["tauri-plugin-wdio", "tauri-plugin-wdio-webdriver"]) {
  const line = cargoManifest
    .split(/\r?\n/u)
    .find((candidate) => candidate.startsWith(`${dependency} =`));
  if (!line?.includes("optional = true")) {
    errors.push(`${dependency} ist nicht ausschließlich optional eingebunden.`);
  }
}

try {
  const cargoTree = execFileSync(
    "cargo",
    ["tree", "--locked", "-p", "heldenprogramm", "--edges", "normal"],
    { cwd: root, encoding: "utf8" },
  );
  if (/tauri-plugin-wdio/u.test(cargoTree)) {
    errors.push("Der normale Cargo-Featurebaum aktiviert WDIO-Testplugins.");
  }
} catch (error) {
  errors.push(
    `Cargo-Featurebaum konnte nicht geprüft werden: ${String(error)}`,
  );
}

const distRoot = path.join(root, "apps/desktop/dist");
try {
  const files = await collectFiles(distRoot);
  for (const file of files) {
    const content = await readFile(file, "utf8");
    if (/wdioTauri|TAURI_WEBDRIVER_PORT|plugin:wdio/iu.test(content)) {
      errors.push(
        `Produktions-Frontend enthält WDIO-Instrumentierung: ${path.relative(root, file)}.`,
      );
    }
  }
} catch (error) {
  errors.push(
    `Produktions-Frontend konnte nicht geprüft werden: ${String(error)}`,
  );
}

if (errors.length > 0) {
  for (const error of errors.sort()) console.error(error);
  process.exitCode = 1;
} else {
  console.log(
    "E2E-Grenze geprüft: Der Produktionsbuild enthält keine WDIO-Instrumentierung.",
  );
}

async function collectFiles(directory) {
  const files = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const absolute = path.join(directory, entry.name);
    if (entry.isDirectory()) files.push(...(await collectFiles(absolute)));
    else if (/\.(?:css|html|js)$/u.test(entry.name)) files.push(absolute);
  }
  return files.sort((left, right) => left.localeCompare(right, "en"));
}
