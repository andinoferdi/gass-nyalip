import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Crash, prepareCrash, type CrashData } from '../src/sim/crash.ts';

const step = 1 / 120;
const frontal: CrashData = { speed: 30, lateral: 1, grade: 0, side: 1, kind: 'traffic', otherSpeed: -12, seed: 42 };

function advance(crash: Crash, count: number) {
  for (let i = 0; i < count; i++) crash.step(step);
}

test('at contact, the car starts at ground level with right-seat occupant pose', async () => {
  await prepareCrash();
  const crash = new Crash(frontal);
  assert.deepEqual(crash.pos, [0, 0, 0]);
  assert.deepEqual(crash.rot, [0, 0, 0, 1]);
  assert.deepEqual(crash.joints.hip, [0.38, 0.62, 0.05]);
  assert.deepEqual(crash.joints.head, [0.38, 1.28, -0.08]);
  for (const name of ['neck', 'leftElbow', 'rightElbow', 'leftHand', 'rightHand', 'leftKnee', 'rightKnee']) {
    assert.equal(crash.joints[name].length, 3);
  }
  assert.equal(crash.settled, false);
  crash.dispose();
});

test('violent contact launches the car and creates a later ground impact without crossing the ground', () => {
  const crash = new Crash(frontal);
  crash.step(step);
  assert.ok(crash.impact > 0.6, 'a head-on crash must report a strong initial impact');
  let airborne = false;
  let secondaryImpact = false;
  for (let i = 0; i < 360; i++) {
    crash.step(step);
    const [x, y, z, w] = crash.rot;
    const up = [2 * (x * y - z * w), 1 - 2 * (x * x + z * z), 2 * (y * z + x * w)];
    const right = [1 - 2 * (y * y + z * z), 2 * (x * y + z * w), 2 * (x * z - y * w)];
    const back = [2 * (x * z + y * w), 2 * (y * z - x * w), 1 - 2 * (x * x + y * y)];
    const minimumY = crash.pos[1] + Math.min(0, 1.6 * up[1]) - 0.9 * Math.abs(right[1]) - 1.95 * Math.abs(back[1]);
    assert.ok(minimumY >= -0.025, `body penetrated the ground by ${-minimumY} m`);
    assert.ok(Math.abs(Math.hypot(x, y, z, w) - 1) < 1e-6);
    if (minimumY > 0.2) airborne = true;
    if (airborne && minimumY < 0.025 && crash.impact > 0.08) secondaryImpact = true;
  }
  assert.ok(airborne, 'high-speed impact lifts the entire vehicle');
  assert.ok(secondaryImpact, 'landing makes a second distinct impact');
});

test('edge falls carry motion toward the selected side', () => {
  const right = new Crash({ ...frontal, kind: 'edge', side: 1, lateral: 0 });
  const left = new Crash({ ...frontal, kind: 'edge', side: -1, lateral: 0 });
  advance(right, 36);
  advance(left, 36);
  assert.ok(right.pos[0] > 0.7);
  assert.ok(left.pos[0] < -0.7);
  assert.ok(right.rot[2] < -0.25);
  assert.ok(left.rot[2] > 0.25);
});

test('vehicle closing speed determines how strongly the first collision hits', () => {
  const frontalImpact = new Crash(frontal);
  const rearImpact = new Crash({ ...frontal, otherSpeed: 24 });
  advance(frontalImpact, 1);
  advance(rearImpact, 1);
  assert.ok(frontalImpact.impact > 0.6);
  assert.ok(rearImpact.impact < 0.3);
});

test('fast crashes settle in camera range and stay stationary', () => {
  for (const kind of ['traffic', 'edge', 'rock'] as const) {
    const crash = new Crash({ ...frontal, kind, speed: 55, grade: 0.24, lateral: 7 });
    for (let i = 0; i < 540; i++) {
      crash.step(step);
      assert.ok(Math.hypot(...crash.pos) <= 45, `${kind} moved outside camera range`);
    }
    assert.ok(crash.settled, `${kind} still moving after 4.5 s`);
    const pos = [...crash.pos];
    const rot = [...crash.rot];
    advance(crash, 120);
    assert.deepEqual(crash.pos, pos);
    assert.deepEqual(crash.rot, rot);
    assert.equal(crash.impact, 0);
  }
});

test('the belted driver flexes forward on a frontal hit and the motion damps inside the cabin', () => {
  const crash = new Crash(frontal);
  let largestHeadTravel = 0;
  let largestHipTravel = 0;
  let largestHandTravel = 0;
  for (let i = 0; i < 540; i++) {
    crash.step(step);
    largestHeadTravel = Math.max(largestHeadTravel, -0.08 - crash.joints.head[2]);
    largestHipTravel = Math.max(largestHipTravel, Math.hypot(crash.joints.hip[0] - 0.38, crash.joints.hip[1] - 0.62, crash.joints.hip[2] - 0.05));
    largestHandTravel = Math.max(largestHandTravel, Math.abs(crash.joints.leftHand[2] + 0.39));
    for (const joint of Object.values(crash.joints)) {
      assert.ok(joint[0] >= -0.75 && joint[0] <= 0.75);
      assert.ok(joint[1] >= 0.35 && joint[1] <= 1.43);
      assert.ok(joint[2] >= -0.68 && joint[2] <= 0.45);
    }
    assert.ok(Math.hypot(...crash.joints.head.map((value, axis) => value - crash.joints.neck[axis])) < 0.23);
  }
  assert.ok(largestHeadTravel > 0.07, 'the head flexes toward the windshield');
  assert.ok(largestHandTravel > 0.04, 'the hands react to acceleration');
  assert.ok(largestHipTravel < 0.09, 'the belt restrains pelvis travel');
  assert.ok(Math.abs(crash.joints.head[2] + 0.08) < largestHeadTravel / 3, 'head motion has damped');
});

test('identical seeds and step sequences reproduce every visible crash state', () => {
  const first = new Crash({ ...frontal, kind: 'rock', grade: 0.13 });
  const second = new Crash({ ...frontal, kind: 'rock', grade: 0.13 });
  const alternate = new Crash({ ...frontal, kind: 'rock', grade: 0.13, seed: 43 });
  for (let i = 0; i < 540; i++) {
    first.step(step);
    second.step(step);
    alternate.step(step);
    assert.deepEqual(first.pos, second.pos);
    assert.deepEqual(first.rot, second.rot);
    assert.deepEqual(first.joints, second.joints);
    assert.equal(first.impact, second.impact);
    assert.equal(first.settled, second.settled);
  }
  assert.ok(Math.hypot(...first.rot.map((value, axis) => value - alternate.rot[axis])) > 0.01);
});
