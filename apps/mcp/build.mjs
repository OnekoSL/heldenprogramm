import { build } from "esbuild";
import { fileURLToPath } from "node:url";
import { readFile, readdir, writeFile } from "node:fs/promises";
import path from "node:path";

const outfile = fileURLToPath(
  new URL(
    "../desktop/src-tauri/mcp-resources/heldenprogramm-mcp.cjs",
    import.meta.url,
  ),
);
const result = await build({
  entryPoints: [fileURLToPath(new URL("src/server.mjs", import.meta.url))],
  outfile,
  bundle: true,
  platform: "node",
  format: "cjs",
  target: "node24",
  metafile: true,
});

// Ship the license notices for the packages actually included in the bundle.
const packages = new Map();
for (const input of Object.keys(result.metafile.inputs).filter((name) =>
  name.includes("node_modules"),
)) {
  let directory = path.dirname(path.resolve(input));
  while (path.dirname(directory) !== directory) {
    try {
      const manifest = JSON.parse(
        await readFile(path.join(directory, "package.json"), "utf8"),
      );
      if (manifest.name) {
        packages.set(directory, manifest);
        break;
      }
    } catch {
      /* An input can be several directories below its package root. */
    }
    directory = path.dirname(directory);
  }
}
const notices = [];
for (const [directory, manifest] of packages) {
  const files = (await readdir(directory, { withFileTypes: true })).filter(
    (entry) =>
      entry.isFile() &&
      /^(licen[cs]e|copying|notice)([.-].*)?$/i.test(entry.name),
  );
  const texts = await Promise.all(
    files.map((entry) => readFile(path.join(directory, entry.name), "utf8")),
  );
  notices.push(
    `${manifest.name}@${manifest.version}\nLicense: ${manifest.license ?? "See included notices"}\n\n${texts.join("\n\n")}`,
  );
}
await writeFile(
  path.join(path.dirname(outfile), "THIRD-PARTY-NOTICES.txt"),
  notices.sort().join("\n\n--------------------\n\n"),
);
