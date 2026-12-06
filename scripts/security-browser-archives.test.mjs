import assert from "node:assert/strict";
import { once } from "node:events";
import {
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  realpath,
  rm,
  writeFile,
} from "node:fs/promises";
import { createServer } from "node:http";
import { findPackageJSON } from "node:module";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { pathToFileURL } from "node:url";
import { crc32 } from "node:zlib";

// Resolve the dependency actually used by WebdriverIO, including pnpm overrides.
const utilsManifestPath = await realpath(
  findPackageJSON("@wdio/utils", import.meta.resolve("webdriverio")),
);
const utilsManifest = JSON.parse(await readFile(utilsManifestPath, "utf8"));
const browserManifestPath = await realpath(
  findPackageJSON("@puppeteer/browsers", utilsManifestPath),
);
const browserManifest = JSON.parse(await readFile(browserManifestPath, "utf8"));
const browserRoot = path.dirname(browserManifestPath);
const browsers = await import(
  pathToFileURL(path.resolve(browserRoot, browserManifest.main)).href
);
const { unpackArchive, extractZipWithYauzl } = await import(
  pathToFileURL(path.join(browserRoot, "lib/fileUtil.js")).href
);

// Small, uncompressed synthetic ZIPs keep duplicate names and Unix symlink bits.
// No real browser executable, user file or third-party archive is used here.
function zip(entries) {
  const localRecords = [];
  const directoryRecords = [];
  let offset = 0;
  for (const { name, content = "", mode = 0o100644 } of entries) {
    const nameBytes = Buffer.from(name);
    const data = Buffer.from(content);
    const checksum = crc32(data);
    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt16LE(20, 4);
    local.writeUInt16LE(0x800, 6);
    local.writeUInt32LE(checksum, 14);
    local.writeUInt32LE(data.length, 18);
    local.writeUInt32LE(data.length, 22);
    local.writeUInt16LE(nameBytes.length, 26);
    localRecords.push(local, nameBytes, data);

    const central = Buffer.alloc(46);
    central.writeUInt32LE(0x02014b50, 0);
    central.writeUInt16LE(0x0314, 4);
    central.writeUInt16LE(20, 6);
    central.writeUInt16LE(0x800, 8);
    central.writeUInt32LE(checksum, 16);
    central.writeUInt32LE(data.length, 20);
    central.writeUInt32LE(data.length, 24);
    central.writeUInt16LE(nameBytes.length, 28);
    central.writeUInt32LE((mode * 65536) >>> 0, 38);
    central.writeUInt32LE(offset, 42);
    directoryRecords.push(central, nameBytes);
    offset += local.length + nameBytes.length + data.length;
  }
  const directory = Buffer.concat(directoryRecords);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(entries.length, 8);
  end.writeUInt16LE(entries.length, 10);
  end.writeUInt32LE(directory.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...localRecords, directory, end]);
}

async function temporary(t) {
  const directory = await mkdtemp(
    path.join(os.tmpdir(), "heldenprogramm-security-"),
  );
  t.after(async () => {
    assert.equal(
      path.dirname(path.resolve(directory)),
      path.resolve(os.tmpdir()),
    );
    assert(path.basename(directory).startsWith("heldenprogramm-security-"));
    await rm(directory, { recursive: true, force: true });
  });
  return directory;
}

function assertInside(root, target) {
  const relative = path.relative(root, target);
  assert(
    relative !== ".." &&
      !relative.startsWith(`..${path.sep}`) &&
      !path.isAbsolute(relative),
    `Ein entpackter Link verlässt das Zielverzeichnis: ${relative}`,
  );
}

async function assertContainedTree(root, directory = root) {
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const file = path.join(directory, entry.name);
    if (entry.isSymbolicLink()) {
      const target = await readlink(file);
      assertInside(root, path.resolve(path.dirname(file), target));
      // Check the resolved target too: a lexically safe chain can still escape.
      try {
        assertInside(root, await realpath(file));
      } catch (error) {
        if (error.code !== "ENOENT") throw error;
      }
    } else if (entry.isDirectory()) {
      await assertContainedTree(root, file);
    }
  }
}

