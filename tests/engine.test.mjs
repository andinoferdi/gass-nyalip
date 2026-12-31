// What reaches the player: the compiled engine and the files it loads.
// The rules of the ride itself are tested in Rust, next to the engine (engine/src/tes).
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { horn, reactions } from "../src/engine/reactions.mjs";
import { initSync, kerja } from "../src/engine/pkg/mesin.js";

const root = new URL("../", import.meta.url);

test("the compiled engine belongs to the Rust sources next to it", () => {
  const { status, stderr } = spawnSync(
    process.execPath,
    [fileURLToPath(new URL("scripts/engine.mjs", root)), "--check"],
    { encoding: "utf8" },
  );
  assert.equal(status, 0, stderr);
});

test("the compiled engine builds the whole world, as the workers of the page do", () => {
  initSync({ module: readFileSync(new URL("src/engine/pkg/mesin_bg.wasm", root)) });
  const sky = readFileSync(new URL("public/drive/sky.bin", root));
  const real = globalThis.postMessage;
  const build = (job, part = 0) => {
    const steps = [];
    let made;
    globalThis.postMessage = ({ say, hasil }, give) => {
      if (say) return void steps.push(say);
      assert.deepEqual(give, hasil.flat().map((b) => b.buffer), "the stores move, they are not copied");
      made = hasil;
    };
    try {
      kerja(job, job === "world" || job === "mirrors" ? sky : undefined, part);
    } finally {
      globalThis.postMessage = real;
    }
    assert.ok(made[0][0].length > 0, `${job}: no table`);
    return { steps, sizes: made.slice(1).map((l) => l.reduce((n, b) => n + b.length, 0)) };
  };
  const world = build("world");
  assert.deepEqual(world.sizes, [137941864, 5703560]);
  assert.ok(world.steps.length > 5, "the loading line has something to say");
  assert.deepEqual(build("mirrors").sizes, [13762560]);
  for (const [part, size] of [18919408, 21485952, 20930568, 29171000].entries()) assert.deepEqual(build("models", part).sizes, [size], `models ${part}`);
});

test("the only model files are those of our own cars and drivers, and every asset is on the source list", () => {
  const dir = new URL("public/drive/", root);
  const files = readdirSync(dir).filter((f) => f !== "credits.json");
  const { assets } = JSON.parse(
    readFileSync(new URL("credits.json", dir), "utf8"),
  );
  assert.deepEqual(
    files.filter((f) => /\.(glb|gltf|fbx|obj|mesh|blend|bin)$/i.test(f)),
    ["mobil.bin", "orang.bin", "sky.bin"],
  );
  const clips = readdirSync(new URL("public/soundboard/", root)).map((f) => `../soundboard/${f}`);
  assert.deepEqual(assets.map((a) => a.file).sort(), [...files, ...clips].sort());
  for (const a of assets) {
    assert.equal(statSync(new URL(a.file, dir)).size, a.bytes, a.file);
    assert.ok(a.license ? a.source && a.credit : a.unresolved, a.file);
  }
});

test("seven soundboard choices and a separate horn match their local recordings", () => {
  const { assets } = JSON.parse(readFileSync(new URL("public/drive/credits.json", root), "utf8"));
  const files = assets.filter((a) => a.use === "driver reaction").map((a) => a.file);
  assert.deepEqual(reactions.map(({ id }) => id), ["minggir", "ngakak", "gak-respect", "nyocot", "pujian", "takutnye", "hihuu"]);
  assert.deepEqual(reactions.map(({ id }) => `../soundboard/${id}.mp3`).sort(), files.sort());
  assert.equal(horn.id, "klakson");
  assert.deepEqual(assets.filter((a) => a.use === "player horn").map((a) => a.file), [`${horn.id}.mp3`]);
  for (const item of [...reactions, horn]) {
    assert.ok(item.label && item.text && item.ms > 0);
    assert.equal(item.label.toLowerCase().replaceAll(" ", "-"), item.id);
  }
});

// Tile-based motion blur (McGuire 2012, Guertin 2014): a pixel only hears of a fast neighbour within the tiles
// it looks at. A streak that reaches further is cut off there, and the cut shows as a hard-edged box.
test("no motion streak reaches further than the tiles a pixel looks at", () => {
  const wgsl = readFileSync(new URL("engine/src/shader/post.wgsl", root), "utf8");
  const num = (re) => Number(re.exec(wgsl)?.[1]);
  const tile = num(/const TILE=(\d+);/);
  const ring = num(/const RING=(\d+);/);
  assert.ok(tile > 0 && ring > 0, "TILE and RING are declared");
  assert.match(wgsl, /const STREAK=f32\(2\*RING\*TILE\);/, "a streak spreads half its length to each side");
  assert.equal(wgsl.match(/min\(1\.,STREAK\/(pl|max\(ol,1\.\)|max\(own,1\.\))\)/g)?.length, 4, "every streak is cut to it");
  assert.doesNotMatch(wgsl, /min\(1\.,\d+\.\/|min\(pl,\d+\.\)/, "no other limit is left");
});
