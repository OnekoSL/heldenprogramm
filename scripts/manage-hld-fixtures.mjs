import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";
import { format as formatWithPrettier } from "prettier";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const fixtureRoot = path.join(
  root,
  "crates",
  "hld-import",
  "tests",
  "fixtures",
);
const manifestPath = path.join(fixtureRoot, "manifest.json");
const sha256Pattern = /^[0-9a-f]{64}$/u;

function sha256(bytes) {
  return createHash("sha256").update(bytes).digest("hex");
}

function crc32(bytes) {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit += 1) {
      crc = (crc >>> 1) ^ (0xedb88320 & -(crc & 1));
    }
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function storedZip(entries) {
  const local = [];
  const central = [];
  let offset = 0;
  for (const entry of entries) {
    const name = Buffer.from(entry.name, "utf8");
    const data = entry.bytes;
    const checksum = crc32(data);
    const localHeader = Buffer.alloc(30);
    localHeader.writeUInt32LE(0x04034b50, 0);
    localHeader.writeUInt16LE(20, 4);
    localHeader.writeUInt16LE(0x0800, 6);
    localHeader.writeUInt16LE(0, 8);
    localHeader.writeUInt16LE(0, 10);
    localHeader.writeUInt16LE(0x21, 12);
    localHeader.writeUInt32LE(checksum, 14);
    localHeader.writeUInt32LE(data.length, 18);
    localHeader.writeUInt32LE(data.length, 22);
    localHeader.writeUInt16LE(name.length, 26);
    local.push(localHeader, name, data);

    const centralHeader = Buffer.alloc(46);
    centralHeader.writeUInt32LE(0x02014b50, 0);
    centralHeader.writeUInt16LE(20, 4);
    centralHeader.writeUInt16LE(20, 6);
    centralHeader.writeUInt16LE(0x0800, 8);
    centralHeader.writeUInt16LE(0, 10);
    centralHeader.writeUInt16LE(0, 12);
    centralHeader.writeUInt16LE(0x21, 14);
    centralHeader.writeUInt32LE(checksum, 16);
    centralHeader.writeUInt32LE(data.length, 20);
    centralHeader.writeUInt32LE(data.length, 24);
    centralHeader.writeUInt16LE(name.length, 28);
    centralHeader.writeUInt32LE(offset, 42);
    central.push(centralHeader, name);
    offset += localHeader.length + name.length + data.length;
  }
  const centralBytes = Buffer.concat(central);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(entries.length, 8);
  end.writeUInt16LE(entries.length, 10);
  end.writeUInt32LE(centralBytes.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...local, centralBytes, end]);
}

function insideFixtureRoot(relative) {
  const absolute = path.resolve(fixtureRoot, relative);
  if (!absolute.startsWith(`${fixtureRoot}${path.sep}`)) {
    throw new Error(`Fixture-Pfad verlässt den Fixture-Bereich: ${relative}`);
  }
  return absolute;
}

function collectLiteralValues(xml) {
  const values = [];
  for (const match of xml.matchAll(/\s[\w:.-]+="([^"]*)"/gu)) {
    values.push(match[1]);
  }
  for (const pattern of [
    /<!\[CDATA\[([\s\S]*?)\]\]>/gu,
    /<!--([\s\S]*?)-->/gu,
    /<\?(?!xml\b)[\w:.-]+\s*([\s\S]*?)\?>/gu,
  ]) {
    for (const match of xml.matchAll(pattern)) {
      if (match[1].trim()) values.push(match[1].trim());
    }
  }
  const withoutSpecial = xml
    .replaceAll(/<!\[CDATA\[[\s\S]*?\]\]>/gu, "")
    .replaceAll(/<!--[\s\S]*?-->/gu, "")
    .replaceAll(/<\?[^?]*\?>/gu, "");
  for (const match of withoutSpecial.matchAll(/>([^<]+)</gu)) {
    if (match[1].trim()) values.push(match[1].trim());
  }
  return values;
}

