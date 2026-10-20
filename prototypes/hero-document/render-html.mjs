import { readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.dirname(fileURLToPath(import.meta.url));
const [input, output] = process.argv.slice(2);
if (!input || !output)
  throw new Error("render-html.mjs input.json output.html");
const data = JSON.parse(await readFile(input, "utf8"));
const escape = (s) =>
  String(s)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
const display = (cell) =>
  cell.state === "known"
    ? cell.text
    : {
        unknown: "nicht bekannt",
        "not-applicable": "entfällt",
        writing: "________________",
      }[cell.state];
const font = async (style) =>
  (await readFile(path.join(root, "fonts", `NotoSans-${style}.ttf`))).toString(
    "base64",
  );
const sections = data.sections
  .map(
    (s) => `<section class="${s.orientation}">
<h1>${escape(s.title)}</h1><p>${escape(s.subtitle)}</p>
${s.blocks
  .map(
    (b) => `<h2>${escape(b.title)}</h2><table>
<colgroup>${b.widths.map((w) => `<col style="width:${w}mm">`).join("")}</colgroup>
<thead><tr><th colspan="${b.headers.length}">${escape(data.hero)} · ${escape(s.title)} · Fortsetzungen mit gleichem Kopf</th></tr>
<tr>${b.headers.map((h) => `<th>${escape(h)}</th>`).join("")}</tr></thead>
<tbody>${b.rows.map((row) => `<tr>${row.map((c) => `<td>${escape(display(c))}</td>`).join("")}</tr>`).join("")}</tbody>
</table>`,
  )
  .join("")}</section>`,
  )
  .join("");
await writeFile(
  output,
  `<!doctype html><html lang="de"><meta charset="utf-8">
<title>${escape(data.title)}</title><style>
@font-face{font-family:Noto;src:url(data:font/ttf;base64,${await font("Regular")})}
@font-face{font-family:Noto;src:url(data:font/ttf;base64,${await font("Bold")});font-weight:700}
@page portrait{size:A4 portrait;margin:22mm 12mm 20mm 15mm}
@page landscape{size:A4 landscape;margin:22mm 12mm 20mm 15mm}
@page portrait:left{margin-left:12mm;margin-right:15mm}
@page landscape:left{margin-left:12mm;margin-right:15mm}
*{box-sizing:border-box}body{margin:0;font:10pt Noto;color:#000;background:#fff}
.portrait{page:portrait}.landscape{page:landscape}section+section{break-before:page}
h1{font-size:14pt;margin:0 0 4mm}h2{font-size:12pt;margin:4mm 0 2mm;break-after:avoid}
p{margin:0 0 4mm}table{border-collapse:collapse;table-layout:fixed;margin:0 0 3mm;font-size:9pt}
thead{display:table-header-group}th{text-align:left;font-weight:700}
td,th{border:.35pt solid #a0a0a0;padding:1.5mm;white-space:pre-wrap;overflow-wrap:anywhere;vertical-align:top}
tr{break-inside:auto}
</style><body>${sections}</body></html>`,
  "utf8",
);
