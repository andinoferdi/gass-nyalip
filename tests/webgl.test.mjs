import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { parseWgsl, validate, writeGlsl } from "naga-wasm";
import { webglSource } from "../src/engine/webgl/source.mjs";

const shader = name =>
  readFileSync(new URL(`../engine/src/shader/${name}.wgsl`, import.meta.url), "utf8");

// Match the module boundaries in Perender::new. Cover every pass, including
// ones the startup scene may never draw (wrecks, foliage, camera effects).
test("all game shaders translate to GLSL ES 3.00 for WebGL 2", () => {
  const common = shader("common");
  const world = common + shader("world");
  const post = common.slice(0, common.indexOf("@group(0)")) + shader("post")
    + common.slice(common.indexOf("fn ign"), common.indexOf("fn noiseT"));
  const seen = new Set();
  for (const [prefix, code] of [[common, shader("world")], [world, shader("mobil")],
    [world, shader("orang")], [common, shader("fx")], ["", post]]) {
    const mod = parseWgsl(webglSource(prefix + code));
    const info = validate(mod);
    try {
      for (const [, stage, entryPoint] of code.matchAll(/@(vertex|fragment)\s+fn\s+(\w+)/g)) {
        const result = writeGlsl(mod, info, { version: "300 es", stage, entryPoint });
        assert.match(result.code, /^#version 300 es/);
        assert.ok(Object.values(result.reflection.textures).length <= 16, entryPoint);
        seen.add(entryPoint);
      }
    } finally {
      info.free();
      mod.free();
    }
  }
  for (const name of ["fsRoad", "fsKaca", "vsOrang", "fsP", "taa", "comp"]) assert.ok(seen.has(name), name);
});

test("the compiled engine falls back before claiming the canvas", async (t) => {
  const wasm = new WebAssembly.Module(readFileSync(new URL("../src/engine/pkg/mesin_bg.wasm", import.meta.url)));
  const rejected = async () => { throw new Error("unavailable"); };
  const skipped = t.mock.fn(rejected);
  // start() is a singleton, so each simulated browser gets its own Wasm instance.
  const cases = [
    ["missing WebGPU", undefined],
    ["missing adapter", { requestAdapter: async () => null }],
    ["adapter rejected", { requestAdapter: rejected }],
    ["device rejected", { requestAdapter: async () => ({ requestDevice: rejected }) }],
    ["missing canvas context", { requestAdapter: async () => ({ requestDevice: async () => ({}) }) }, "", 1],
    ["forced WebGL", { requestAdapter: skipped }, "?renderer=webgl"],
  ];
  const originals = new Map();
  const define = (k, value) => {
    if (!originals.has(k)) originals.set(k, Object.getOwnPropertyDescriptor(globalThis, k));
    Object.defineProperty(globalThis, k, { configurable: true, writable: true, value });
  };
  t.after(() => {
    for (const [k, d] of originals) {
      if (d) Object.defineProperty(globalThis, k, d);
      else delete globalThis[k];
    }
  });
  define("Window", Object);
  define("window", globalThis);
  define("matchMedia", () => null);
  define("addEventListener", () => {});
  define("document", { getElementById: () => null });
  define("LOAD", undefined);
  define("GPUERR", undefined);
  t.mock.method(console, "error", () => {});
  for (const [name, gpu, search = "", probes = 0] of cases) {
    const engine = await import(`../src/engine/pkg/mesin.js?case=${encodeURIComponent(name)}`);
    engine.initSync({ module: wasm });
    define("navigator", { gpu });
    define("location", { search, hash: "" });
    define("GPUERR", undefined);
    const canvas = { getContext: t.mock.fn(() => null) };
    const fallback = t.mock.fn(async () => { throw new Error("stop before loading assets"); });
    await engine.start(canvas, () => {}, fallback);
    assert.equal(canvas.getContext.mock.callCount(), probes, name);
    if (probes) assert.equal(canvas.getContext.mock.calls[0].arguments[0], "webgpu");
    assert.equal(fallback.mock.callCount(), 1, name);
    assert.equal(fallback.mock.calls[0].arguments[0], canvas, name);
    assert.equal(globalThis.GPUERR, "stop before loading assets", name);
  }
  assert.equal(skipped.mock.callCount(), 0);
});
