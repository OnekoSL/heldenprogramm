import { execFileSync } from "node:child_process";
import { access, readFile } from "node:fs/promises";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import { checkResources } from "./pdf-resources.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const mode = process.argv[2];
const expectedVersion = "0.2.0-beta.2";
const privateResource =
  "apps/desktop/src-tauri/private-resources/dsa-4.1-wdh3-0.2.0-alpha.112.rulepack.json";
const errors = [];

if (!new Set(["versions", "boundary"]).has(mode)) {
  console.error("Aufruf: check-release-boundary.mjs <versions|boundary>");
  process.exit(1);
}

const readJson = async (relativePath) =>
  JSON.parse(await readFile(path.join(root, relativePath), "utf8"));

if (mode === "versions") {
  const [
    rootPackage,
    desktopPackage,
    contractsPackage,
    tauriConfig,
    mcpPackage,
  ] = await Promise.all([
    readJson("package.json"),
    readJson("apps/desktop/package.json"),
    readJson("packages/contracts/package.json"),
    readJson("apps/desktop/src-tauri/tauri.conf.json"),
    readJson("apps/mcp/package.json"),
  ]);
  for (const [name, value] of [
    ["Root-pnpm-Paket", rootPackage.version],
    ["Desktop-pnpm-Paket", desktopPackage.version],
    ["Vertragspaket", contractsPackage.version],
    ["Tauri-Konfiguration", tauriConfig.version],
    ["MCP-Adapter", mcpPackage.version],
  ]) {
    if (value !== expectedVersion) {
      errors.push(
        `${name} hat Version ${String(value)} statt ${expectedVersion}.`,
      );
    }
  }

  const cargoToml = await readFile(path.join(root, "Cargo.toml"), "utf8");
  const desktopCargoToml = await readFile(
    path.join(root, "apps/desktop/src-tauri/Cargo.toml"),
    "utf8",
  );
  for (const [name, content] of [
    ["Cargo-Workspace", cargoToml],
    ["Tauri-Crate", desktopCargoToml],
  ]) {
    const version = content.match(/^version\s*=\s*"([^"]+)"/mu)?.[1];
    if (version !== expectedVersion) {
      errors.push(
        `${name} hat Version ${String(version)} statt ${expectedVersion}.`,
      );
    }
  }
} else {
  await checkResources();
  const [productionConfig, releaseConfig] = await Promise.all([
    readJson("apps/desktop/src-tauri/tauri.conf.json"),
    readJson("apps/desktop/src-tauri/tauri.private-release.conf.json"),
  ]);
  if (productionConfig.bundle?.active !== false) {
    errors.push("Der normale Produktionsbuild darf kein Bundle erzeugen.");
  }
  if (
    JSON.stringify(productionConfig.bundle?.resources) !==
    JSON.stringify({ "pdf-resources/": "pdf/", "mcp-resources/": "mcp/" })
  ) {
    errors.push(
      "Der normale Produktionsbuild darf nur geprüfte PDF- und MCP-Ressourcen mitliefern.",
    );
  }
  if (releaseConfig.bundle?.active !== true) {
    errors.push(
      "Die private Release-Konfiguration aktiviert das Bundle nicht.",
    );
  }
  if (releaseConfig.bundle?.resources?.["mcp-resources/"] !== "mcp/") {
    errors.push("Die private Ausgabe enthält den MCP-Adapter nicht.");
  }
  try {
    await access(
      path.join(
        root,
        "apps/desktop/src-tauri/mcp-resources/heldenprogramm-mcp.cjs",
      ),
    );
  } catch {
    errors.push(
      "Das gebündelte MCP-Programm fehlt; zuerst pnpm mcp:build ausführen.",
    );
  }
  if (
    JSON.stringify(releaseConfig.bundle?.targets) !== JSON.stringify(["nsis"])
  ) {
    errors.push(
      "Die private Release-Konfiguration muss ausschließlich NSIS erzeugen.",
    );
  }
  if (releaseConfig.bundle?.windows?.nsis?.installMode !== "currentUser") {
    errors.push(
      "Der private Installer ist nicht auf den aktuellen Benutzer begrenzt.",
    );
  }
  if (
    JSON.stringify(releaseConfig.bundle?.windows?.nsis?.languages) !==
    JSON.stringify(["German"])
  ) {
    errors.push(
      "Der private Installer verwendet nicht ausschließlich Deutsch.",
    );
  }
  if (
    releaseConfig.bundle?.windows?.webviewInstallMode?.type !==
    "offlineInstaller"
  ) {
    errors.push(
      "Die vollständige Offline-WebView2-Laufzeit ist nicht konfiguriert.",
    );
  }
  if (
    releaseConfig.bundle?.resources?.[
      "private-resources/dsa-4.1-wdh3-0.2.0-alpha.112.rulepack.json"
    ] !== "regeldaten/dsa-4.1-wdh3-0.2.0-alpha.112.rulepack.json"
  ) {
    errors.push("Die private Regelpaket-Ressource ist nicht exakt festgelegt.");
  }

  const cargoManifest = await readFile(
    path.join(root, "apps/desktop/src-tauri/Cargo.toml"),
    "utf8",
  );
  if (!/^private-release\s*=\s*\[\]/mu.test(cargoManifest)) {
    errors.push("Das leere Cargo-Feature private-release fehlt.");
  }
  const cargoTree = execFileSync(
    "cargo",
    ["tree", "--locked", "-p", "heldenprogramm", "--edges", "normal"],
    { cwd: root, encoding: "utf8" },
  );
  if (/\.rulepack\.json|private-resources/iu.test(cargoTree)) {
    errors.push(
      "Der normale Cargo-Featurebaum verweist auf private Ressourcen.",
    );
  }

  try {
    await access(path.join(root, privateResource));
    errors.push(
      "Im normalen Checkout liegt eine private Regelpaket-Ressource.",
    );
  } catch {
    // Erwarteter datenfreier Zustand.
  }

  const tracked = execFileSync("git", ["ls-files"], {
    cwd: root,
    encoding: "utf8",
  })
    .split(/\r?\n/u)
    .filter(Boolean);
  for (const file of tracked) {
    if (/private-resources|release-staging/iu.test(file)) {
      errors.push(`Private Release-Datei wird von Git erfasst: ${file}.`);
    }
  }
}

if (errors.length > 0) {
  for (const error of errors.sort()) console.error(error);
  process.exitCode = 1;
} else {
  console.log(
    mode === "versions"
      ? `App-Versionen stimmen überein: ${expectedVersion}.`
      : "Release-Grenze geprüft: Der normale Build bleibt datenfrei und ungebündelt.",
  );
}
