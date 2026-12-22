import { test } from "node:test";
import assert from "node:assert/strict";
import { advance, createRace } from "../src/game/race.mjs";

const dt = 1 / 120;
function drive(g, seconds, input = {}) {
  for (let i = 0; i < Math.round(seconds * 120); i++) advance(g, input, dt);
  return g;
}

test("gravity, throttle, steering and braking act on a moving car", () => {
  const coast = drive(createRace(), 1);
  const fast = drive(createRace(), 1, { throttle: true });
  assert.ok(coast.s > 16 && fast.s > coast.s && fast.speed > 20);
  assert.ok(drive(createRace(), .5, { steer: 1 }).x > coast.x + .4);
  assert.ok(drive(createRace(), .5, { steer: -1 }).x < coast.x - .4);
  assert.ok(drive(createRace(), 1, { brake: true }).speed < 10);
});

test("short slide continues for 0.4 s, then releases, and cannot start below 7 m/s", () => {
  const g = drive(createRace(), .1, { slide: true, steer: 1 });
  drive(g, .21);
  assert.equal(g.slideSide, 1);
  drive(g, .12);
  assert.equal(g.slideSide, 0);
  g.speed = 4;
  drive(g, .05, { slide: true });
  assert.equal(g.slideSide, 0);
});

test("opposing traffic and leaving either shoulder end the run, reset is clean", () => {
  for (const x of [-3.98, 3.98]) {
    const g = createRace();
    g.x = x;
    assert.equal(drive(g, .1).status, "crashed");
  }
  const g = createRace();
  g.cars = [{ s: 5, x: g.x, speed: -22 }];
  assert.equal(drive(g, .1).status, "crashed");
  assert.ok(g.cars[0].speed > -22);
  assert.deepEqual(createRace(), createRace());
});

test("each pass counts once and quick successive passes earn a multiplier", () => {
  const g = createRace();
  g.cars = [5, 13].map(s => ({ s, x: -1.1, speed: 5 }));
  drive(g, .8);
  const first = g.score;
  assert.ok(first > 0);
  drive(g, 1);
  assert.equal(g.combo, 2);
  assert.ok(g.score > first * 2);
  assert.equal(g.passes, 2);
  drive(g, 5);
  assert.equal(g.combo, 0);
  assert.equal(g.passes, 2);
});

test("finish freezes time, score, and position", () => {
  const g = createRace();
  g.s = 2399;
  drive(g, .1);
  assert.equal(g.status, "finished");
  const end = structuredClone(g);
  drive(g, 1, { throttle: true });
  assert.deepEqual(g, end);
});
