import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";

const scriptRoot = dirname(fileURLToPath(import.meta.url));
const websiteRoot = resolve(scriptRoot, "..");
const schemaPath = resolve(websiteRoot, "assets/schemas/extension-pack-1.json");
const fixturePath = resolve(scriptRoot, "fixtures/extension-packs.json");

const schema = JSON.parse(readFileSync(schemaPath, "utf8"));
const packs = JSON.parse(readFileSync(fixturePath, "utf8"));
const ajv = new Ajv2020({ allErrors: true, strict: true });
const validate = ajv.compile(schema);

if (!Array.isArray(packs)) {
  throw new Error("extension pack fixture must be a JSON array");
}

for (const pack of packs) {
  if (!validate(pack)) {
    const details = ajv.errorsText(validate.errors, { separator: "\n" });
    throw new Error(`extension pack ${pack?.id ?? "<unknown>"} failed schema validation:\n${details}`);
  }
}

console.log(`extension schemas ok: ${packs.length} packs validated`);
