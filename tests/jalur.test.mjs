import { test } from "node:test";
import assert from "node:assert/strict";
import { Traffic, begin } from "../src/engine/game.js";
import { Cones, Rocks } from "../src/engine/rocks.js";
import { SEAT, HUB, JOINT } from "../src/engine/build/hero.js";
import { jalur } from "../src/engine/build/jalur.js";
import { Land, SEA } from "../src/engine/build/land.js";
import * as world from "../src/engine/world.js";

begin(world.RUN);
const path = new world.Path();

test("opposing traffic keeps right of the player and roadworks close the left lane", () => {
  assert.ok(SEAT > 0);
  assert.equal(HUB[0], SEAT);
  assert.equal(JOINT.hip[0], SEAT);

  const cones = new Cones(new Rocks(path));
  for (const site of world.RUN.EVENTS.works) {
    cones.set(site);
    assert.ok(cones.list.length > 5 && cones.list.every((q) => q.u < 0));
    const traffic = new Traffic(path);
    traffic.cars = [
      { at: site.at, v: 12, dir: 1 },
      { at: site.at, v: 14, dir: -1 },
      { at: site.at + 22, v: 0, dir: 1, stand: true },
    ];
    traffic.step(1 / 120, { s: site.at - 120, time: 1, v: 20 });
    const [same, opposing, stopped] = traffic.list;
    assert.ok(same.u < 0 && opposing.u > 0 && stopped.u < 0);
    const [left, right] = cones.way(site.at, 20);
    assert.ok(stopped.u < left && left < opposing.u && right > opposing.u);
    assert.equal(cones.way(site.at + site.len + 4, 20), null);
  }
});

test("Jalur Kidul has valid near and far meshes, clear shoulders and boats in water", () => {
  const land = new Land(path, world);
  const meshes = new Map(),
    groups = new Map();
  jalur({
    path,
    land,
    own: (key, m) => meshes.set(key, m),
    near: (s, u, k, t, dz) => ({
      s,
      u,
      k,
      t,
      z: path.at(s).z + world.profile(s, u) + dz,
    }),
    set: (key, rows) => groups.set(key, rows),
  });

  for (const [key, m] of meshes) {
    assert.ok(m.n > 0 && m.v.every(Number.isFinite), key);
    assert.ok(m.i.length > 0 && m.i.length % 3 === 0, key);
    assert.ok(
      m.i.every((i) => Number.isInteger(i) && i >= 0 && i < m.n),
      key,
    );
  }
  for (const [key, rows] of groups) {
    const mesh = meshes.get(key);
    assert.ok(mesh, key);
    if (world.RUN.LOD.some(([rx]) => rx.test(key)))
      assert.ok(meshes.get(key + "1").i.length < mesh.i.length, key);
    for (const q of rows) {
      assert.ok(Number.isFinite(q.z), key);
      if (key === "perahu") {
        assert.ok(land.wide(q.x, q.y) < SEA && q.z > SEA);
        continue;
      }
      assert.ok(Math.abs(q.u) > world.RHW, key);
      // Check the entire footprint, even for the overhanging eaves.
      if (
        !/^(rumah|limas|warung|ronda|ikan|gang|pikap|motor|patok|akses|selokan)$/.test(
          key,
        )
      )
        continue;
      const yaw = q.t + path.at(q.s).h;
      for (let j = 0; j < mesh.v.length; j += 10) {
        const u =
          q.u +
          q.k * (mesh.v[j] * Math.cos(yaw) - mesh.v[j + 1] * Math.sin(yaw));
        assert.ok(Math.abs(u) > world.RHW, key + " at " + q.s);
      }
    }
  }
  assert.ok(groups.get("perahu").length > 0);
  assert.ok(groups.get("ronda").some((q) => q.s < 400));
  assert.ok(groups.get("warung").some((q) => q.s > 840));
});
