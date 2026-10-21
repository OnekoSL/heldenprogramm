import { execFileSync } from "node:child_process";
import { mkdir, readFile } from "node:fs/promises";
import path from "node:path";
import assert from "node:assert/strict";
import { root, resourceRoot, checkResources } from "./pdf-resources.mjs";

await checkResources();
const output = path.join(root, ".cache/doc004");
await mkdir(output, { recursive: true });
const run = (args) =>
  execFileSync("cargo", args, {
    cwd: root,
    stdio: "inherit",
    windowsHide: true,
  });
run([
  "run",
  "--locked",
  "-p",
  "heldenprogramm-hero-pdf",
  "--example",
  "export_pdf_fixtures",
  "--",
  path.join(output, "input"),
]);
run([
  "run",
  "--locked",
  "-p",
  "heldenprogramm-hero-pdf",
  "--example",
  "selected_output",
  "--",
  path.join(output, "input/referenz.json"),
  resourceRoot,
  output,
]);
for (const [name, titles] of [
  ["besitz-kampf", ["Besitz", "Kampf"]],
  ["talente", ["Talente"]],
]) {
  const proof = JSON.parse(
    await readFile(path.join(output, `${name}.json`), "utf8"),
  );
  assert.deepEqual(
    proof.layout.sections.slice(0, titles.length).map((s) => s.title),
    titles,
  );
  assert(!proof.layout.felder.some((f) => f.abschnitt === "Stammdaten"));
  if (process.platform === "win32")
    run([
      "run",
      "--locked",
      "-p",
      "heldenprogramm-hero-print",
      "--example",
      "inspect_output",
      "--",
      path.join(output, `${name}.pdf`),
      path.join(output, name),
    ]);
}
execFileSync(
  process.env.HELDENPROGRAMM_PDF_PYTHON ?? "python",
  ["-X", "utf8", "scripts/check-output-pdf.py", output],
  {
    cwd: root,
    stdio: "inherit",
    windowsHide: true,
  },
);
console.log(
  "DOC-004: Abschnittsauswahl, unveränderte Eingaben, bytegleiche PDFs und native Seitenprüfung erfolgreich.",
);
