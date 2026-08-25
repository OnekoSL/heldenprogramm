import { readFile, readdir } from "node:fs/promises";
import path from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

import Ajv2020 from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import { parse as parseYaml } from "yaml";

const repositoryRoot = path.resolve(
  path.dirname(fileURLToPath(import.meta.url)),
  "..",
);
const schemasRoot = path.join(repositoryRoot, "schemas");
const fixturesRoot = path.join(schemasRoot, "fixtures");
const fixtureExtensions = new Set([".json", ".yaml", ".yml"]);

async function listFiles(directory) {
  let entries;

  try {
    entries = await readdir(directory, { withFileTypes: true });
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === "ENOENT") {
      throw new Error(
        `Verzeichnis fehlt: ${path.relative(repositoryRoot, directory)}`,
        { cause: error },
      );
    }
    throw error;
  }

  const files = [];
  for (const entry of entries.sort((left, right) =>
    left.name.localeCompare(right.name),
  )) {
    const entryPath = path.join(directory, entry.name);
    if (entry.isDirectory()) {
      files.push(...(await listFiles(entryPath)));
    } else if (entry.isFile()) {
      files.push(entryPath);
    }
  }

  return files;
}

async function parseDataFile(filePath) {
  const source = await readFile(filePath, "utf8");
  const extension = path.extname(filePath).toLowerCase();

  try {
    return extension === ".json" ? JSON.parse(source) : parseYaml(source);
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    throw new Error(`${path.relative(repositoryRoot, filePath)}: ${detail}`, {
      cause: error,
    });
  }
}

function fixtureDirectoryFor(schemaPath, expectation) {
  const relativeSchemaPath = path.relative(schemasRoot, schemaPath);
  const schemaName = relativeSchemaPath.replace(/\.schema\.json$/u, "");
  return path.join(fixturesRoot, schemaName, expectation);
}

async function loadFixtures(schemaPath, expectation) {
  const directory = fixtureDirectoryFor(schemaPath, expectation);
  const fixturePaths = (await listFiles(directory)).filter((filePath) =>
    fixtureExtensions.has(path.extname(filePath).toLowerCase()),
  );

  if (fixturePaths.length === 0) {
    throw new Error(
      `Keine ${expectation}-Fixtures für ${path.relative(repositoryRoot, schemaPath)}`,
    );
  }

  return Promise.all(
    fixturePaths.map(async (filePath) => ({
      filePath,
      value: await parseDataFile(filePath),
    })),
  );
}

async function validateSchemas() {
  const allSchemaFiles = await listFiles(schemasRoot);
  const schemaPaths = allSchemaFiles.filter((filePath) => {
    const relativePath = path.relative(schemasRoot, filePath);
    return (
      !relativePath.startsWith(`fixtures${path.sep}`) &&
      relativePath.endsWith(".schema.json")
    );
  });

  if (schemaPaths.length === 0) {
    throw new Error("Keine *.schema.json-Dateien unter schemas/ gefunden.");
  }

  const ajv = new Ajv2020({ allErrors: true, strict: true });
  addFormats(ajv);
  for (const format of [
    "int8",
    "int16",
    "int32",
    "int64",
    "uint8",
    "uint16",
    "uint32",
    "uint64",
  ]) {
    ajv.addFormat(format, {
      type: "number",
      validate: Number.isInteger,
    });
  }

  const schemas = [];
  for (const schemaPath of schemaPaths) {
    const schema = await parseDataFile(schemaPath);
    if (
      typeof schema !== "object" ||
      schema === null ||
      !("$id" in schema) ||
      typeof schema.$id !== "string"
    ) {
      throw new Error(
        `${path.relative(repositoryRoot, schemaPath)} benötigt eine stringförmige $id.`,
      );
    }
    if (!ajv.validateSchema(schema)) {
      throw new Error(
        `${path.relative(repositoryRoot, schemaPath)} ist kein gültiges Schema:\n${ajv.errorsText(ajv.errors, { separator: "\n" })}`,
      );
    }

    ajv.addSchema(schema, schema.$id);
    schemas.push({ schema, schemaPath });
  }

  let validFixtureCount = 0;
  let invalidFixtureCount = 0;

  for (const { schema, schemaPath } of schemas) {
    const validate = ajv.getSchema(schema.$id);
    if (!validate) {
      throw new Error(
        `Schema konnte nicht kompiliert werden: ${path.relative(repositoryRoot, schemaPath)}`,
      );
    }

    const validFixtures = await loadFixtures(schemaPath, "valid");
    for (const fixture of validFixtures) {
      if (!validate(fixture.value)) {
        throw new Error(
          `${path.relative(repositoryRoot, fixture.filePath)} sollte gültig sein:\n${ajv.errorsText(validate.errors, { separator: "\n" })}`,
        );
      }
      validFixtureCount += 1;
    }

    const invalidFixtures = await loadFixtures(schemaPath, "invalid");
    for (const fixture of invalidFixtures) {
      if (validate(fixture.value)) {
        throw new Error(
          `${path.relative(repositoryRoot, fixture.filePath)} sollte ungültig sein, wurde aber akzeptiert.`,
        );
      }
      invalidFixtureCount += 1;
    }
  }

  console.log(
    `Schema-Prüfung erfolgreich: ${schemas.length} Schema(s), ${validFixtureCount} gültige und ${invalidFixtureCount} ungültige Fixture(s).`,
  );
}

try {
  await validateSchemas();
} catch (error) {
  const message = error instanceof Error ? error.message : String(error);
  console.error(`Schema-Prüfung fehlgeschlagen:\n${message}`);
  process.exitCode = 1;
}
