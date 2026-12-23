// Keeps src/engine/pkg (the compiled engine) in step with engine/ (its Rust sources).
//
// The compiled files are part of the repository, so a machine without Rust, Vercel's build machines among them, only checks that they belong to the sources.
// Where Rust is installed, changed sources are compiled first. Runs before `next dev` and `next build`.
// --force compiles in any case, --check only looks.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const ENGINE = join(ROOT, "engine");
const PKG = join(ROOT, "src", "engine", "pkg");
/** Part of the sources, but not of what is compiled for the page. */
const TESTS = join(ENGINE, "src", "tes");
const STAMP = join(PKG, "stamp.txt");
const TARGET = "wasm32-unknown-unknown";
const WASM = join(ENGINE, "target", TARGET, "release", "gass_nyalip_engine.wasm");

const files = (dir) =>
  readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? files(join(dir, e.name)) : [join(dir, e.name)],
  );
/** One number for all sources, the same whether Git wrote them with CRLF or LF. */
function sources() {
  const h = createHash("sha256");
  const list = [
    ...["Cargo.toml", "Cargo.lock", ".cargo/config.toml"].map((f) => join(ENGINE, f)),
    ...files(join(ENGINE, "src")).filter((f) => !f.startsWith(TESTS)),
  ].map((f) => [relative(ENGINE, f).replaceAll("\\", "/"), f]);
  for (const [name, f] of list.sort((a, b) => (a[0] < b[0] ? -1 : 1)))
    h.update(name + "\0" + readFileSync(f, "utf8").replaceAll("\r\n", "\n") + "\0");
  return h.digest("hex");
}
const compiled = () =>
  createHash("sha256").update(readFileSync(join(PKG, "mesin_bg.wasm"))).digest("hex");
const run = (cmd, args, opt = {}) => spawnSync(cmd, args, { cwd: ENGINE, encoding: "utf8", ...opt });
const fail = (text) => {
  console.error(`\n${text}\n`);
  process.exit(1);
};

const want = sources();
if (!process.argv.includes("--force") && existsSync(STAMP) && existsSync(join(PKG, "mesin_bg.wasm"))) {
  const [src, wasm] = readFileSync(STAMP, "utf8").trim().split(/\s+/);
  if (src === want && wasm === compiled()) process.exit(0);
}

if (process.argv.includes("--check"))
  fail(`src/engine/pkg tidak cocok dengan sumber Rust di engine/. Jalankan "npm run engine", lalu commit src/engine/pkg.`);

const need = /name = "wasm-bindgen"\r?\nversion = "([^"]+)"/.exec(readFileSync(join(ENGINE, "Cargo.lock"), "utf8"))[1];
const steps = `  rustup target add ${TARGET}\n  cargo install wasm-bindgen-cli --version ${need} --locked`;
if (run("cargo", ["--version"]).status !== 0)
  fail(
    `Hasil kompilasi di src/engine/pkg tidak cocok dengan sumber Rust di engine/, dan Rust tidak terpasang di sini.\nJalankan "npm run engine" di komputer yang memiliki Rust, lalu commit src/engine/pkg.`,
  );
const has = run("wasm-bindgen", ["--version"]);
if (has.status !== 0 || has.stdout.trim().split(" ")[1] !== need)
  fail(`Engine perlu dikompilasi ulang, tetapi wasm-bindgen ${need} tidak ditemukan. Pasang dengan:\n${steps}`);

console.log("Mengompilasi engine Rust ke WebAssembly…");
if (run("cargo", ["build", "--release", "--lib", "--target", TARGET, "--locked"], { stdio: "inherit" }).status !== 0)
  fail(`Kompilasi engine gagal. Jika target ${TARGET} belum ada:\n${steps}`);
const bind = ["--target", "web", "--omit-default-module-path", "--out-name", "mesin", "--out-dir", PKG, WASM];
if (run("wasm-bindgen", bind, { stdio: "inherit" }).status !== 0) fail("wasm-bindgen gagal.");
writeFileSync(STAMP, `${want}\n${compiled()}\n`);
console.log("Engine siap di src/engine/pkg.");
