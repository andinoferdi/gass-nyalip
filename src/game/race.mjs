// Metres, seconds, and signed lateral offsets from the road centreline.
export const finish = 2400;
export const step = 1 / 120;
export const limit = 3.95;
export const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
export const mix = (a, b, t) => a + (b - a) * t;
const { sin, cos, abs, sign, exp } = Math;
const smooth = t => (t = clamp(t, 0, 1), t * t * (3 - 2 * t));
const follow = (a, b, rate, dt) => mix(a, b, 1 - exp(-rate * dt));

export function road(s) {
  const a = s / 81, b = s / 32, c = s / 160;
  const dx = .39 * sin(a) - .12 * sin(b) + .41 * sin(c);
  const ddx = .39 / 81 * cos(a) - .12 / 32 * cos(b) + .41 / 160 * cos(c);
  const scale = Math.hypot(1, dx);
  return {
    x: 31.59 * (1 - cos(a)) - 3.84 * (1 - cos(b)) + 65.6 * (1 - cos(c)),
    y: -.074 * s + 1.8 * sin(s / 54) - 1.45 * sin(s / 97),
    grade: .074 - 1.8 / 54 * cos(s / 54) + 1.45 / 97 * cos(s / 97),
    yaw: Math.atan(dx), scale, k: ddx / (scale ** 3)
  };
}

function traffic() {
  const cars = [{ s: 13, x: -1.35, speed: 19, rival: true }];
  for (const [s, speed] of [[45, 12], [130, 14], [188, 13], [338, 11], [498, 15],
    [662, 12], [746, 12], [922, 9], [1160, 13], [1330, 10], [1490, 11], [1740, 7]]) {
    cars.push({ s, speed, x: 1.95 });
  }
  for (let s = 286; s < 5300; s += 269 + 110 * cos(s))
    cars.push({ s, speed: -16 + 3 * sin(s), x: -2.05 });
  return cars;
}

export function createRace() {
  return {
    s: 0, x: 1.85, speed: 17, lateral: 0, time: 0, score: 0, status: "racing",
    steer: 0, throttle: 0, slideSide: 0, slide: 0, slideTime: 0, pressed: false,
    flick: 0, slip: 0, load: 0, yaw: 0, roll: 0, pitch: 0, cars: traffic(),
    passes: 0, combo: 0, lastPass: -5, bonus: 0, crashTime: 0, spin: 0
  };
}

