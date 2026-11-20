// Convert the official data_types dump into ck3-tiger datafunction table entries, and diff them
// against the existing tiger tables to find what tiger is missing.
//
// Why: tiger's datafunction tables are a hand-maintained subset of the engine's data-binding API,
// so it reports "unknown datafunction" for engine functions it has not recorded. The official
// dump (CK3_DATA_TYPES, exported with the console command DumpDataTypes) is the complete list,
// so the missing entries can be generated instead of written by hand. The generated entries can
// be contributed back to tiger to clear those false reports.
//
// Source: CK3_DATA_TYPES/*.txt, the official dump in the CK3 mod repository.
// Target tables: the tiger checkout, pointed at by the TIGER_TABLES environment variable
// (the directory that holds data_promotes.rs, data_functions.rs, data_global_promotes.rs,
// data_global_functions.rs, and datatypes.rs).
//
// Usage:
//   Set CK3_DATA_TYPES to the game export directory, then run node scripts/convert-data-types.mjs.
//       dry-run: print how many entries the dump holds, how many tiger has, and how many are new.
//   node scripts/convert-data-types.mjs --write
//       also write scripts/generated-{promotes,functions,global-promotes,global-functions}.rs.txt.
//       These are products; they are git-ignored. Insert them before the closing bracket of the
//       matching table array and rebuild tiger to use them.
//
// A type name the dump uses but tiger's Ck3Datatype enum does not model (about 63 GUI/widget
// types) falls back to Unknown, so the entry still compiles.
//
// Two rules keep the generated entries from adding false reports of their own:
//   1. A [unregistered] return type marks a localization text macro (a form of address, a name),
//      not a real data function. tiger treats a function that is not also a promote as
//      "must be last in the chain", so adding such a name makes tiger flag valid chain usage.
//      We skip [unregistered] entries entirely. A real data function has a registered return type.
//   2. "Global promote" and "Global function" are different tiger tables
//      (data_global_promotes.rs vs data_global_functions.rs). A global promote can sit in the
//      middle of a chain; a global function must end it. Mixing them reports false
//      "must be last in the chain" too, so they are generated into their own tables.
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const DUMP_DIR = process.env.CK3_DATA_TYPES;
const TIGER_DIR = process.env.TIGER_TABLES ?? join(import.meta.dirname, "../tiger-tables/src/ck3/include");
if (!DUMP_DIR) {
  console.error("Set CK3_DATA_TYPES to the CK3 data_types export directory.");
  process.exit(1);
}
const WRITE = process.argv.includes("--write");

// The Ck3Datatype enum is the set of game types tiger models. An official type name that is not
// in it (about 63 GUI/widget types, and a few like Rite) cannot be wrapped in Ck3(...); we fall
// back to Unknown so the entry still compiles and still clears the "unknown datafunction" report.
const CK3_TYPES = new Set(
  Array.from(
    readFileSync(join(TIGER_DIR, "datatypes.rs"), "utf8")
      .match(/pub enum Ck3Datatype \{([\s\S]*?)\n\}/)[1]
      .matchAll(/^\s+([A-Z][A-Za-z0-9]*)/gm),
  ).map((m) => m[1]),
);

const HEADER_RE = /^(?:(?<scope>[A-Za-z_][\w]*)\.)?(?<name>[A-Za-z_][\w]*)(?:\((?<args>[^)]*)\))?$/;
const DEF_RE = /^Definition type:\s*(?<kind>.+)$/;
const RET_RE = /^Return type:\s*(?<rtype>.+)$/;

// Primitive / engine return types tiger already models natively. Game types wrap in Ck3(...).
// [unregistered] and a few engine containers we cannot name become Unknown.
const NATIVE = new Set(["bool", "int", "float", "void", "CString", "CFixedPoint", "CVector2f", "CVector3f", "CVector4f"]);
const RET_MAP = {
  bool: "bool", int32: "int32", int64: "int32", uint32: "int32", float: "float", void: "void",
  CString: "CString", CUTF8String: "CString", CFixedPoint: "CFixedPoint",
  CVector2f: "CVector2f", CVector3f: "CVector3f", CVector4f: "CVector4f",
};

function parseFile(text) {
  const entries = [];
  let header = null;
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    const h = HEADER_RE.exec(line);
    if (h && !line.startsWith("Definition") && !line.startsWith("Return") && !line.startsWith("Description") && !line.startsWith("Macro replacement")) {
      header = { scope: h.groups.scope ?? null, name: h.groups.name, args: h.groups.args ?? "", kind: null, rtype: null };
      continue;
    }
    const d = DEF_RE.exec(line);
    if (d && header) { header.kind = d.groups.kind.trim(); continue; }
    const r = RET_RE.exec(line);
    if (r && header) { header.rtype = r.groups.rtype.trim(); entries.push(header); header = null; }
  }
  return entries;
}

function argCount(args) { const t = args.trim(); return t === "" ? 0 : t.split(",").length; }
function argsToken(n) { return n === 0 ? "Args::Args(&[])" : `Args::Args(&[${Array(n).fill("DType(Unknown)").join(", ")}])`; }
function rtypeToken(r) {
  if (!r || r === "[unregistered]") return "Unknown";
  if (RET_MAP[r]) return RET_MAP[r];
  if (/^[A-Z][\w]*$/.test(r) && CK3_TYPES.has(r)) return `Ck3(${r})`;
  return "Unknown";
}

