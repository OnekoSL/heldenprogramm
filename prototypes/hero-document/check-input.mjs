import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import path from "node:path";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import process from "node:process";
import Ajv2020 from "ajv/dist/2020.js";

const root = path.dirname(fileURLToPath(import.meta.url));
const schema = JSON.parse(
  await readFile(path.join(root, "fixture.schema.json"), "utf8"),
);
const fixture = JSON.parse(
  await readFile(path.join(root, "fixture.json"), "utf8"),
);
const validate = new Ajv2020({ strict: true, allErrors: true }).compile(schema);
assert(validate(fixture), JSON.stringify(validate.errors));
const ids = new Set();
const states = new Set();
for (const section of fixture.sections) {
  assert(!ids.has(section.id), `duplicate section: ${section.id}`);
  ids.add(section.id);
  for (const block of section.blocks) {
    assert.equal(block.headers.length, block.widths.length);
    const width = block.widths.reduce((sum, n) => sum + n, 0);
    assert(
      width <= (section.orientation === "portrait" ? 183 : 270),
      "page width exceeded",
    );
    for (const row of block.rows) {
      assert.equal(row.length, block.headers.length);
      row.forEach((cell) => states.add(cell.state));
    }
  }
}
assert.deepEqual([...states].sort(), [
  "known",
  "not-applicable",
  "unknown",
  "writing",
]);
// Negative cases protect the distinction that future DOC-002 must preserve.
for (const cell of [
  { state: "unknown", text: "0" },
  { state: "known" },
  { state: "not-applicable", text: "" },
]) {
  const invalid = structuredClone(fixture);
  invalid.sections[0].blocks[0].rows[0][0] = cell;
  assert(!validate(invalid), "ambiguous cell accepted");
}
console.log(
  `Renderer-Eingabevertrag v1: ${ids.size} Abschnitte, Geometrie und vier Wertzustände geprüft.`,
);
const sha = (bytes) => createHash("sha256").update(bytes).digest("hex");
const fonts = JSON.parse(
  await readFile(path.join(root, "fonts/manifest.json"), "utf8"),
);
for (const file of fonts.files) {
  assert.equal(
    sha(await readFile(path.join(root, "fonts", file.path))),
    file.sha256,
    `changed font/license: ${file.path}`,
  );
}
// Regeneration first validates inputs/fonts, then creates new evidence.
if (process.argv.includes("--input-only")) process.exit(0);
// Full renderer execution is separate; this gate rejects stale evidence.
const evidence = JSON.parse(
  await readFile(path.join(root, "evidence/review.json"), "utf8"),
);
const repository = path.resolve(root, "../..");
for (const source of evidence.sources) {
  assert.equal(
    sha(await readFile(path.join(repository, source.path))),
    source.sha256,
    `renderer evidence is stale: ${source.path}`,
  );
}
for (const renderer of ["typst", "webview"]) {
  const report = JSON.parse(
    await readFile(path.join(root, `evidence/${renderer}-report.json`), "utf8"),
  );
  assert(report.passed && report.repeated_page_content);
  assert.equal(
    report.first.pages.length,
    evidence[renderer].reviewed_pages.length,
  );
  assert.equal(report.first.sha256, evidence[renderer].pdf_sha256);
  assert.deepEqual(
    evidence[renderer].reviewed_pages,
    report.first.pages.map((page) => page.page),
  );
}
assert(evidence.tauri.same_pdf && evidence.tauri.exit_code === 0);
const desktopWebview = JSON.parse(
  await readFile(path.join(root, "evidence/tauri-webview-report.json"), "utf8"),
);
assert(desktopWebview.passed && desktopWebview.repeated_page_content);
assert.equal(desktopWebview.first.sha256, evidence.webview.pdf_sha256);
console.log("Schriften und Bezug der Renderer-/Sichtnachweise geprüft.");
