import { test } from "node:test";
import assert from "node:assert/strict";
import { Traffic, begin } from "../src/engine/game.js";
import { Cones, Rocks } from "../src/engine/rocks.js";
import { SEAT, HUB, JOINT } from "../src/engine/build/hero.js";
import { jalur } from "../src/engine/build/jalur.js";
import { Land, SEA } from "../src/engine/build/land.js";
import { soundscape } from "../src/engine/ambience.js";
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

test("JLS Tulungagung has valid near and far meshes, clear shoulders and boats in water", () => {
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
      if (key.startsWith("perahu")) {
        assert.ok(land.wide(q.x, q.y) < SEA && q.z > SEA);
        continue;
      }
      if (key === "gapura") {
        for (let j = 0; j < mesh.v.length; j += 10)
          assert.ok(mesh.v[j + 2] > 5 || Math.abs(mesh.v[j]) > world.RHW);
        continue;
      }
      assert.ok(Math.abs(q.u) > world.RHW, key);
      // Check the entire footprint, even for the overhanging eaves.
      if (
        !/^(rumah|limas|warung|ronda|ikan|gang|pikap|jukung|motor|patok|akses|selokan|tpi|arah.+)$/.test(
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
  // Keep buyers out of the parked scooters and the fish worker in the aisle.
  for (const role of ["pembeli", "nelayan"])
    for (const person of groups.get(role))
      for (const bike of groups.get("motor"))
        assert.ok(
          Math.hypot(person.s - bike.s, person.u - bike.u) > 1.25,
          role,
        );
  const [hall] = groups.get("tpi");
  const sorter = groups.get("nelayan").find((p) => Math.abs(p.s - hall.s) < 2);
  assert.ok(sorter.u - hall.u > 0.52 && sorter.u - hall.u < 1.1);
  for (const key of ["perahu", "perahuMerah", "perahuHijau"])
    assert.ok(groups.get(key).length >= 6);
  for (const key of [
    "tpi",
    "jukung",
    "nelayan",
    "pedagang",
    "pembeli",
    "cemara",
    "ilalang",
  ])
    assert.ok(groups.get(key).length, key);
  for (const [name, s] of world.RUN.STOPS)
    assert.equal(groups.get("arah" + name)[0].s, s);
  assert.ok(groups.get("ronda").some((q) => q.s < 400));
  assert.ok(groups.get("warung").some((q) => q.s > 840));
});

test("JLS Tulungagung travels west through five distinct stretches", () => {
  assert.equal(world.FINISH - world.RUN.START[0], 2400);
  assert.deepEqual(
    world.RUN.STOPS.map(([name]) => name),
    ["Dlodo", "Sine", "Brumbun", "Gemah", "Klatak"],
  );
  assert.ok(path.len > world.FINISH + 120);
  assert.ok(Math.min(...path.G) < 0 && Math.max(...path.G) > 0.15);
  assert.ok(Math.min(...path.Z) > SEA);
  for (let i = 1; i < world.RUN.STOPS.length; i++) {
    const [a, b] = world.RUN.STOPS.slice(i - 1, i + 1).map(([, s]) => s);
    assert.ok(a < b && world.RUN.MEET.some((s) => a < s && s <= b));
  }
});
test("coastal sound follows the landing, cuts, stalls and Klatak surf", () => {
  assert.equal(soundscape(459).landing, 1);
  assert.equal(soundscape(460).distance, 1);
  assert.equal(soundscape(460).side, -1);
  assert.equal(soundscape(473).side, 1);
  assert.equal(soundscape(950).landing, 0);
  assert.ok(soundscape(950).cliff > 0.95);
  assert.equal(soundscape(1155).distance, 0);
  assert.equal(soundscape(1870).stones, 0);
  assert.equal(soundscape(2410).stones, 1);
  for (let s = 0; s < path.len; s += 4) {
    const { shore, landing, stones, cliff } = soundscape(s);
    assert.ok([shore, landing, stones, cliff].every((v) => v >= 0 && v <= 1));
  }
});
