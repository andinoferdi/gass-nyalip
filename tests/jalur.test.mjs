import { test } from "node:test";
import assert from "node:assert/strict";
import { Traffic, begin } from "../src/engine/game.js";
import { Cones, Rocks } from "../src/engine/rocks.js";
import { SEAT, HUB, JOINT } from "../src/engine/build/hero.js";
import { jalur, rencana } from "../src/engine/build/jalur.js";
import { MODEL } from "../src/engine/build/model.js";
import { ARMADA } from "../src/engine/armada.js";
import { ID } from "../src/engine/build/bentuk.js";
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
  const groups = new Map();
  jalur({
    path,
    land,
    plan: rencana(path, land),
    near: (s, u, k, t, dz = 0) => ({
      s, u, k, t, z: path.at(s).z + world.profile(s, u) + dz,
    }),
    set: (key, rows) => groups.set(key, rows),
  });

  // Moving traffic uses the same library as the vehicles parked on the verge.
  const traffic = new Set(ARMADA.map((a) => a.nama).filter(Boolean));
  for (const key of new Set([...groups.keys(), ...traffic])) {
    const model = MODEL[key];
    assert.ok(model, key);
    const mesh = model.f(0);
    for (let l = 0; l <= model.lod.length; l++) {
      const m = l ? model.f(l) : mesh;
      assert.ok(m.n > 0 && m.v.length === m.n * 10 && m.v.every(Number.isFinite), key);
      assert.ok(m.i.length > 0 && m.i.length % 3 === 0, key);
      assert.ok(m.i.every((i) => Number.isInteger(i) && i >= 0 && i < m.n), key);
      if (traffic.has(key)) {
        const materials = new Set();
        for (let j = 8; j < m.v.length; j += 10)
          materials.add(Math.floor(m.v[j] + 0.002) % 100);
        for (const id of [ID.otomotif, ID.ban, ID.lensa])
          assert.ok(materials.has(id), key + " material " + id);
        if (l) assert.ok(m.i.length < mesh.i.length, key);
      }
    }
    for (const q of groups.get(key) || []) {
      assert.ok(Number.isFinite(q.z), key);
      if (/^jukung\d/.test(key)) {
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
      if (!traffic.has(key) &&
          !/^(rumah[BC]?|limas|warung|ronda|ikan|gang|jukungD|motor5|patok|akses|selokan|tpi|arah.+|ekska)$/.test(key))
        continue;
      const yaw = q.t + path.at(q.s).h;
      for (let j = 0; j < mesh.v.length; j += 10) {
        const u = q.u + q.k * (mesh.v[j] * Math.cos(yaw) - mesh.v[j + 1] * Math.sin(yaw));
        assert.ok(Math.abs(u) > world.RHW, key + " at " + q.s);
      }
    }
  }
  // Use the scooter's oriented footprint. A person can stand closer to
  // the side than to the front wheel without touching it.
  const [halfWidth, halfLength] = ARMADA.find((a) => a.nama === "motor0").half;
  for (const role of ["pembeli", "nelayan"])
    for (const person of groups.get(role))
      for (const bike of groups.get("motor5")) {
        const c = Math.cos(bike.turn), s = Math.sin(bike.turn);
        const du = person.u - bike.u, ds = person.s - bike.s;
        const x = Math.abs(du * c + ds * s) - bike.k * halfWidth;
        const y = Math.abs(ds * c - du * s) - bike.k * halfLength;
        assert.ok(Math.hypot(Math.max(0, x), Math.max(0, y)) > 0.35, role);
      }
  for (const hall of groups.get("tpi"))
    assert.ok(groups.get("nelayan").some((p) => Math.hypot(p.s - hall.s, p.u - hall.u) < 1));
  for (const key of ["jukung0", "jukung1", "jukung2", "jukung3"])
    assert.ok(groups.get(key).length >= 6);
  for (const key of ["tpi", "jukungD", "nelayan", "mbok", "pembeli", "cemara",
    "ilalang", "arahkota", "arahpantai", "tebing", "ronda", "warung"])
    assert.ok(groups.get(key).length, key);
});

test("JLS Tulungagung runs 5.2 km from Dlodo to Sine", () => {
  assert.equal(world.FINISH - world.RUN.START[0], 5200);
  assert.deepEqual(
    world.RUN.STOPS.map(([name]) => name),
    ["Dlodo", "Tebing Sine", "Kalibatur", "Sine"],
  );
  assert.ok(path.len > world.FINISH + 120);
  assert.ok(Math.min(...path.G) < -0.09 && Math.max(...path.G) > 0.09);
  assert.ok(Math.min(...path.Z) > SEA);
  for (let i = 1; i < world.RUN.STOPS.length; i++) {
    const [a, b] = world.RUN.STOPS.slice(i - 1, i + 1).map(([, s]) => s);
    assert.ok(a < b && world.RUN.MEET.some((s) => a < s && s <= b));
  }
});

test("coastal sound follows the landings, cuts, stalls and Sine surf", () => {
  const [[, dlodo], [, cliffs], [, kalibatur], [, sine]] = world.RUN.STOPS;
  assert.ok(soundscape(dlodo + 180).landing > 0);
  assert.equal(soundscape(446).distance, 0);
  assert.equal(soundscape(446).side, -1);
  assert.equal(soundscape(kalibatur).landing, 0);
  assert.ok(soundscape(3600).cliff > 0.95);
  assert.equal(soundscape(cliffs + 200).stones, 0.5);
  assert.equal(soundscape(sine).landing, 1);
  assert.equal(soundscape(sine).stones, 0);
  assert.equal(soundscape(world.FINISH).stones, 1);
  for (let s = 0; s < path.len; s += 4) {
    const { shore, landing, stones, cliff } = soundscape(s);
    assert.ok([shore, landing, stones, cliff].every((v) => v >= 0 && v <= 1));
  }
});
