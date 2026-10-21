import { execFileSync } from "node:child_process";
import {
  readFile,
  mkdir,
  copyFile,
  mkdtemp,
  writeFile,
  rm,
} from "node:fs/promises";
import assert from "node:assert/strict";
import os from "node:os";
import path from "node:path";
import { checkResources, root, resourceRoot } from "./pdf-resources.mjs";

if (process.platform !== "win32")
  throw new Error("Die PDF-Abnahme läuft unter Windows x64.");
await checkResources();
const invalidResources = await mkdtemp(
  path.join(os.tmpdir(), "pdf-resource-check-"),
);
try {
  await copyFile(
    path.join(resourceRoot, "manifest.json"),
    path.join(invalidResources, "manifest.json"),
  );
  await writeFile(path.join(invalidResources, "unfreigegeben.txt"), "neutral");
  await assert.rejects(checkResources(invalidResources), /Freigabeliste/);
} finally {
  await rm(invalidResources, { recursive: true, force: true });
}
const output = path.join(root, ".cache/doc003");
const input = path.join(output, "input");
await mkdir(input, { recursive: true });
const run = (command, args, env = {}) =>
  execFileSync(command, args, {
    cwd: root,
    stdio: "inherit",
    windowsHide: true,
    env: { ...process.env, ...env },
  });
run("cargo", [
  "run",
  "--locked",
  "-p",
  "heldenprogramm-hero-pdf",
  "--example",
  "export_pdf_fixtures",
  "--",
  input,
]);
run("cargo", [
  "build",
  "--locked",
  "-p",
  "heldenprogramm-hero-pdf",
  "--bin",
  "render-hero-pdf",
]);
const exe = path.join(root, "target/debug/render-hero-pdf.exe");
const python = process.env.HELDENPROGRAMM_PDF_PYTHON ?? "python";
for (const name of [
  "referenz",
  "entwurf",
  "fehlende-grundlagen",
  "vorlaeufig",
  "langtext",
  "duplex",
  "quellen",
  "gaben",
]) {
  const options =
    name === "duplex" ? ["--duplex"] : name === "quellen" ? ["--quellen"] : [];
  for (const suffix of ["", "-repeat"])
    run(exe, [
      path.join(input, `${name}.json`),
      resourceRoot,
      path.join(output, name + suffix),
      ...options,
    ]);
  const first = await readFile(path.join(output, name, "heldendokument.pdf"));
  const second = await readFile(
    path.join(output, name + "-repeat", "heldendokument.pdf"),
  );
  if (!first.equals(second)) throw new Error(`${name}: PDF nicht bytegleich`);
  run(python, [
    "-X",
    "utf8",
    "scripts/check-pdf-output.py",
    path.join(output, name),
  ]);
}
run(
  "cargo",
  [
    "test",
    "--locked",
    "-p",
    "heldenprogramm-hero-pdf",
    "qa_gemischte_ausrichtungen",
  ],
  { HELDENPROGRAMM_PDF_QA_OUTPUT: path.join(output, "querformat") },
);
run(python, [
  "-X",
  "utf8",
  "scripts/check-pdf-output.py",
  path.join(output, "querformat"),
]);
const mixed = JSON.parse(
  await readFile(path.join(output, "querformat/pdf-pruefung.json"), "utf8"),
);
if (new Set(mixed.pages.map((p) => p.orientation)).size !== 2)
  throw new Error("Gemischte Ausrichtungen fehlen.");
console.log(
  "DOC-003: Neun neutrale PDF-Muster technisch geprüft; Sichtprüfung separat erforderlich.",
);
run("cargo", [
  "build",
  "--locked",
  "-p",
  "heldenprogramm",
  "--example",
  "document_pdf_probe",
]);
// Examples live one directory below the application. Stage the probe beside the
// real app resources, so it exercises exactly the normal resource resolution.
const probe = path.join(root, "target/debug/document_pdf_probe.exe");
await copyFile(
  path.join(root, "target/debug/examples/document_pdf_probe.exe"),
  probe,
);
execFileSync(
  probe,
  [path.join(input, "referenz.json"), path.join(output, "tauri")],
  {
    cwd: output,
    stdio: "inherit",
    windowsHide: true,
  },
);
if (
  !(await readFile(path.join(output, "tauri/heldendokument.pdf"))).equals(
    await readFile(path.join(output, "referenz/heldendokument.pdf")),
  )
)
  throw new Error("Tauri-PDF weicht vom direkten Dienstaufruf ab.");
