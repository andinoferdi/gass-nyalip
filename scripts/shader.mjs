// Translates the engine's shaders for WebGL 2 before the page is built, into src/engine/webgl/glsl: one file for cards that draw everything, one for the cheaper way to shade (HEMAT).
// The texts come from the compiled engine itself, with this course's numbers already in them. So there is one set of lighting equations, and the page neither loads a translator nor waits for one.
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseWgsl, validate, writeGlsl } from "naga-wasm";
import { initSync, shader } from "../src/engine/pkg/mesin.js";

const PKG = new URL("../src/engine/pkg/mesin_bg.wasm", import.meta.url);
const KE = new URL("../src/engine/webgl/glsl/", import.meta.url);

/** What WebGL has to be told in another way. */
export function webglSource(code) {
  // The car and driver buffers consist solely of mat4 and vec4 arrays. Their std140 layout is identical to the original read-only storage layout.
  // GLSL needs distinct sampler uniforms for raw and comparison reads of the same depth map. Group 2 aliases group 0 with comparison sampling enabled.
  return (
    code
      .replaceAll("var<storage,read>", "var<uniform>")
      .replaceAll("texture_depth_2d", "texture_2d<f32>")
      .replace(/textureLoad\((shR|t|dep|z),/g, "loadDepth($1,")
      .replace(/textureSampleCompareLevel\((sh[RNW]),/g, "textureSampleCompareLevel($1Cmp,") +
    `
fn loadDepth(tex:texture_2d<f32>,p:vec2i,l:i32)->f32{return textureLoad(tex,p,l).x;}
@group(2) @binding(6) var shRCmp:texture_depth_2d;
@group(2) @binding(7) var shWCmp:texture_depth_2d;
@group(2) @binding(11) var shNCmp:texture_depth_2d;
`
  );
}

/** The declarations at the top of a WGSL text, by name. */
function pecah(code) {
  const src = code.replace(/\/\/[^\n]*/g, "");
  const awal = /\s*(?:@\w+(?:\([^)]*\))?\s*)*(fn|struct|const|alias|var(?:<[^>]*>)?)\s+(\w+)/y;
  const o = new Map();
  for (let i = 0; i < src.length; ) {
    awal.lastIndex = i;
    const m = awal.exec(src);
    if (!m) {
      if (!/[\s;]/.test(src[i])) throw new Error("WGSL tidak terbaca: " + src.slice(i, i + 80));
      i++;
      continue;
    }
    const berbadan = m[1] === "fn" || m[1] === "struct";
    let j = awal.lastIndex;
    for (let dalam = 0, habis = false; !habis; j++) {
      if (j >= src.length) throw new Error("WGSL terpotong: " + m[2]);
      if ("{([".includes(src[j])) dalam++;
      else if ("})]".includes(src[j])) habis = --dalam === 0 && berbadan && src[j] === "}";
      else habis = !berbadan && dalam === 0 && src[j] === ";";
    }
    o.set(m[2], src.slice(i, j));
    i = j;
  }
  return o;
}
/** Only what one entry point reaches: naga writes out every function there is, four times as much text. */
function pangkas(semua, entry) {
  const pakai = new Set();
  const antre = [entry];
  while (antre.length) {
    const n = antre.pop();
    if (pakai.has(n) || !semua.has(n)) continue;
    pakai.add(n);
    antre.push(...semua.get(n).match(/[A-Za-z_]\w*/g));
  }
  return [...semua].filter(([n]) => pakai.has(n)).map(([, t]) => t).join("");
}

/**
 * ANGLE turns textureLod of a comparison sampler into SampleCmp, which Direct3D knows in pixel shaders only: the dust, which looks at the shadow maps corner by corner, took the whole context with it.
 * texture() becomes SampleCmpLevelZero there. The maps have one level, so both ask for the same thing.
 */
function bayang(code) {
  let o = "";
  let i = 0;
  const awal = /textureLod\((_group_2_binding_\d+_[vf]s), /g;
  for (let m; (m = awal.exec(code)); ) {
    let j = awal.lastIndex;
    for (let dalam = 1; dalam; j++) dalam += code[j] === "(" ? 1 : code[j] === ")" ? -1 : 0;
    const isi = code.slice(awal.lastIndex, j - 1);
    if (!isi.endsWith(", 0.0")) throw new Error("bayangan tidak di tingkat nol: " + isi);
    o += `${code.slice(i, m.index)}texture(${m[1]}, ${isi.slice(0, -5)})`;
    i = j;
  }
  return o + code.slice(i);
}

/** Every entry point of one module that is not in lama already: its GLSL, its uniform blocks [name, group] and its textures [name, group, binding, sampler's binding]. */
export function terjemah(wgsl, lama = "") {
  const semua = pecah(webglSource(wgsl));
  const ada = pecah(lama);
  const o = {};
  for (const [entryPoint, teks] of semua) {
    const stage = /@(vertex|fragment)\b/.exec(teks)?.[1];
    if (!stage || ada.has(entryPoint)) continue;
    const mod = parseWgsl(pangkas(semua, entryPoint));
    const info = validate(mod);
    const { code, reflection } = writeGlsl(mod, info, { version: "300 es", stage, entryPoint });
    info.free();
    mod.free();
    o[entryPoint] = {
      // naga can disambiguate the local variable 'gl' into reserved gl_1 etc.
      code: bayang(code.replace(/\bgl_(\d+)\b/g, "local_gl_$1")).replace(/^ +/gm, ""),
      blocks: Object.entries(reflection.uniforms).flatMap(([n, q]) => (q ? [[n, q.group]] : [])),
      textures: Object.entries(reflection.textures).flatMap(([n, { texture: t, sampler }]) => (t ? [[n, t.group === 2 ? 0 : t.group, t.binding, sampler?.binding]] : [])),
    };
  }
  return o;
}
/** All modules of the engine: { "world.fsRoad": ... } */
export function semuanya(hemat) {
  const o = {};
  const naskah = shader(hemat);
  for (const [modul, wgsl] of Object.entries(naskah)) {
    // the driver and the cars are written on top of the world, whose own entry points are not wanted again
    const lama = modul !== "world" && wgsl.startsWith(naskah.world) ? naskah.world : "";
    for (const [n, q] of Object.entries(terjemah(wgsl, lama))) o[`${modul}.${n}`] = q;
  }
  return o;
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const cap = new URL("cap.txt", KE);
  const h = createHash("sha256");
  for (const f of [PKG, import.meta.url, new URL("../package-lock.json", import.meta.url)]) h.update(readFileSync(fileURLToPath(f)));
  const kini = h.digest("hex");
  if (!existsSync(cap) || readFileSync(cap, "utf8") !== kini) {
    console.log("Menerjemahkan shader untuk WebGL…");
    initSync({ module: readFileSync(PKG) });
    mkdirSync(KE, { recursive: true });
    for (const [nama, hemat] of [["penuh", false], ["hemat", true]]) writeFileSync(new URL(nama + ".json", KE), JSON.stringify(semuanya(hemat)));
    writeFileSync(cap, kini);
  }
}