export function advance(g, input, dt = step) {
  if (g.status === "finished") return;
  if (g.status === "crashed") {
    if (g.crashTime >= 2) return;
    g.crashTime += dt;
    g.speed *= exp(-2.7 * dt);
    g.s += g.speed * dt;
    g.x = clamp(g.x + g.lateral * dt, -4.15, 4.15);
    g.lateral *= exp(-3 * dt);
    g.yaw += g.spin * dt;
    g.spin *= exp(-2.4 * dt);
    g.roll *= exp(-4 * dt);
    g.pitch *= exp(-5 * dt);
    for (const car of g.cars) {
      car.speed = sign(car.speed) * Math.max(0, abs(car.speed) - dt * (car.hit ? 11 : 8));
      car.s += car.speed * dt;
    }
    return;
  }
  const r = road(g.s), v = g.speed;
  const need = v * v * r.k;
  g.time += dt;
  g.steer = follow(g.steer, input.steer || 0, 10, dt);
  if (g.pressed && !input.slide && g.slideSide && g.slideTime < .24)
    g.flick = .4 - g.slideTime;
  g.pressed = !!input.slide;
  const sliding = (g.pressed || g.flick > 0) && v > 7;
  if (sliding && !g.slideSide) {
    g.slideSide = sign(input.steer || road(g.s + 9).k) || 1;
    g.slideTime = 0;
  }
  if (!sliding) g.slideSide = 0;
  g.flick = Math.max(0, g.flick - dt);
  g.slideTime += dt;
  g.slide = follow(g.slide, +sliding, sliding ? 9 : 5, dt);
  const gas = input.throttle && !sliding && !input.brake ? 1 : 0;
  g.throttle = follow(g.throttle, gas, gas ? 4.5 : 3.4, dt);
  const t = g.throttle, d = g.slide;
  const early = 1 - smooth((g.s - 135) / 145);
  const grip = mix(mix(9, mix(6.4, 3.2, smooth((abs(need) - 5) / 4) * (1 - early)), t), 15, d);
  const help = mix(mix(.82, .7, t), .95, d);
  const desired = need * mix(help, .975, early) + g.steer * mix(mix(9.4, 6.2, t), 9.5, d)
    - g.lateral * mix(1.5, 2.2, d);
  let accel = clamp(desired, -grip, grip);
  accel += g.slideSide * 8 * smooth(g.slideTime / .09) * (1 - smooth((g.slideTime - .24) / .16));
  const edge = smooth((abs(g.x) - 3) / .86);
  const correcting = g.steer * g.x < 0;
  if (correcting || sliding) accel -= sign(g.x) * edge * mix(3.75, 7.5, d);
  g.slip = Math.max(0, abs(need) - grip);
  g.lateral += (accel - need) * dt;
  g.x += g.lateral * dt;
  const pull = 9.81 * r.grade * 2.9 + 4.6 * t;
  const resistance = mix(.0068, .0028, t) * v * v + d * (1.2 + .3 * v);
  const longitudinal = pull - resistance - (input.brake ? 12 : 0) - (abs(accel) > 5 ? .5 : 0);
  g.speed = clamp(v + longitudinal * dt, 3, 54);
  g.s += v * dt / (r.scale * (1 - r.k * g.x));
  g.load = accel;
  g.yaw = follow(g.yaw, Math.atan2(g.lateral, v) + .42 * g.slideSide * d, 8, dt);
  g.roll = follow(g.roll, accel * .007, 7, dt);
  g.pitch = follow(g.pitch, longitudinal * .003, 6, dt);
  if (g.time - g.lastPass > 4.5) g.combo = 0;
  if (abs(g.x) > limit) return crash(g);
  for (const car of g.cars) {
    if (car.rival) {
      const bend = abs(road(car.s + 25).k);
      car.speed = follow(car.speed, 31 - 950 * bend, .55, dt);
      const blocked = g.cars.some(c => !c.rival && c.speed > 0 && c.s - car.s > -9 && c.s - car.s < 39);
      car.x = follow(car.x, blocked ? -1.6 : 1.8, 2.5, dt);
      if (!car.time && car.s >= finish) car.time = g.time;
    }
    car.s += car.speed * dt / road(car.s).scale;
    const dx = abs(g.x - car.x), gap = car.s - g.s;
    if (abs(gap) < 4.18 && dx < 1.88 + .78 * abs(sin(g.yaw))) {
      if (!car.rival) return crash(g, car);
      const side = sign(g.x - car.x) || 1;
      car.x -= side * 2 * dt;
      g.lateral += side * 10 * dt;
    }
    if (!car.passed && gap < -4.2 && car.speed >= 0) {
      car.passed = true;
      g.passes++;
      g.combo = Math.min(3, g.combo + 1);
      g.lastPass = g.time;
      g.bonus = Math.round((car.rival ? 500 : 100 + v * 3 + (dx < 2.7 ? 100 : 0)) * g.combo);
      g.score += g.bonus;
    }
  }
  if (g.s >= finish) {
    g.s = finish;
    g.status = "finished";
    g.won = !g.cars.some(c => c.rival && c.time);
  }
}

function crash(g, car) {
  g.status = "crashed";
  g.cause = car ? "Traffic collision" : "Off the road";
  const side = sign(g.x - (car?.x ?? 0)) || sign(g.lateral) || 1;
  const impact = Math.max(4, g.speed - (car?.speed || 0));
  g.spin = side * Math.min(6, impact * .13);
  g.lateral = side * Math.min(6, impact * .22) * (car ? 1 : -1);
  g.pitch = -.12;
  g.roll = side * .2;
  g.speed *= car ? .17 : .54;
  if (car) {
    car.hit = true;
    car.speed = car.speed < 0 ? 0 : Math.max(car.speed, g.speed);
  }
}
