import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { semuanya } from "../scripts/shader.mjs";
import { initSync } from "../src/engine/pkg/mesin.js";

// Every pass, including ones the startup scene may never draw (wrecks, foliage, camera effects), as the compiled engine writes them.
test("all game shaders translate to GLSL ES 3.00 for WebGL 2", () => {
  initSync({ module: readFileSync(new URL("../src/engine/pkg/mesin_bg.wasm", import.meta.url)) });
  for (const hemat of [false, true]) {
    const o = semuanya(hemat);
    for (const [name, { code, textures }] of Object.entries(o)) {
      assert.match(code, /^#version 300 es/, name);
      assert.ok(textures.length <= 16, name);
      // ANGLE turns this into an instruction Direct3D does not know in a vertex shader, and the context is lost
      assert.doesNotMatch(code, /textureLod\(_group_2_binding_/, name);
    }
    for (const name of ["world.fsRoad", "mobil.fsKaca", "people.vsOrang", "dust.vsP", "dust.fsP", "post.taa", "post.comp"]) assert.ok(name in o, name);
  }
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
  // files, workers and drawn pictures are under way at the same time as the card. here they never arrive, so that only the card can end the start
  const never = () => new Promise(() => {});
  const context = new Proxy({}, { get: (o, k) => (k in o ? o[k] : k === "measureText" ? () => ({ width: 1 }) : () => {}) });
  define("fetch", never);
  define("Worker", class { postMessage() {} terminate() {} addEventListener() {} });
  define("OffscreenCanvas", class { getContext() { return context; } });
  define("LOAD", undefined);
  define("GPUERR", undefined);
  t.mock.method(console, "error", () => {});
  for (const [name, gpu, search = "", probes = 0] of cases) {
    const engine = await import(`../src/engine/pkg/mesin.js?case=${encodeURIComponent(name)}`);
    engine.initSync({ module: wasm });
    define("navigator", { gpu });
    define("location", { search, hash: "" });
    define("GPUERR", undefined);
    const canvas = { getContext: t.mock.fn(() => null), addEventListener() {} };
    const fallback = t.mock.fn(async () => { throw new Error("stop before loading assets"); });
    await engine.start(canvas, () => new Worker(), fallback, "");
    assert.equal(canvas.getContext.mock.callCount(), probes, name);
    if (probes) assert.equal(canvas.getContext.mock.calls[0].arguments[0], "webgpu");
    assert.equal(fallback.mock.callCount(), 1, name);
    assert.equal(fallback.mock.calls[0].arguments[0], canvas, name);
    assert.equal(globalThis.GPUERR, "stop before loading assets", name);
  }
  assert.equal(skipped.mock.callCount(), 0);
});