// --- parse official dump ---
const files = readdirSync(DUMP_DIR).filter((f) => f.endsWith(".txt"));
const promotes = []; // {name, scope, nargs, rtype}
const functions_ = [];
const globalPromotes = []; // {name, nargs, rtype}
const globalFunctions = [];
for (const f of files) {
  for (const e of parseFile(readFileSync(join(DUMP_DIR, f), "utf8"))) {
    const rec = { name: e.name, scope: e.scope, nargs: argCount(e.args), rtype: e.rtype };
    if (e.kind === "Promote") promotes.push(rec);
    else if (e.kind === "Function") functions_.push(rec);
    else if (e.kind === "Global promote") globalPromotes.push(rec);
    else if (e.kind === "Global function") globalFunctions.push(rec);
  }
}

// --- read existing tiger tables ---
function existing(file) {
  const set = new Set();
  const text = readFileSync(join(TIGER_DIR, file), "utf8");
  for (const m of text.matchAll(/^\s*\("([^"]+)",\s*([^,]+),/gm)) {
    set.add(`${m[1]}|${m[2].trim()}`);
  }
  return set;
}
function existingNames(file) {
  const set = new Set();
  const text = readFileSync(join(TIGER_DIR, file), "utf8");
  for (const m of text.matchAll(/^\s*\("([^"]+)"/gm)) set.add(m[1]);
  return set;
}
const existP = existing("data_promotes.rs");
const existF = existing("data_functions.rs");
const existGP = existingNames("data_global_promotes.rs");
const existGF = existingNames("data_global_functions.rs");

// --- diff ---
function scopeToken(s) { return (/^[A-Z][\w]*$/.test(s) && CK3_TYPES.has(s)) ? `Ck3(${s})` : "TopScope"; }
// Dedupe: the dump can list the same name+scope twice (a Function and a Promote definition),
// where one has a registered return type and the other is [unregistered]. Keep the typed one.
function dedupe(list) {
  const map = new Map();
  for (const e of list) {
    const key = `${e.name}|${e.scope ?? ""}`;
    const prev = map.get(key);
    const typed = e.rtype && e.rtype !== "[unregistered]";
    const prevTyped = prev && prev.rtype && prev.rtype !== "[unregistered]";
    if (!prev || (typed && !prevTyped)) map.set(key, e);
  }
  return [...map.values()];
}
// Only typed entries are added. A [unregistered] entry is a text macro, not a data function.
const typed = (e) => e.rtype && e.rtype !== "[unregistered]";
const promotesU = dedupe(promotes).filter(typed);
const functionsU = dedupe(functions_).filter(typed);
const globalPromotesU = dedupe(globalPromotes).filter(typed);
const globalFunctionsU = dedupe(globalFunctions).filter(typed);

const newP = promotesU.filter((e) => !existP.has(`${e.name}|${scopeToken(e.scope)}`));
const newF = functionsU.filter((e) => !existF.has(`${e.name}|${scopeToken(e.scope)}`));
const newGP = globalPromotesU.filter((e) => !existGP.has(e.name));
const newGF = globalFunctionsU.filter((e) => !existGF.has(e.name));
const newG = [...newGP, ...newGF];

console.log("official methods: promotes=" + promotesU.length + "  functions=" + functionsU.length + "  globalPromotes=" + globalPromotesU.length + "  globalFunctions=" + globalFunctionsU.length);
console.log("NEW (tiger is missing): promotes=" + newP.length + "  functions=" + newF.length + "  globalPromotes=" + newGP.length + "  globalFunctions=" + newGF.length);

// Do the new entries cover the false-positive names we measured?
const wanted = ["GetRite", "HasClericalRegion", "And3", "IsClericalRegion", "GetTenet", "Rite", "Nor", "GetMainRite", "GetPatron"];
console.log("\ncoverage of measured false positives:");
for (const w of wanted) {
  const hit = [...newP, ...newF, ...newG].some((e) => e.name === w);
  console.log("  " + w + ": " + (hit ? "covered" : "STILL MISSING"));
}

if (WRITE) {
  const pLines = newP.sort((a, b) => a.name.localeCompare(b.name)).map((e) => `    ("${e.name}", ${scopeToken(e.scope)}, ${argsToken(e.nargs)}, ${rtypeToken(e.rtype)}),`);
  const fLines = newF.sort((a, b) => a.name.localeCompare(b.name)).map((e) => `    ("${e.name}", ${scopeToken(e.scope)}, ${argsToken(e.nargs)}, ${rtypeToken(e.rtype)}),`);
  const gpLines = newGP.sort((a, b) => a.name.localeCompare(b.name)).map((e) => `    ("${e.name}", ${argsToken(e.nargs)}, ${rtypeToken(e.rtype)}),`);
  const gfLines = newGF.sort((a, b) => a.name.localeCompare(b.name)).map((e) => `    ("${e.name}", ${argsToken(e.nargs)}, ${rtypeToken(e.rtype)}),`);
  writeFileSync(join(import.meta.dirname, "generated-promotes.rs.txt"), pLines.join("\n") + "\n");
  writeFileSync(join(import.meta.dirname, "generated-functions.rs.txt"), fLines.join("\n") + "\n");
  writeFileSync(join(import.meta.dirname, "generated-global-promotes.rs.txt"), gpLines.join("\n") + "\n");
  writeFileSync(join(import.meta.dirname, "generated-global-functions.rs.txt"), gfLines.join("\n") + "\n");
  console.log("\nwrote promotes=" + pLines.length + " functions=" + fLines.length + " globalPromotes=" + gpLines.length + " globalFunctions=" + gfLines.length);
}
