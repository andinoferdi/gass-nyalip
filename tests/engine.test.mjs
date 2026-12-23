import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import * as world from "../src/engine/world.js";
import * as game from "../src/engine/game.js";
import coast from "../src/engine/run-coast.js";
import { wagon } from "../src/engine/car.js";
import { See, Sheet } from "../src/engine/see.js";
import { hero } from "../src/engine/build/hero.js";

if (world.RUN?.name !== coast.name) world.use(coast);
game.begin?.(world.RUN);
const root = new URL("../", import.meta.url);

test("the car moves exactly as the rider in d under the same inputs", (t) => {
  // The recorded trajectories depend on road curvature and gravity. Replay
  // them on the measured reference profile, then restore the live course.
  const ref = JSON.parse(
    readFileSync(new URL("tests/fixtures/reference-road.json", root), "utf8"),
  );
  const reset = (run) => {
    world.use(run);
    game.begin(run);
  };
  t.after(() => reset(coast));
  reset({
    ...coast, ...ref,
    // The measured run started sliding and was powered by gravity alone.
    ENTRY: undefined, DRIVE: undefined,
    make: () => ({ ...ref, profile: world.profile }),
  });
  const { rides } = JSON.parse(
    readFileSync(new URL("tests/fixtures/ride-of-d.json", root), "utf8"),
  );
  let compared = 0;
  for (const [n, ride] of rides.entries()) {
    const g = new game.Ride(new world.Path(), true);
    g.traffic = { list: [], step() {}, clear() {}, view: () => [] };
    g.camera = () => {};
    let input;
    for (let i = 0; !g.done && !g.crash && i < 120 * 60; i++) {
      if (i % 12 === 0) input = ride.inputs[i / 12];
      g.step(1 / 120, { steer: input[0], slide: !!input[1], tuck: !!input[2] });
      const want = i % 60 === 59 && ride.states[(i - 59) / 60];
      if (!want) continue;
      [g.s, g.u, g.v, g.vu].forEach((v, k) =>
        assert.ok(
          Math.abs(v - want[k]) < 1e-6,
          `ride ${n}, step ${i}, value ${k}: ${v} instead of ${want[k]}`,
        ),
      );
      compared++;
    }
    assert.equal(!!g.done, ride.done);
    assert.equal(!!g.crash, ride.crash);
  }
  assert.ok(compared > 100, `only ${compared} states compared`);
});

test("a race with traffic and a rival can be driven to the finish", () => {
  for (const number of [1, 2, 3]) {
    const g = new game.Ride();
    g.ride = number;
    if (number === 1) g.goal = game.goalFor();
    g.reset();
    if (number === 1) g.ease();
    for (let i = 0; i < 120 * 200 && !g.done && !g.crash; i++)
      g.step(1 / 120, game.autopilot(g));
    assert.ok(g.done, `race ${number} stopped at ${g.s.toFixed(0)} m`);
    if (number === 1) {
      assert.ok(g.mate.r.done?.t < g.done.t, "Supri should beat a clean autopilot lap");
      assert.ok(game.goalFor(g.done.t) < g.done.t, "challenge the recorded time");
    }
    assert.ok(g.done.t > 85, "expect a longer race");
    assert.ok(game.timeWorth(g.done.t) > 0, "the time bonus still applies");
    // after the line both roll on for a while: never through each other
    for (let i = 0; i < 120 * 15; i++) {
      g.step(1 / 120, game.autopilot(g));
      const other = g.mate.r;
      const along = Math.abs(other.s - g.s);
      const across = Math.abs(other.u - g.u);
      assert.ok(
        along > 3.9 || across > 1.5,
        `race ${number}: ${along.toFixed(1)} m along, ${across.toFixed(1)} m across`,
      );
    }
  }
});

test("a rockfall leaves the opposite lane clear from the first bounce to rest", () => {
  const g = new game.Ride();
  for (const side of [-1, 1]) {
    g.rockRoll = side < 0 ? 0.1 : 0.9;
    g.reset();
    const { rocks, now, mate } = g;
    const { at, n } = now.site;
    const safe = side < 0 ? [0, world.RHW] : [-world.RHW, 0];
    assert.equal(now.kind, "rocks");
    assert.equal(now.site.u, side);
    assert.equal(mate.r.rocks, rocks);
    assert.deepEqual(rocks.way(at - 60, 25), safe);
    assert.ok(now.cars.every((c) => Math.abs(c.at - at) >= 145));
    for (let i = 0; i < 600; i++) {
      rocks.step(1 / 120, { s: at - 60, v: 25 });
      assert.equal(rocks.list.length, n);
      for (const q of rocks.list) {
        assert.ok(side * q.u > q.r, "a rock crossed the centre line");
        assert.equal(rocks.touch({ s: q.s, u: -side * world.RHW / 2 }), null);
      }
    }
    assert.ok(rocks.list.every((q) => q.lie));
    const boulder = rocks.list.find((q) => q.r >= 0.5);
    assert.ok(Math.abs(boulder.u) < world.RHW);
    assert.ok(rocks.touch(boulder), "the blocked lane remains hazardous");
    assert.deepEqual(rocks.way(at, 25), safe);
    assert.equal(rocks.way(at + 15, 25), null);
  }
});

