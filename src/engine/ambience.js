// Distant sounds on JLS Tulungagung. Generate once, on audio unlock. Each loop
// starts and ends in silence and shares the game's master and ducking buses.
import { sst, RUN, hillAt, FINISH } from "./world.js";

import { parcels } from "./run-coast.js";

const shops = parcels.filter(([, , type]) =>
  ["warung", "ikan", "tpi", "ronda"].includes(type),
);
const rate = 16000;
const tau = Math.PI * 2;

function field(a, seconds, fill) {
  const buffer = a.createBuffer(1, seconds * rate, rate);
  const samples = buffer.getChannelData(0);
  // Short calls with a smooth attack and release, and a curved pitch glide.
  const call = (start, length, pitch, glide, level, voiced = false) => {
    const n = Math.floor(length * rate);
    const first = Math.round(start * rate);
    for (let j = 0; j < n; j++) {
      const u = j / n;
      const p = ((tau * j) / rate) * (pitch + u * glide * (1 - 0.64 * u));
      const wave = voiced
        ? 0.3 * Math.sin(p) + 0.45 * Math.sin(3 * p) + 0.25 * Math.sin(5 * p)
        : Math.sin(p);
      samples[first + j] += level * wave * Math.sin(Math.PI * u) ** 2;
    }
  };
  fill(call);
  return buffer;
}

function grove(call) {
  for (let i = 0; i < 28; i++) {
    for (let j = 0; j < 5; j++) {
      const t = 0.08 + i * 0.28 + 0.05 * Math.sin(i) + 0.033 * j;
      call(
        t,
        0.029,
        4100 + 95 * Math.sin(i * 3),
        -130,
        0.19 + 0.09 * Math.cos(i),
      );
    }
  }
  for (const t of [1.4, 5.2]) {
    call(t, 0.18, 1780, 1220, 0.43);
    call(t + 0.19, 0.095, 2310, -650, 0.22);
    call(t + 0.33, 0.27, 2050, -1520, 0.33);
  }
}

// Overlapping syllable rhythms heard from a distance, no spoken words.
function warung(call) {
  for (const [start, pitch] of [
    [0.22, 147],
    [1.08, 216],
    [2.24, 123],
    [3.12, 193],
    [4.27, 152],
  ]) {
    for (let j = 0; j < 7; j++) {
      const r = Math.sin(j * pitch);
      call(
        start + j * 0.21,
        0.22 + 0.07 * r,
        pitch + 21 * r,
        45 * Math.cos(j),
        0.48 - 0.14 * r,
        true,
      );
    }
  }
}

// Slow, uneven four-stroke exhaust drifting up from the fish landing.
function outboard(call) {
  for (let t = 0.12; t < 6.86; t += 0.058 + 0.007 * Math.sin(3.7 * t)) {
    const load = 0.62 + 0.24 * Math.sin(3 * t) + 0.09 * Math.sin(23 * t);
    call(t, 0.073, 93 + 20 * load, -74, load, true);
    call(t + 0.009, 0.032, 235, -130, 0.21 * load);
  }
}

// Two washes per loop. Short, differently pitched impacts die away as the
// backwash loses the energy to turn the pebbles.
function pebbles(call) {
  for (const start of [0.4, 4.86]) {
    for (let i = 1; i <= 87; i++) {
      const t = (i * 0.618034) % 1;
      const f = 465 + 1320 * ((i * 0.41421) % 1);
      call(
        start + 2.83 * t,
        0.018 + 0.02 * t,
        f,
        -0.35 * f,
        0.29 * (1 - t) ** 2,
        true,
      );
    }
  }
}

export function soundscape(s) {
  const [[, dlodo], [, cliffs], [, kalibatur], [, sine]] = RUN.STOPS;
  const around = (at, range) => sst(range, range * 0.21, Math.abs(s - at));
  // boats lie at the river mouths of Dlodo and Sine
  const landing = Math.max(0.6 * around(dlodo + 180, 260), around(sine, 330));
  const shore = Math.max(
    landing,
    0.5 * around(dlodo, 420),
    0.72 * around(cliffs + 200, 620),
    0.4 * around(kalibatur, 380),
    sst(sine + 200, FINISH, s),
  );
  let nearest = shops[0];
  for (const shop of shops)
    if (Math.abs(s - shop[0]) < Math.abs(s - nearest[0])) nearest = shop;
  return {
    shore,
    landing,
    stones: Math.max(
      0.5 * around(cliffs + 200, 420),
      sst(sine + 300, FINISH, s),
    ),
    cliff: sst(0.45, 0.96, hillAt(s)),
    distance: Math.abs(nearest[0] - s),
    side: Math.sign(nearest[1]),
    bikeAt: (s - nearest[0]) / 12,
  };
}

export function ambience({ a, F, G, line, bed, motorF }, loop) {
  function layer(buffer, pan) {
    const src = a.createBufferSource(),
      gain = G(0),
      p = a.createStereoPanner();
    src.buffer = buffer;
    src.loop = true;
    p.pan.value = pan;
    line(src, gain, p, bed);
    src.start();
    return { level: gain.gain, pan: p.pan };
  }
  const cicadas = layer(field(a, 8, grove), -0.34);
  const voices = layer(field(a, 6, warung), 0.48);
  const fishing = layer(field(a, 7, outboard), -0.71);
  const stones = layer(field(a, 8, pebbles), -0.64);
  const spray = loop("wind_a", bed, F("highpass", 2900));
  // Four-stroke single heard from the roadside, with a small Doppler shift.
  const bike = a.createOscillator(),
    level = G(0),
    side = a.createStereoPanner();
  bike.type = "sawtooth";
  line(bike, F("bandpass", 370, 0.95), level, side, bed);
  bike.start();
  const reflection = G(0),
    delay = a.createDelay(0.12);
  delay.delayTime.value = 0.063;
  line(motorF, delay, F("lowpass", 1700), reflection, bed);
  return (S, g, speed, slow) => {
    const { s, u } = g;
    const {
      shore,
      cliff,
      landing,
      stones: surf,
      distance,
      side: shopSide,
      bikeAt,
    } = soundscape(s);
    S(fishing.level, 0.18 * landing, 0.24);
    S(stones.level, 0.42 * surf, 0.19);
    const edge =
      sst(1.65, 3.52, Math.abs(u) + 0.76) * sst(4.65, 3.8, Math.abs(u));
    S(cicadas.level, 0.105 * (1 - 0.85 * shore) * (1 - 0.62 * cliff), 0.34);
    S(voices.level, 0.26 * sst(41, 5, distance), 0.12);
    S(level.gain, (0.15 * sst(33, 15, distance)) / (1 + bikeAt * bikeAt));
    S(
      bike.frequency,
      (42 - 8 * Math.tanh(bikeAt) + 2 * Math.sin(s * 0.22)) * slow,
    );
    S(voices.pan, shopSide * 0.48, 0.12);
    S(side.pan, shopSide * (0.61 - 0.21 * Math.tanh(bikeAt)), 0.11);
    S(spray.g, speed * edge * (0.35 + 0.16 * Math.sin(s * 1.82)), 0.035);
    S(spray.r, (0.87 + 0.28 * speed) * slow);
    S(reflection.gain, 0.22 * cliff, 0.18);
    return shore;
  };
}
