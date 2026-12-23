// Who else is on the road between Dlodo and Sine. The first is the family car drawn in car.js, all others are models from build/kendaraan.js.
// half: half their width and length, for the touch. lane: how far from the middle of their lane they keep, toward the edge. berat: how heavy against the car of the rider
// A, B: two boxes for the shade they throw [half width, back, front, bottom, top], roda: front and rear axle, radius, half the track, half the tyre
export const ARMADA = [
  { nama: "", half: [0.8, 2.07], lane: 0, berat: 1, A: [0.85, -2.29, 2.31, 0.15, 0.92], B: [0.7, -1.9, 0.9, 0.92, 1.42], roda: [1.36, -1.32, 0.27, 0.735, 0.085] },
  { nama: "truk0", half: [1.02, 3.04], lane: 0.05, berat: 4, A: [1.05, -3.02, 1.32, 0.92, 2.34], B: [0.9, 1.42, 3.02, 0.55, 2.16], roda: [2.02, -1.45, 0.39, 0.74, 0.19] },
  { nama: "truk1", half: [1.02, 3.04], lane: 0.05, berat: 4, A: [1.05, -3.02, 1.32, 0.92, 2.5], B: [0.9, 1.42, 3.02, 0.55, 2.16], roda: [2.02, -1.45, 0.39, 0.74, 0.19] },
  { nama: "dump", half: [1.0, 2.95], lane: 0.05, berat: 5, A: [1.0, -2.8, 1.3, 0.94, 2.02], B: [0.9, 1.42, 3.02, 0.55, 2.16], roda: [2.02, -1.3, 0.39, 0.74, 0.19] },
  { nama: "angkot", half: [0.8, 1.88], lane: 0.1, berat: 1.1, A: [0.77, -1.82, 1.82, 0.28, 1.78], B: [0.44, -0.95, 0.65, 1.93, 2.18], roda: [1.0, -1.05, 0.285, 0.67, 0.08] },
  { nama: "angkotB", half: [0.8, 1.88], lane: 0.1, berat: 1.1, A: [0.77, -1.82, 1.82, 0.28, 1.78], B: [0.44, -0.95, 0.65, 1.93, 2.18], roda: [1.0, -1.05, 0.285, 0.67, 0.08] },
  { nama: "pikapA", half: [0.84, 2.12], lane: 0.05, berat: 1.1, A: [0.83, -2.06, 2.12, 0.36, 1.08], B: [0.74, 0.55, 1.75, 1.08, 1.86], roda: [1.3, -1.12, 0.315, 0.71, 0.088] },
  { nama: "pikapB", half: [0.84, 2.12], lane: 0.05, berat: 1.1, A: [0.83, -2.06, 2.12, 0.36, 1.08], B: [0.74, 0.55, 1.75, 1.08, 1.86], roda: [1.3, -1.12, 0.315, 0.71, 0.088] },
  { nama: "motor0", half: [0.34, 0.92], lane: 0.62, berat: 0.2, A: [0.11, -0.85, 0.75, 0.24, 0.82], B: [0.22, -0.42, 0.22, 0.72, 1.64], roda: [0.62, -0.62, 0.285, 0, 0.042] },
  { nama: "motor1", half: [0.34, 0.95], lane: 0.62, berat: 0.25, A: [0.11, -0.85, 0.75, 0.24, 0.82], B: [0.22, -0.8, 0.22, 0.72, 1.66], roda: [0.62, -0.62, 0.285, 0, 0.042] },
  { nama: "motor2", half: [0.55, 1.0], lane: 0.5, berat: 0.25, A: [0.62, -1.02, -0.2, 0.45, 1.12], B: [0.22, -0.42, 0.22, 0.72, 1.62], roda: [0.62, -0.62, 0.285, 0, 0.042] },
  { nama: "motor3", half: [0.55, 1.0], lane: 0.5, berat: 0.25, A: [0.54, -0.98, -0.2, 0.4, 1.5], B: [0.22, -0.42, 0.22, 0.72, 1.62], roda: [0.62, -0.62, 0.285, 0, 0.042] },
  { nama: "motor4", half: [0.34, 0.92], lane: 0.62, berat: 0.2, A: [0.11, -0.85, 0.75, 0.24, 0.82], B: [0.22, -0.42, 0.22, 0.72, 1.64], roda: [0.62, -0.62, 0.285, 0, 0.042] },
];
export const KE = Object.fromEntries(ARMADA.map((a, i) => [a.nama || "mpv", i]));
// as often as they come by on a road like this: motorbikes most, then family cars, now and then a truck
const SERING = [0, 8, 9, 0, 1, 12, 6, 10, 0, 8, 4, 2, 11, 0, 9, 7, 5, 12];
// which one comes at a meeting place is settled by the place itself, so the same ride always meets the same people
export const siapa = (c) => {
  if (c.kind !== undefined) return KE[c.kind] ?? 0;
  const v = Math.sin(c.at * 12.9898 + c.dir * 4.1) * 43758.5453,
    f = v - Math.floor(v);
  if (c.slow) return [1, 10, 11, 2][Math.floor(f * 4)];
  return SERING[Math.floor(f * SERING.length)];
};