test("the chase camera keeps the boulder above the roof on both approaches", () => {
  const g = new game.Ride();
  for (const roll of [0.1, 0.9]) {
    g.rockRoll = roll;
    const at = coast.EVENTS.rocks[0].at;
    g.reset(at - 110, 25, -1.4);
    for (let i = 0; i < 600 && g.s < at - 13 && !g.crash; i++)
      g.step(1 / 120, game.autopilot(g));
    assert.ok(!g.crash && g.s >= at - 13);
    const { c, r, loose } = g.view();
    const height = (p) => {
      const d = world.sub(p, c.c);
      return world.dot(d, c.U) / world.dot(d, c.F);
    };
    const rock = loose.find((q) => q.r > 0.5);
    const roof = world.add(world.add(r.P, world.mul(r.up, 1.47)), world.mul(r.f, -1.46));
    assert.ok(height(rock.P) > height(roof) + 0.04);
    assert.ok(height(rock.P) < Math.tan(c.fov * Math.PI / 360) * 9 / 16);
  }
});

test("slow starts never materialize traffic beside the player", () => {
  const traffic = new game.Traffic(new world.Path());
  traffic.cars = [750, 786].map((at) => ({ at, v: 14, dir: 1 }));
  traffic.step(1 / 120, { s: 100, time: 5, v: 10 });
  const [first, second] = traffic.list;
  assert.ok(first.s >= 320);
  assert.ok(second.s - first.s > first.l + second.l);
});

test("distant road strips share seam vertices and include the final partial row", () => {
  const rows = 63, cols = 19;
  const v = new Float32Array(rows * cols * 12);
  for (let i = 0; i < rows * cols; i++) {
    v[i * 12] = i % cols;
    v[i * 12 + 1] = Math.floor(i / cols);
  }
  for (const flip of [false, true]) {
    const full = new Sheet({ rows, cols, flip }, v);
    const far = new Sheet({ rows, cols, flip }, v, 6);
    const collect = (sheet, start, end) => {
      const used = new Set();
      const triangles = sheet.draw({
        drawIndexed(count, instances, first) {
          for (const i of sheet.index.subarray(first, first + count)) used.add(i);
        },
      }, { ball: () => true }, start, end);
      assert.equal(triangles, (end - start) * (cols - 1) * 2);
      return used;
    };
    const near = collect(full, 0, 48), beyond = collect(far, 8, far.rows);
    for (let x = 0; x < cols; x++) {
      assert.ok(near.has(48 * cols + x) && beyond.has(48 * cols + x));
      assert.ok(beyond.has((rows - 1) * cols + x));
    }
    assert.equal(beyond.size, 4 * cols);
  }
  const see = new See({ createBuffer() {} }, { VERTEX: 1, COPY_DST: 2 });
  see.camera({ c: [0, 0, 0], R: [1, 0, 0], U: [0, 0, 1], F: [0, 1, 0] }, 1, 1, 1080);
  assert.ok(see.ball(104, 100, 0, 0.1));
  assert.ok(!see.ball(124, 100, 0, 0.1));
});

test("the car is built by code, and every corner of it is sound", () => {
  const { H, HB } = hero();
  assert.equal(H.lods.length, 2);
  for (const { body } of H.lods) {
    // 12 words a corner: place, direction, four values for the shader, and the parts it hangs on
    const v = new Float32Array(HB, body.off, body.n * 12);
    const index = new Uint32Array(HB, body.ioff, body.ni);
    let roof = 0;
    for (let i = 0; i < v.length; i += 12)
      if (v[i + 6] === 0) roof = Math.max(roof, v[i + 2]);
    assert.ok(roof > 1.4 && roof < 1.55, "closed hatch roof");
    for (let i = 0; i < body.n; i++) {
      const [x, y, z, nx, ny, nz] = v.subarray(i * 12, i * 12 + 6);
      const length = Math.hypot(nx, ny, nz);
      if (!(Math.hypot(x, y, z) < 3 && length > 0.5 && length < 1.5))
        assert.fail(`corner ${i}: ${[x, y, z, nx, ny, nz]}`);
    }
    assert.ok(index.every((k) => k < body.n));
  }
  assert.ok(H.lods[0].body.ni > 3 * H.lods[1].body.ni);
});

test("traffic includes both a full-height MPV and a cargo bed", () => {
  for (const pickup of [true, false]) {
    const { v, i } = wagon(pickup);
    assert.ok(v.every(Number.isFinite) && i.every((n) => 10 * n < v.length));
    let rear = 0,
      cab = 0;
    for (let n = 0; n < v.length; n += 10) {
      if (v[n + 1] < -0.75) rear = Math.max(rear, v[n + 2]);
      if (Math.abs(v[n + 1]) < 0.31) cab = Math.max(cab, v[n + 2]);
    }
    assert.ok(cab > 1.6 && (pickup ? rear < 1.54 : rear > 1.6));
  }
});

test("no model files are shipped and every asset is on the source list", () => {
  const dir = new URL("public/drive/", root);
  const files = readdirSync(dir).filter((f) => f !== "credits.json");
  const { assets } = JSON.parse(
    readFileSync(new URL("credits.json", dir), "utf8"),
  );
  assert.deepEqual(
    files.filter((f) => /\.(glb|gltf|fbx|obj|mesh|blend|bin)$/i.test(f)),
    ["sky.bin"],
  );
  assert.deepEqual(assets.map((a) => a.file).sort(), files.sort());
  for (const a of assets) {
    assert.equal(statSync(new URL(a.file, dir)).size, a.bytes, a.file);
    assert.ok(a.license ? a.source && a.credit : a.unresolved, a.file);
  }
});
