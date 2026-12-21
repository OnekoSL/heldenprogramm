import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { runInNewContext } from "node:vm";

// Resolve through the real consumers: a separate test dependency would not
// verify the overrides used by WDIO, Mocha and ESLint.
const cliUrl = import.meta.resolve("@wdio/cli");
const cliRequire = createRequire(cliUrl);
const { resolve } = await import(
  pathToFileURL(cliRequire.resolve("import-meta-resolve"))
);
const configUrl = resolve("@wdio/config/node", cliUrl);
const { ConfigParser } = await import(configUrl);
const configRequire = createRequire(configUrl);
const glob = configRequire("glob");
const frameworkRequire = createRequire(
  import.meta.resolve("@wdio/mocha-framework"),
);
const mochaRequire = createRequire(frameworkRequire.resolve("mocha"));
const serialize = mochaRequire("serialize-javascript");
const eslintRequire = createRequire(import.meta.resolve("eslint"));
const { escape, minimatch } = eslintRequire("minimatch");

async function fixture(t) {
  const directory = await mkdtemp(
    path.join(os.tmpdir(), "helden-security-{eins,zwei} "),
  );
  t.after(() => rm(directory, { recursive: true, force: true }));
  return directory;
}

test("WDIO findet Testdateien und beachtet Ausschlüsse mit aktualisiertem glob", async (t) => {
  const directory = await fixture(t);
  await mkdir(path.join(directory, "cases"));
  for (const name of ["eins.cjs", "zwei.cjs", "ausgeschlossen.cjs"])
    await writeFile(path.join(directory, "cases", name), "");
  const configFile = path.join(directory, "wdio.conf.mjs");
  await writeFile(
    configFile,
    `export const config = ${JSON.stringify({
      capabilities: [],
      specs: ["./cases/*.cjs"],
      exclude: ["./cases/ausgeschlossen.cjs"],
    })};`,
  );
  const config = new ConfigParser(configFile);
  await config.initialize();
  assert.deepEqual(
    config
      .getSpecs()
      .map((file) => path.basename(file))
      .sort(),
    ["eins.cjs", "zwei.cjs"],
  );
});

test("glob schließt absolute Pfade auch bei Klammern im Stammverzeichnis aus", async (t) => {
  // GHSA-c6wh-w8c3-cv3g: absolute ignore rules used to lose literal braces.
  const directory = await fixture(t);
  await writeFile(path.join(directory, "sichtbar.txt"), "öffentlich");
  await writeFile(path.join(directory, "privat.txt"), "synthetisch");
  const matches = glob.sync("/*.txt", {
    cwd: directory,
    root: directory,
    ignore: ["/privat.txt"],
    nodir: true,
  });
  assert.deepEqual(
    matches.map((file) => path.basename(file)),
    ["sichtbar.txt"],
  );
});

test("minimatch behandelt maskierte Dateinamen ausschließlich als Literale", () => {
  // GHSA-c859-jr93-m5j4: leading !/# and braces must not alter matching.
  for (const windowsPathsNoEscape of [false, true]) {
    const options = { windowsPathsNoEscape, magicalBraces: true };
    for (const filename of ["!secret.txt", "#notes.md", "x{a,b}"]) {
      const pattern = escape(filename, options);
      assert.equal(minimatch(filename, pattern, options), true);
      for (const other of ["passwd", "secret.txt", "notes.md", "xa", "xb"])
        assert.equal(minimatch(other, pattern, options), false);
    }
  }
});

test("Mocha führt gefundene Testdateien auch im parallelen Worker aus", async (t) => {
  const directory = await fixture(t);
  for (const name of ["eins", "zwei"])
    await writeFile(
      path.join(directory, `${name}.spec.cjs`),
      `const assert = require('node:assert/strict');
       describe('${name}', () => it('besteht', () => assert.equal(2 + 2, 4)));`,
    );
  const output = execFileSync(
    process.execPath,
    [
      frameworkRequire.resolve("mocha/bin/mocha.js"),
      "*.spec.cjs",
      "--parallel",
      "--jobs",
      "2",
      "--reporter",
      "json",
      "--no-config",
      "--no-package",
    ],
    { cwd: directory, encoding: "utf8", timeout: 30_000, windowsHide: true },
  );
  const report = JSON.parse(output);
  assert.equal(report.stats.tests, 2);
  assert.equal(report.stats.passes, 2);
  assert.equal(report.stats.failures, 0);
});

test("Mochas Serializer erhält RegExp und Datum und weist manipulierte Datumswerte ab", () => {
  const restored = runInNewContext(
    `(${serialize({ pattern: /held/gi, date: new Date("2026-12-06T00:00:00Z") })})`,
    {},
    { timeout: 1_000 },
  );
  assert.equal(restored.pattern.source, "held");
  assert.equal(restored.pattern.flags, "gi");
  assert.equal(restored.date.toISOString(), "2026-12-06T00:00:00.000Z");

  // GHSA-5c6j-r48x-rmvq: a spoofed ISO string must not become executable code.
  const date = new Date("2026-12-06T00:00:00Z");
  date.toISOString = () => '2026-12-06T00:00:00Z");unexpected();("';
  assert.throws(() => serialize({ date }), /Invalid Date ISO string/);
});

test("Mochas Serializer maskiert ein schließendes script-Tag am Funktionsende", () => {
  // GHSA-m5mm-p8h7-m29v: the delimiter can come from surrounding output.
  function example() {
    return 1;
  }
  example.toString = () => "function example() { return 1 }//</script";
  const output = serialize({ example }, { space: 2 });
  assert.equal(/<\/script/iu.test(output), false);
});

test("Beide Cheerio-Selektorpfade von WebdriverIO laden den korrigierten CSS-Parser", () => {
  const wdio = createRequire(import.meta.resolve("webdriverio"));
  const cheerio = createRequire(wdio.resolve("cheerio"));
  const select = createRequire(cheerio.resolve("cheerio-select"));
  const css = createRequire(select.resolve("css-select"));
  for (const consumer of [select, css]) {
    const { version } = consumer("css-what/package.json");
    assert.equal(version, "8.1.0");
  }
  const $ = wdio("cheerio").load(
    '<ul><li class="held">A</li><li class="held">B</li><li>C</li></ul>',
  );
  assert.equal($("ul > li.held:first").text(), "A");
  assert.equal($("li:not(.held)").text(), "C");
});