function verifyPrivacy(xml, source, allowedValues) {
  const forbidden = [
    [/\b[^\s@]+@[^\s@]+\.[^\s@]+\b/u, "E-Mail-Adresse"],
    [/[A-Za-z]:[\\/]/u, "absoluter Windows-Pfad"],
    [/(?:^|\s)\/(?:home|Users|mnt)\//u, "absoluter Benutzerpfad"],
    [
      /\b[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\b/iu,
      "UUID",
    ],
    [/\b\d{4}-\d{2}-\d{2}\b/u, "Datum"],
  ];
  for (const [pattern, label] of forbidden) {
    if (pattern.test(xml))
      throw new Error(`${source}: ${label} ist unzulässig.`);
  }
  for (const value of collectLiteralValues(xml)) {
    if (!/^-?\d+(?:[.,]\d+)?$/u.test(value) && !allowedValues.has(value)) {
      throw new Error(
        `${source}: nicht allowgelisteter Fixture-Wert: ${value}`,
      );
    }
  }
}

async function buildFixture(fixture, allowedValues) {
  if (!/^[a-z0-9-]+$/u.test(fixture.id)) {
    throw new Error(`Ungültige Fixture-ID: ${fixture.id}`);
  }
  if (fixture.datei !== `${fixture.id}.hld`) {
    throw new Error(
      `${fixture.id}: Dateiname muss der Fixture-ID entsprechen.`,
    );
  }
  const entries = [];
  const names = new Set();
  for (const entry of [...fixture.eintraege].sort((a, b) =>
    a.name.localeCompare(b.name, "en"),
  )) {
    if (names.has(entry.name.toLocaleLowerCase("en-US"))) {
      throw new Error(`${fixture.id}: doppelter Eintragsname ${entry.name}.`);
    }
    names.add(entry.name.toLocaleLowerCase("en-US"));
    const source = insideFixtureRoot(entry.quelle);
    const bytes = await readFile(source);
    const xml = bytes.toString("utf8");
    if (Buffer.from(xml, "utf8").compare(bytes) !== 0) {
      throw new Error(`${entry.quelle}: Quelle ist kein gültiges UTF-8.`);
    }
    verifyPrivacy(xml, entry.quelle, allowedValues);
    entries.push({ name: entry.name, bytes });
    entry.sha256 = sha256(bytes);
  }
  let bytes = storedZip(entries);
  if (fixture.mutation === "truncate-eocd") {
    bytes = bytes.subarray(0, bytes.length - 11);
  } else if (fixture.mutation !== "none") {
    throw new Error(`${fixture.id}: unbekannte Mutation ${fixture.mutation}.`);
  }
  fixture.archiv_sha256 = sha256(bytes);
  return bytes;
}

async function main() {
  const mode = process.argv[2];
  if (!new Set(["generate", "check"]).has(mode) || process.argv.length !== 3) {
    throw new Error("Aufruf: manage-hld-fixtures.mjs <generate|check>");
  }
  const manifest = JSON.parse(await readFile(manifestPath, "utf8"));
  if (manifest.version !== 1 || manifest.synthetic !== true) {
    throw new Error(
      "Fixture-Manifest muss version 1 und synthetic: true besitzen.",
    );
  }
  const allowedValues = new Set(manifest.erlaubte_werte);
  const fixtureNames = new Set();
  const sourceNames = new Set();
  const built = [];
  for (const fixture of manifest.fixtures) {
    if (fixtureNames.has(fixture.datei)) {
      throw new Error(`Doppelte Fixture-Datei: ${fixture.datei}`);
    }
    fixtureNames.add(fixture.datei);
    for (const entry of fixture.eintraege) sourceNames.add(entry.quelle);
    const expectedArchiveHash = fixture.archiv_sha256;
    const expectedEntryHashes = fixture.eintraege.map((entry) => entry.sha256);
    const bytes = await buildFixture(fixture, allowedValues);
    if (mode === "check") {
      if (
        !sha256Pattern.test(expectedArchiveHash) ||
        expectedArchiveHash !== sha256(bytes)
      ) {
        throw new Error(
          `${fixture.datei}: Archivprüfsumme weicht vom Manifest ab.`,
        );
      }
      fixture.eintraege.forEach((entry, index) => {
        if (
          !sha256Pattern.test(expectedEntryHashes[index]) ||
          expectedEntryHashes[index] !== entry.sha256
        ) {
          throw new Error(
            `${fixture.datei}/${entry.name}: Eintragsprüfsumme weicht ab.`,
          );
        }
      });
      const tracked = await readFile(insideFixtureRoot(fixture.datei));
      if (tracked.compare(bytes) !== 0) {
        throw new Error(
          `${fixture.datei}: Archiv ist nicht bytegleich reproduzierbar.`,
        );
      }
    }
    built.push([fixture.datei, bytes]);
  }

  const files = await readdir(fixtureRoot, { withFileTypes: true });
  const actualArchives = files
    .filter((entry) => entry.isFile() && entry.name.endsWith(".hld"))
    .map((entry) => entry.name)
    .sort();
  const expectedArchives = [...fixtureNames].sort();
  if (
    mode === "check" &&
    JSON.stringify(actualArchives) !== JSON.stringify(expectedArchives)
  ) {
    throw new Error(
      "Fixture-Verzeichnis enthält fehlende oder zusätzliche HLD-Archive.",
    );
  }
  const repositoryArchives = execFileSync(
    "git",
    ["ls-files", "--cached", "--others", "--exclude-standard"],
    { cwd: root, encoding: "utf8" },
  )
    .split(/\r?\n/u)
    .filter((file) => file.toLocaleLowerCase("en-US").endsWith(".hld"))
    .map((file) => file.replaceAll("\\", "/"))
    .sort();
  const allowedArchives = expectedArchives
    .map((name) => `crates/hld-import/tests/fixtures/${name}`)
    .sort();
  if (JSON.stringify(repositoryArchives) !== JSON.stringify(allowedArchives)) {
    throw new Error(
      "Außerhalb des synthetischen Fixture-Korpus ist eine HLD-Datei für Git sichtbar.",
    );
  }
  const sourceFiles = await readdir(path.join(fixtureRoot, "sources"));
  const expectedSources = [...sourceNames]
    .map((name) => path.basename(name))
    .sort();
  if (JSON.stringify(sourceFiles.sort()) !== JSON.stringify(expectedSources)) {
    throw new Error(
      "Fixture-Quellen sind nicht exakt durch das Manifest abgedeckt.",
    );
  }

  if (mode === "generate") {
    for (const [name, bytes] of built) {
      await writeFile(insideFixtureRoot(name), bytes);
    }
    await writeFile(
      manifestPath,
      await formatWithPrettier(JSON.stringify(manifest), {
        parser: "json",
        endOfLine: "lf",
      }),
    );
  } else {
    const temporary = await mkdtemp(
      path.join(os.tmpdir(), "heldenprogramm-hld-fixtures-"),
    );
    try {
      for (const [name, bytes] of built) {
        await writeFile(path.join(temporary, name), bytes);
      }
    } finally {
      await rm(temporary, { recursive: true, force: true });
    }
  }
  console.log(
    `${manifest.fixtures.length} synthetische HLD-Fixtures ${mode === "generate" ? "erzeugt" : "bytegleich und datenschutzkonform geprüft"}.`,
  );
}

main().catch((error) => {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
});
