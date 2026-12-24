import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const dumpDir = process.env.CK3_DATA_TYPES;
const tableDir = process.env.TIGER_TABLES ?? join(import.meta.dirname, "../tiger-tables/src/ck3/include");
if (!dumpDir) {
  console.error("Set CK3_DATA_TYPES to the CK3 data_types export directory.");
  process.exit(1);
}

const tables = new Map([
  ["Global promote", "global-promotes"],
  ["Global function", "global-functions"],
  ["Promote", "promotes"],
  ["Function", "functions"],
]);
const entries = new Map([...tables.keys()].map((kind) => [kind, new Map()]));
const dumpTypes = new Set();
const ignoredHeaders = [];

for (const file of readdirSync(dumpDir).filter((name) => name.endsWith(".txt")).sort()) {
  const text = readFileSync(join(dumpDir, file), "utf8").replaceAll("\r\n", "\n");
  for (const part of text.split(/^ *-{5,} *$/m)) {
    const lines = part.trim().split("\n");
    const [header] = lines;
    if (!header) continue;
    const kind = lines.find((line) => line.startsWith("Definition type: "))?.slice(17);
    if (kind === "Type") {
      dumpTypes.add(header);
      continue;
    }
    if (!tables.has(kind)) continue;

    // Some exported identifiers end in a literal comma. Keep it in the lookup key.
    const match = /^(?:(?<owner>\w+)\.)?(?<name>\w+,?)(?:\((?<args>[^)]*)\))?$/.exec(header);
    if (!match) {
      ignoredHeaders.push(`${file}: ${header}`);
      continue;
    }

    const { owner, name, args = "" } = match.groups;
    // CK3 includes lowercase game concept keys among its exported global functions.
    if (kind === "Global function" && !/[A-Z]/.test(name)) continue;

    const returnType = lines.find((line) => line.startsWith("Return type: "))?.slice(13);
    if (!returnType) throw new Error(`Missing return type: ${header}`);
    const arity = args.trim() ? args.split(",").length : 0;
    const key = owner ? `${owner}.${name}` : name;
    const previous = entries.get(kind).get(key);
    if (previous && (previous.arity !== arity || previous.returnType !== returnType)) {
      throw new Error(`Conflicting ${kind} export: ${key}`);
    }
    entries.get(kind).set(key, { key, owner, name, arity, returnType });
  }
}

const declaredTypes = (file, pattern) =>
  new Set([...readFileSync(file, "utf8").matchAll(pattern)].map((match) => match[1]));
const nativeTypes = declaredTypes(join(tableDir, "../../datatype.rs"), /^    "(\w+)" => Datatype::/gm);
const existingTypes = declaredTypes(join(tableDir, "datatypes.rs"), /^    (\w+),\r?$/gm);
const newTypes = [...dumpTypes].filter((name) => !nativeTypes.has(name) && !existingTypes.has(name)).sort();
const gameTypes = new Set([...existingTypes, ...newTypes]);

function typeToken(type) {
  if (type === "[unregistered]") return "Unknown";
  if (type === "_null_type_") return "void";
  if (nativeTypes.has(type)) return type;
  if (gameTypes.has(type)) return `Ck3(${type})`;
  throw new Error(`Unknown exported type: ${type}`);
}

function signature(entry, kind) {
  const { key, owner, name, arity } = entry;
  const promoteKind = kind === "Function" ? "Promote" : "Global promote";
  const isFunction = kind === "Function" || kind === "Global function";
  const promote = isFunction ? entries.get(promoteKind).get(key) : undefined;
  const identityMethod = owner && (name === "Self" || name === "AccessSelf");
  let returnType = entry.returnType;
  // Unregistered functions can be terminal aliases for promotes, or return an opaque engine value.
  if (returnType === "[unregistered]") {
    if (identityMethod) returnType = owner;
    else if (promote && promote.arity === arity) returnType = promote.returnType;
  }
  return { arity, returnToken: typeToken(returnType) };
}

function existingRows(table) {
  const path = join(tableDir, `data_${table.replaceAll("-", "_")}.rs`);
  const rows = new Map();
  for (const line of readFileSync(path, "utf8").split(/\r?\n/)) {
    if (!line.startsWith('    ("')) continue;
    const match = /^    \("(?<name>[^"]+)", (?:(?<owner>\w+(?:\(\w+\))?), )?Args::(?:(?:Args\(&\[(?<args>.*)\]\))|(?<unknown>Unknown)), (?<returnToken>.+)\),$/.exec(line);
    if (!match) throw new Error(`Cannot read ${path}: ${line}`);
    const { name, owner, args, unknown, returnToken } = match.groups;
    const ownerType = owner?.replace(/^Ck3\((\w+)\)$/, "$1");
    const key = ownerType ? `${ownerType}.${name}` : name;
    // Each currently annotated argument is one invocation such as DType(Ck3(Title)).
    const arity = unknown ? null : [...args.matchAll(/(?:DType|IType|Choice)\(/g)].length;
    rows.set(key, { arity, args, returnToken });
  }
  return rows;
}

const generated = new Map([["datatypes", newTypes.map((type) => `    ${type},`)]]);
const differences = [];
const currentTables = new Map([...tables].map(([kind, file]) => [kind, existingRows(file)]));
for (const [kind, table] of tables) {
  const existing = currentTables.get(kind);
  const exported = entries.get(kind);
  const rows = [];
  for (const [key, entry] of [...exported].sort(([a], [b]) => a.localeCompare(b, "en"))) {
    const { arity, returnToken } = signature(entry, kind);
    const current = existing.get(key);
    if (current) {
      const arityDiffers = arity !== current.arity;
      const returnDiffers = returnToken !== "Unknown" && returnToken !== current.returnToken;
      if (arityDiffers || returnDiffers) {
        differences.push(`${kind}: ${key} (${current.arity ?? "?"}) -> ${current.returnToken}; export (${arity}) -> ${returnToken}`);
      }
      continue;
    }
    const promoteKind = kind === "Function" ? "Promote" : "Global promote";
    const isTerminalAlias = (kind === "Function" || kind === "Global function")
      && entry.returnType === "[unregistered]";
    const promote = isTerminalAlias ? currentTables.get(promoteKind).get(key) : undefined;
    const sameSignature = promote?.arity === arity && promote.returnToken === returnToken;
    const args = sameSignature ? promote.args : Array(arity).fill("DType(Unknown)").join(", ");
    const owner = entry.owner ? `${typeToken(entry.owner)}, ` : "";
    rows.push(`    ("${entry.name}", ${owner}Args::Args(&[${args}]), ${returnToken}),`);
  }
  const absent = [...existing.keys()].filter((key) => !exported.has(key)).length;
  console.log(`${kind}: ${exported.size} exported, ${rows.length} new, ${absent} existing only`);
  generated.set(table, rows);
}

console.log(`Types: ${dumpTypes.size} exported, ${newTypes.length} new`);
for (const header of ignoredHeaders) console.log(`Unparsed export header: ${header}`);
console.log(`Existing signature differences to review: ${differences.length}`);
for (const difference of differences) console.log(difference);

if (process.argv.includes("--write")) {
  for (const [table, rows] of generated) {
    writeFileSync(join(import.meta.dirname, `generated-${table}.rs.txt`), rows.length ? rows.join("\n") + "\n" : "");
  }
}