test("WDIO lädt die tatsächlich aufgelöste Browser-API", async () => {
  await import(
    pathToFileURL(
      path.resolve(
        path.dirname(utilsManifestPath),
        utilsManifest.exports["./node"].import,
      ),
    ).href
  );
  for (const name of [
    "install",
    "canDownload",
    "resolveBuildId",
    "detectBrowserPlatform",
    "Cache",
    "computeExecutablePath",
    "getDownloadUrl",
  ]) {
    assert.equal(typeof browsers[name], "function", name);
  }
  assert.equal(browsers.Browser.CHROMEDRIVER, "chromedriver");
  assert.equal(browsers.ChromeReleaseChannel.STABLE, "stable");
});

test("Browser-Installation entpackt ein legitimes ZIP und behält die WDIO-API", async (t) => {
  const directory = await temporary(t);
  const content = "synthetische Testdatei, niemals ausführen";
  const archive = zip([
    { name: "chromedriver-win64/chromedriver.exe", content },
  ]);
  const requests = [];
  const server = createServer((request, response) => {
    requests.push({ method: request.method, url: request.url });
    response.writeHead(200, {
      "Content-Type": "application/zip",
      "Content-Length": archive.length,
    });
    response.end(request.method === "HEAD" ? undefined : archive);
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => new Promise((resolve) => server.close(resolve)));
  const progress = [];
  const options = {
    browser: browsers.Browser.CHROMEDRIVER,
    platform: browsers.BrowserPlatform.WIN64,
    buildId: "123.0.0.1",
    cacheDir: path.join(directory, "cache"),
    baseUrl: `http://127.0.0.1:${server.address().port}`,
    unpack: true,
    downloadProgressCallback: (...values) => progress.push(values),
  };
  assert.equal(
    await browsers.resolveBuildId(
      options.browser,
      options.platform,
      options.buildId,
    ),
    options.buildId,
  );
  assert.equal(await browsers.canDownload(options), true);
  const installed = await browsers.install(options);
  const executable = browsers.computeExecutablePath(options);
  assert.equal(installed.executablePath, executable);
  assert.equal(await readFile(executable, "utf8"), content);
  assert.equal((await lstat(executable)).isFile(), true);
  assert.equal(progress.at(-1)?.[0], archive.length);
  assert.equal(progress.at(-1)?.[1], archive.length);
  assert.deepEqual(requests, [
    { method: "HEAD", url: "/123.0.0.1/win64/chromedriver-win64.zip" },
    { method: "GET", url: "/123.0.0.1/win64/chromedriver-win64.zip" },
  ]);
  assert.equal((await browsers.install(options)).executablePath, executable);
  assert.equal(
    requests.length,
    2,
    "Eine vorhandene Installation wird wiederverwendet.",
  );
});

test("ZIP-Bibliotheks-Fallback entpackt ein legitimes Archiv", async (t) => {
  const directory = await temporary(t);
  const target = path.join(directory, "extract");
  const archive = path.join(directory, "input.zip");
  await mkdir(target);
  await writeFile(
    archive,
    zip([{ name: "nested/example.txt", content: "synthetische Testdaten" }]),
  );
  await extractZipWithYauzl(archive, target);
  assert.equal(
    await readFile(path.join(target, "nested/example.txt"), "utf8"),
    "synthetische Testdaten",
  );
  await assertContainedTree(target);
});

test("Browser-Download verwendet den konfigurierten HTTP-Proxy", async (t) => {
  const directory = await temporary(t);
  const content = "synthetische Testdatei über lokalen Proxy";
  const archive = zip([
    { name: "chromedriver-win64/chromedriver.exe", content },
  ]);
  let directRequests = 0;
  const destination = createServer((_request, response) => {
    directRequests++;
    response.writeHead(500);
    response.end();
  });
  destination.listen(0, "127.0.0.1");
  await once(destination, "listening");
  t.after(() => new Promise((resolve) => destination.close(resolve)));
  const proxyRequests = [];
  const proxy = createServer((request, response) => {
    proxyRequests.push({ method: request.method, url: request.url });
    response.writeHead(200, {
      "Content-Type": "application/zip",
      "Content-Length": archive.length,
    });
    response.end(request.method === "HEAD" ? undefined : archive);
  });
  proxy.listen(0, "127.0.0.1");
  await once(proxy, "listening");
  t.after(() => new Promise((resolve) => proxy.close(resolve)));

  const proxyUrl = `http://127.0.0.1:${proxy.address().port}`;
  const environment = {
    HTTP_PROXY: proxyUrl,
    http_proxy: proxyUrl,
    HTTPS_PROXY: proxyUrl,
    https_proxy: proxyUrl,
    ALL_PROXY: proxyUrl,
    all_proxy: proxyUrl,
    NO_PROXY: "",
    no_proxy: "",
    npm_config_http_proxy: proxyUrl,
    npm_config_https_proxy: proxyUrl,
    npm_config_proxy: proxyUrl,
    npm_config_noproxy: "",
  };
  const previous = new Map(
    Object.keys(environment).map((key) => [key, process.env[key]]),
  );
  Object.assign(process.env, environment);
  try {
    const options = {
      browser: browsers.Browser.CHROMEDRIVER,
      platform: browsers.BrowserPlatform.WIN64,
      buildId: "123.0.0.2",
      cacheDir: path.join(directory, "cache"),
      baseUrl: `http://127.0.0.1:${destination.address().port}`,
      unpack: true,
    };
    assert.equal(await browsers.canDownload(options), true);
    const installed = await browsers.install(options);
    assert.equal(await readFile(installed.executablePath, "utf8"), content);
    const downloadUrl = `${options.baseUrl}/123.0.0.2/win64/chromedriver-win64.zip`;
    assert.deepEqual(proxyRequests, [
      { method: "HEAD", url: downloadUrl },
      { method: "GET", url: downloadUrl },
    ]);
    assert.equal(directRequests, 0, "Der Proxy darf nicht umgangen werden.");
  } finally {
    for (const [key, value] of previous) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
  }
});

const attacks = [
  [
    "relativer Pfadausbruch",
    [{ name: "../outside.txt", content: "verändert" }],
  ],
  [
    "Symlink mit externem Ziel",
    [{ name: "escape", content: "../outside.txt", mode: 0o120777 }],
  ],
  [
    "Symlink und Dateieintrag mit identischem Namen",
    [
      { name: "escape", content: "../outside.txt", mode: 0o120777 },
      { name: "escape", content: "verändert" },
    ],
  ],
  [
    "Symlink-Kette mit lexikalisch internem Ziel",
    [
      { name: "first", content: ".", mode: 0o120777 },
      { name: "second", content: "first/../outside.txt", mode: 0o120777 },
      { name: "second", content: "verändert" },
    ],
  ],
];

for (const [extractorName, extract] of [
  ["Standard", unpackArchive],
  ["Bibliotheks-Fallback", extractZipWithYauzl],
]) {
  for (const [name, entries] of attacks) {
    test(
      `ZIP-Sicherheitsgrenze (${extractorName}): ${name}`,
      { timeout: 30_000 },
      async (t) => {
        const directory = await temporary(t);
        const target = path.join(directory, "extract");
        const outside = path.join(directory, "outside.txt");
        const archive = path.join(directory, "input.zip");
        await mkdir(target);
        await writeFile(outside, "unverändert");
        await writeFile(archive, zip(entries));
        // Both rejecting and safely extracting an archive are allowed. A rejected
        // archive must not have modified outside files or left escaping links.
        await extract(archive, target).catch(() => undefined);
        assert.equal(await readFile(outside, "utf8"), "unverändert");
        await assertContainedTree(target);
      },
    );
  }
}
