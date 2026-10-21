import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import {
  readFile,
  writeFile,
  mkdir,
  copyFile,
  mkdtemp,
  rm,
  readdir,
} from "node:fs/promises";
import path from "node:path";
import os from "node:os";
import { fileURLToPath } from "node:url";

export const root = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "..",
);
export const manifestPath = path.join(
  root,
  "crates/hero-pdf/resources/manifest.json",
);
export const resourceRoot = path.join(
  root,
  "apps/desktop/src-tauri/pdf-resources",
);
export const digest = (bytes) =>
  createHash("sha256").update(bytes).digest("hex");
export async function checkResources(directory = resourceRoot) {
  const bytes = await readFile(manifestPath);
  const manifest = JSON.parse(bytes);
  if (!bytes.equals(await readFile(path.join(directory, "manifest.json"))))
    throw new Error("PDF-Ressourcenmanifest abweichend.");
  const actual = [];
  async function collect(relative = "") {
    for (const entry of await readdir(path.join(directory, relative), {
      withFileTypes: true,
    })) {
      const name = relative ? `${relative}/${entry.name}` : entry.name;
      if (entry.isDirectory()) await collect(name);
      else if (entry.isFile()) actual.push(name);
      else throw new Error(`Unzulässige PDF-Ressource: ${name}`);
    }
  }
  await collect();
  const expected = [
    "manifest.json",
    ...manifest.files.map((file) => file.path),
  ];
  if (JSON.stringify(actual.sort()) !== JSON.stringify(expected.sort()))
    throw new Error(
      "PDF-Ressourcenverzeichnis enthält nicht exakt die Freigabeliste.",
    );
  for (const file of manifest.files) {
    if (digest(await readFile(path.join(directory, file.path))) !== file.sha256)
      throw new Error(`PDF-Ressource abweichend: ${file.path}`);
    if (
      file.source &&
      digest(await readFile(path.join(root, file.source))) !== file.sha256
    )
      throw new Error(`PDF-Quellpin veraltet: ${file.source}`);
  }
  return manifest;
}

async function prepare(archiveArgument) {
  const manifest = JSON.parse(await readFile(manifestPath, "utf8"));
  const archive = archiveArgument
    ? path.resolve(archiveArgument)
    : path.join(root, ".cache/tools/typst-0.15.1.zip");
  let bytes;
  try {
    bytes = await readFile(archive);
  } catch (error) {
    if (archiveArgument || error.code !== "ENOENT") throw error;
    const response = await fetch(manifest.archive_url);
    if (!response.ok)
      throw new Error(`Typst-Download: HTTP ${response.status}`, {
        cause: error,
      });
    bytes = Buffer.from(await response.arrayBuffer());
    if (digest(bytes) !== manifest.archive_sha256)
      throw new Error("Typst-Archivprüfsumme abweichend.", { cause: error });
    await mkdir(path.dirname(archive), { recursive: true });
    await writeFile(archive, bytes);
  }
  if (digest(bytes) !== manifest.archive_sha256)
    throw new Error("Typst-Archivprüfsumme abweichend.");
  const temporary = await mkdtemp(
    path.join(os.tmpdir(), "heldenprogramm-pdf-resources-"),
  );
  try {
    execFileSync("tar", ["-xf", archive, "-C", temporary], {
      windowsHide: true,
    });
    for (const file of manifest.files) {
      const source = file.source
        ? path.join(root, file.source)
        : path.join(temporary, file.archive_path);
      if (digest(await readFile(source)) !== file.sha256)
        throw new Error(`PDF-Ressource abweichend: ${file.path}`);
      const target = path.join(resourceRoot, file.path);
      await mkdir(path.dirname(target), { recursive: true });
      await copyFile(source, target);
    }
    await copyFile(manifestPath, path.join(resourceRoot, "manifest.json"));
    await checkResources();
  } finally {
    await rm(temporary, { recursive: true, force: true });
  }
}

if (
  process.argv[1] &&
  path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)
) {
  const [mode, flag, archive] = process.argv.slice(2);
  if (mode === "prepare" && (!flag || (flag === "--archive" && archive)))
    await prepare(archive);
  else if (mode === "check" && !flag) await checkResources();
  else
    throw new Error(
      "Aufruf: pdf-resources.mjs prepare [--archive ZIP] | check",
    );
  console.log(
    "PDF-Ressourcen und Quellenpins geprüft: Typst 0.15.1, Layout 1.",
  );
}
