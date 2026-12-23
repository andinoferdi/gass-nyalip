// Distant sounds on Jalur Kidul. Generate once, on audio unlock. Each loop
// starts and ends in silence and shares the game's master and ducking buses.
import { sst } from "./world.js";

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
    return gain.gain;
  }
  const cicadas = layer(field(a, 8, grove), -0.34);
  const voices = layer(field(a, 6, warung), 0.48);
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
    const cliff = sst(394, 448, s) * sst(857, 772, s);
    const shore = sst(829, 996, s);
    const distance = Math.min(
      Math.abs(s - 282),
      Math.abs(s - 348),
      Math.abs(s - 933),
      Math.abs(s - 1005),
    );
    const bikeAt = (s - 281) / 14;
    const edge =
      sst(1.65, 3.52, Math.abs(u) + 0.76) * sst(4.65, 3.8, Math.abs(u));
    S(cicadas, 0.105 * (1 - 0.85 * shore) * (1 - 0.62 * cliff), 0.34);
    S(voices, 0.26 * sst(41, 5, distance), 0.12);
    S(level.gain, 0.17 / (1 + bikeAt * bikeAt));
    S(
      bike.frequency,
      (42 - 8 * Math.tanh(bikeAt) + 2 * Math.sin(s * 0.22)) * slow,
    );
    S(side.pan, 0.61 - 0.21 * Math.tanh(bikeAt));
    S(spray.g, speed * edge * (0.35 + 0.16 * Math.sin(s * 1.82)), 0.035);
    S(spray.r, (0.87 + 0.28 * speed) * slow);
    S(reflection.gain, 0.22 * cliff, 0.18);
    return shore;
  };
}
