// Sets down what people have made of the land along the southern road, from the beach of Dlodo to the bay of Sine: hamlets with their stalls and gardens, rice fields, guardrail over the cliffs, the viewpoint, boats in the bay.
// Only places are chosen here. What stands there is built by the workers under the names in model.js.
// s: metre of the road, u: metres right of its middle, negative toward the sea. A front looks to -y before it is turned.
import { dice, mix } from "./kit.js";
import { parcels, yards } from "../run-coast.js";
import { BRIDGES, SEA } from "../ground.js";

const { PI, abs, sign, cos, sin, max, min, round, floor } = Math;
// open drains in front of the houses, on the land side
export const drains = [
  [436, 624],
  [776, 962],
  [2030, 2068],
  [4550, 4896],
  [5140, 5362],
];
// where the flat land of the villages is planted with rice, in squares of 2.5 m: from, to, nearest and farthest from the road
const SAWAH = [
  [502, 622, 22, 60],
  [774, 846, -58, -24],
  [4664, 4778, 22, 58],
  [4838, 4892, 22, 44],
];
// dry fields on the slopes behind: what grows, from, to, nearest, farthest, metres between plants and between rows
const LADANG = [
  ["singkong", 296, 372, 9, 34, 1.25, 1.5],
  ["jagung", 858, 940, 21, 44, 0.8, 1.1],
  ["singkong", 1700, 1752, 9, 30, 1.25, 1.5],
  ["jagung", 1560, 1600, 9, 30, 0.8, 1.1],
  ["jagung", 2076, 2120, -30, -9, 0.8, 1.1],
  ["singkong", 2560, 2620, 9, 26, 1.25, 1.5],
  ["jagung", 4100, 4150, 21, 40, 0.8, 1.1],
  ["singkong", 4470, 4530, 8, 30, 1.25, 1.5],
  ["jagung", 5170, 5230, -34, -20, 0.8, 1.1],
];
// houses of the hamlets that lie behind the first row: around which metre, on which side, how many
const DUSUN = [
  [470, -1, 5],
  [560, -1, 4],
  [470, 1, 3],
  [900, 1, 4],
  [820, 1, 3],
  [2050, 1, 3],
  [4610, 1, 5],
  [4720, -1, 6],
  [4820, 1, 3],
  [5120, -1, 3],
  [5210, 1, 5],
  [5330, 1, 4],
];
// what the village plan holds that the wild growth has to leave alone. asked for before anything is planted
export function rencana(path, land) {
  const R = dice(6011),
    rumah = [],
    hits = (s, u, a, b, l) => l.some(([s0, s1, u0, u1]) => s > s0 - a && s < s1 + a && u > u0 - b && u < u1 + b),
    z = (s, u) => {
      const p = path.at(s);
      return land.by(s, u, p.x + cos(p.h) * u, p.y - sin(p.h) * u);
    };
  for (const [s0, side, n] of DUSUN)
    for (let i = 0; i < n; i++) {
      // the most level of many spots
      let best = null;
      for (let t = 0; t < 60; t++) {
        const s = s0 + (R() - 0.5) * 90,
          u = side * (27 + R() * 34);
        if (
          s < 20 || s > path.len - 20 ||
          abs(u) > land.lim[side > 0 ? 1 : 0][round(s * 2)] * 0.92 - 6 ||
          BRIDGES.some(([a, b]) => s > a - 16 && s < b + 16) ||
          hits(s, u, 7, 6, SAWAH) || hits(s, u, 6, 5, LADANG.map((q) => q.slice(1))) ||
          rumah.some((q) => Math.hypot(q.s - s, q.u - u) < 14.5)
        )
          continue;
        const h = [[-5, -4.5], [5, -4.5], [-5, 4.5], [5, 4.5], [0, 0]].map(([a, b]) => z(s + a, u + b)),
          lo = min(...h),
          hi = max(...h);
        if (lo < SEA + 3 || hi - lo > 1.5) continue;
        const c = hi - lo + abs(u) * 0.006;
        if (!best || c < best.c) best = { s, u, c, z: hi };
      }
      if (best) rumah.push(best);
    }
  return {
    rumah,
    taken: [
      ...rumah.map(({ s, u }) => [s - 6, s + 6, u - 6, u + 6]),
      ...SAWAH.map(([a, b, c, d]) => [a - 1, b + 1, c - 1, d + 1]),
      ...LADANG.map(([, a, b, c, d]) => [a, b, c, d]),
    ],
  };
}

export function jalur({ near, set, path, land, plan }) {
  const R = dice(1730),
    groups = new Map(),
    pick = (l) => l[floor(R() * l.length)];
  // yaw: against the way of the road. o.g: the thing follows the grade of the road, for whatever stands in a row along it
  const put = (name, s, u, k = 1, yaw = 0, dz = 0, o = {}) => {
    const q = near(s, u, k, yaw - path.at(s).h, dz, { r: floor(R() * 256), ...o });
    q.turn = yaw;
    if (!groups.has(name)) groups.set(name, []);
    groups.get(name).push(q);
    return q;
  };
  // in a row along the road, tilted with it. back: turned to the other side. the path counts its grade downhill
  const row = (name, s, u, back = false, dz = 0) => put(name, s, u, 1, back ? PI : 0, dz, { g: path.at(s).g * (back ? 1 : -1) });
  // beside something that already stands, in its own measures: x to its left hand, y behind it, z above its floor
  const by = (b, name, x, y, z = 0, yaw = 0, k = 1) => {
    const c = cos(b.turn),
      d = sin(b.turn),
      q = put(name, b.s + x * d + y * c, b.u + x * c - y * d, k, b.turn + yaw);
    q.z = b.z + z;
    return q;
  };
  // on the ground beside it
  const at = (b, name, x, y, yaw = 0, k = 1, dz = 0) => {
    const c = cos(b.turn),
      d = sin(b.turn);
    return put(name, b.s + x * d + y * c, b.u + x * c - y * d, k, b.turn + yaw, dz);
  };
  const built = (s, u, m = 6) => parcels.some(([p, v]) => v * u > 0 && abs(p - s) < m),
    yard = (s, u, m = 1) => yards.some(([p, e, , h]) => e * u > 0 && abs(p - s) < h + m);
  const HOMES = ["rumah", "rumahB", "limas", "rumahC"];
  // ---------- the first row of houses, and who lives and trades there
  let nth = 0;
  for (const [s, u, type] of parcels) {
    const e = sign(u),
      yaw = (-e * PI) / 2,
      name = type === "rumah" ? HOMES[nth++ % 4] : type,
      b = put(name, s, u + e * (type === "rumah" ? R() * 0.8 : 0), 1, yaw + (type === "rumah" ? (R() - 0.5) * 0.09 : 0), 0.5);
    if (type === "warung") {
      by(b, "mbok", -0.5 + R(), -0.98, 0, 0.1);
      if (R() < 0.8) at(b, "ngopi", -0.5 + 0.4 * R(), -3.74, PI, 1, 0.02);
      if (R() < 0.7) at(b, "ngopi", 0.75 + 0.4 * R(), -2.6, 0, 1, 0.02);
      if (R() < 0.6) at(b, "pembeli", -1.75, -2.5, PI - 0.3);
      for (let i = 0; i < 2 + floor(R() * 2); i++) at(b, i % 3 ? "motor5" : pick(["motor5", "motor5"]), -2.6 - i * 0.82, -4.7 + 0.15 * R(), PI + 0.35 + 0.1 * R());
    }
    if (type === "ikan") {
      by(b, "nelayan", 0.9, -0.9, 0, 0.2);
      at(b, "pembeli", 1.7, -3.7, PI - 0.2);
      at(b, "foto", 2.6, -3.9, PI + 0.4);
      at(b, "motor5", -2.7, -4.6, PI + 0.4);
      at(b, "motor5", -3.55, -4.7, PI + 0.33);
    }
    if (type === "tpi") {
      by(b, "nelayan", 0.1, -0.05, 0, 0.15);
      by(b, "mbok", -3.3, -2.05, 0, PI);
      by(b, "nelayan", 3.5, -0.05, 0, -0.2);
      by(b, "pembeli", 1.7, -2.4, 0, PI + 0.4);
      for (let i = 0; i < 3; i++) at(b, "motor5", 4.2 - i * 0.85, -5.1, PI + 0.3 + 0.1 * R());
    }
    if (type === "ronda") {
      at(b, "santri", 2.5, -2.4, 0.5);
      at(b, "teman", -2.4, -2.5, -0.7);
      at(b, "motor5", 2.75, -0.6, 0.1);
    }
    if (type === "musholla") {
      at(b, "santri", 1.2, -5, PI + 0.2);
      at(b, "santri", -0.6, -5.4, PI - 0.5);
      at(b, "motor5", -3.4, -4.6, PI + 0.3);
      at(b, "motor5", -4.2, -4.7, PI + 0.36);
    }
    if (type === "rumah" || type === "limas") {
      // the garden: bananas at the corner, a palm behind, somebody in front now and then
      at(b, "pisang", 5.1, -1 + 3 * R(), R() * 6, 0.95 + 0.2 * R(), -0.12);
      at(b, "pisang", 5.6, 2.6 + R(), R() * 6, 0.8 + 0.2 * R(), -0.12);
      if (R() < 0.6) at(b, pick(["kelapa", "kelapaB", "kelapaC"]), -5.2, 5.2 + R(), R() * 6, 0.9 + 0.25 * R(), -0.15);
      if (R() < 0.45) at(b, pick(["bakul", "petani", "teman", "siswa", "siswi"]), -1.5 + 3 * R(), -5.3, R() * 0.8 - 0.4);
      if (R() < 0.45) at(b, "motor5", 2.6 + R(), -4.5, 0.3 + R());
    }
  }
  // the houses behind, with a lane of their own trees
  plan.rumah.forEach((q, i) => {
    const e = sign(q.u),
      b = put(HOMES[(i * 3) % 4], q.s, q.u, 1, (-e * PI) / 2 + (i % 3 ? 0 : PI / 2) + (R() - 0.5) * 0.5, 0);
    b.z = q.z + 0.12;
    for (let k = 0; k < 3; k++) {
      const a = R() * 6.28;
      at(b, pick(["kelapa", "kelapaB", "kelapaC", "pisang", "pisang", "bambu"]), 7.5 * cos(a), 7.5 * sin(a), R() * 6, 0.85 + 0.35 * R(), -0.15);
    }
  });
  // ---------- drains, side road, gate
  for (const [a, b] of drains)
    for (let s = a + 1; s < b; s += 2) row(built(s, 1, 1.01) ? "akses" : "selokan", s, 4.57, false, 0.068);
  put("gapura", 405, 0, 1, 0, 0.02);
  for (const s of [381, 2075, 4570, 5270]) put("gang", s, 4.15, 1, 0, 0.04);
  // ---------- signs. whoever drives on the left reads them on the left
  for (const [name, s, u, back] of [
    ["arahkota", 88, -6.6],
    ["arahpantai", 338, -6.6],
    ["batas40", 392, -5.35],
    ["evakuasi", 520, -5.5],
    ["ombak", 604, -5.9],
    ["namakali", 627, -5.6],
    ["namakali", 775, 5.6, 1],
    ["batas60", 972, -5.35],
    ["larangberhenti", 1125, -5.3],
    ["batas40", 1960, -5.35],
    ["iklandegan", 2022, -6.7],
    ["tebing", 2398, -5.6],
    ["parkir", 2486, -7.2],
    ["batas60", 2545, -5.35],
    ["larangberhenti", 2745, -5.3],
    ["proyek", 3096, -5.5],
    ["tebing", 3560, -5.6],
    ["parkir", 3688, -7.1],
    ["larangberhenti", 3790, -5.3],
    ["batas40", 4535, -5.35],
    ["evakuasi", 4706, -5.5],
    ["ombak", 4872, -5.9],
    ["namakali", 4902, -5.6],
    ["namakali", 5063, 5.6, 1],
    ["evakuasi", 5122, -5.5],
    ["ombak", 5210, -5.9],
    ["iklandegan", 5184, -6.8],
  ])
    put(name, s, u, 1, back ? PI : 0.03);
  // ---------- guardrail where the ground falls away, markers where it does not
  const drop = (s, e) => {
    const p = path.at(s),
      u = e * 15;
    return land.wide(p.x + cos(p.h) * u, p.y - sin(p.h) * u) - p.z;
  };
  const rail = (s, e) => !built(s, e, 7.5) && !yard(s, e, 1) && !BRIDGES.some(([a, b]) => s > a - 5 && s < b + 5) && !(e > 0 && [381, 2075, 4570, 5270].some((q) => abs(q - s) < 5));
  const NOTES = [88, 338, 392, 520, 604, 627, 972, 1125, 1960, 2398, 2545, 2745, 3096, 3560, 3790, 4535, 4706, 4872, 4902, 5122, 5210];
  for (const e of [-1, 1]) {
    const on = [];
    for (let s = 30; s < path.len - 8; s += 4) on.push(rail(s, e) && drop(s, e) < -4.5);
    // no stubs: gaps shorter than three modules close, runs shorter than five go
    for (const [v, n] of [[false, 3], [true, 5]])
      for (let i = 0; i < on.length;) {
        let j = i;
        while (j < on.length && on[j] === on[i]) j++;
        if (on[i] === v && j - i < n && i && j < on.length)
          for (let k = i; k < j; k++) if (v || rail(30 + k * 4, e)) on[k] = !v;
        i = j;
      }
    on.forEach((q, i) => {
      const s = 30 + i * 4;
      if (q) row("pagar", s, e * 5.42, e < 0);
      else if (i % 3 === 0 && rail(s, e) && (e < 0 || !drains.some(([a, b]) => s > a - 1 && s < b + 1)) && !NOTES.some((n) => e < 0 && abs(n - s) < 1.5)) put("patok", s, e * 5.05);
    });
  }
  // ---------- lamps in the villages and at the sharp bends
  for (const s of [418, 454, 486, 532, 562, 596, 794, 840, 890, 934, 1998, 2048, 2430, 2464, 2502, 3670, 3708, 4074, 4568, 4612, 4648, 4684, 4722, 4756, 4800, 4850, 5100, 5160, 5206, 5250, 5300, 5342])
    put("lampu", s, -5.35, 1, -PI / 2);
  // ---------- August: pennants and banners along the villages
  let v = 0;
  for (const [a, b, gap] of [[424, 612, 9], [790, 950, 13], [2424, 2470, 7], [4588, 4800, 11], [5086, 5350, 14]])
    for (let s = a; s < b; s += gap) {
      const e = v % 2 ? 1 : -1;
      if (!built(s, e, 1.6)) put("umbul" + (v % 4), s, e * (e > 0 ? 5.55 : 5.7), 1, (e * PI) / 2 + 0.3);
      v++;
    }
  for (const [s, u] of [[431, 7.2], [578, -7.4], [941, -7.2], [4662, 7.4], [4776, -7.4], [5262, -7.2]]) put("spanduk", s, u, 1, 0.12 * sign(-u));
  // ---------- the viewpoint over the cliff, and two more places to stop
  const sea = PI / 2;
  for (const [s, u] of [[2491, -10.3], [2499, -10.4], [2507.5, -10.2], [3694, -10.4], [3703, -10.3]]) {
    const b = put("tenda", s, u, 1, sea + 0.06 * (R() - 0.5), 0.12);
    by(b, "mbok", -1.3, -0.72, 0, 0.1);
    if (R() < 0.8) at(b, pick(["pembeli", "foto", "teman"]), 0.6, -3, PI + 0.5);
    if (R() < 0.8) at(b, pick(["foto", "teman"]), 2.4 * R() - 0.8, 3.15, PI + 0.4 * (R() - 0.5));
  }
  for (const [a, b, u] of [[2482, 2526, -13.7], [3687, 3729, -14.4]]) for (let s = a; s < b; s += 4) row("pita", s, u);
  for (const [name, s, u, yaw] of [
    ["foto", 2515, -11.6, sea + PI + 0.9],
    ["teman", 2513.7, -12.7, sea - 0.5],
    ["teman", 2514.8, -12.9, sea + 0.1],
    ["foto", 2520.5, -12.8, sea + PI],
    ["gerobak", 2514, -7.6, sea],
    ["pembeli", 2512.6, -6.6, sea + PI + 0.5],
    ["tebing", 2524, -12.4, 0.5],
    ["foto", 3714, -12.8, sea + PI - 0.3],
    ["teman", 3716, -13, sea + PI + 0.2],
    ["gerobak", 3711, -7.8, sea],
    ["bakul", 3682, -6.4, 0.3],
    ["gerobak", 2018, -7.4, sea],
    ["pembeli", 2019.2, -6.3, sea + PI],
    ["siswa", 2016.6, -6.2, sea + PI + 0.4],
    ["gerobak", 4697, 7.6, -sea],
    ["siswi", 4698.4, 6.4, sea + 0.3],
    ["siswa", 4699.2, 6.3, sea - 0.3],
  ])
    put(name, s, u, 1, yaw);
  for (const [s, u, n] of [[2487.5, -6.9, 5], [2502, -6.9, 6], [2519, -7, 5], [3696, -7, 5], [3719, -7.1, 5], [2026, -7.2, 4], [4846, -7.6, 4]])
    for (let i = 0; i < n; i++) put("motor5", s + i * 0.78, u, 1, sea + 0.25 + 0.1 * R());
  // cars and trucks that somebody left standing
  for (const [name, s, u, yaw] of [
    ["pikapA", 430, -6.9, PI],
    ["angkot", 636 - 13, 6.9, 0],
    ["pikapB", 866, 7.3, 0],
    ["angkotB", 2030.5, -7.4, PI],
    ["pikapA", 2526, -8.2, sea + 0.2],
    ["truk0", 3728, -8.2, PI],
    ["truk1", 4826.5 - 9, -7.9, PI],
    ["pikapB", 4859, -8.4, PI],
    ["angkot", 5176, -7.2, PI],
  ])
    put(name, s, u, 1, yaw, 0.02);
  // ---------- where the slope is still being cut back: digger, dump truck, the crew
  for (const [name, s, u, yaw] of [
    ["ekska", 3146, 9.4, -2.3],
    ["dump", 3158, 8.2, PI],
    ["dump", 3134, 8.4, 0.1],
    ["pekerja", 3122, 5.6, 0.1],
    ["pekerja", 3151, 6.2, 2.4],
    ["pekerja", 3166, 5.7, PI],
    ["proyek", 3176, 5.7, PI],
  ])
    put(name, s, u, 1, yaw);
  // ---------- people on the way
  for (const [name, s, u, yaw] of [
    ["siswa", 471, -5.3, PI], ["siswi", 471.5, -6.1, PI + 0.1], ["siswi", 472.9, -5.5, PI],
    ["bakul", 548, 6.1, 0], ["petani", 533, -5.6, 0], ["bakul", 591, -5.6, PI],
    ["santri", 609, 6.2, PI], ["santri", 611, 6.3, PI + 0.2],
    ["petani", 808, 6.2, PI], ["siswa", 872, -5.5, 0], ["siswa", 873.4, -5.7, 0.1], ["bakul", 936, -5.6, 0],
    ["petani", 1546, -5.6, PI], ["petani", 1744, 5.4, 0], ["bakul", 2062, 6.2, PI],
    ["petani", 2570, 5.5, 0.1], ["petani", 4128, -5.6, PI],
    ["siswi", 4584, -5.6, PI], ["siswi", 4585.2, -6.1, PI], ["bakul", 4632, 6.3, 0], ["santri", 4770, 6.2, PI], ["santri", 4771.6, 6.4, PI],
    ["nelayan", 4818, -5.7, 0], ["nelayan", 4852, -6.4, 0.6], ["bakul", 4871, 6.1, 0],
    ["petani", 5140, -5.6, PI], ["siswa", 5188, 6, 0], ["siswa", 5189.1, 6.3, 0.2], ["bakul", 5256, 6.1, PI], ["petani", 5316, -5.8, 0],
  ])
    put(name, s, u, 0.97 + 0.06 * R(), yaw);
  // ---------- rice, a hand's breadth of bund between the squares, the farmers and their scarecrows
  for (const [a, b, c, d] of SAWAH) {
    for (let s = a + 1.3, i = 0; s < b; s += 2.5 + (++i % 6 ? 0 : 0.9))
      for (let u = c + 1.3, j = 0; u < d; u += 2.5 + (++j % 4 ? 0 : 0.9)) {
        const e = u > 0 ? 1 : 0;
        if (abs(u) > land.lim[e][round(s * 2)] * 0.95) continue;
        put("padi", s, u, 1, floor(R() * 4) * (PI / 2));
      }
    for (let k = 0; k < 3; k++) put("orangan", mix(a + 8, b - 8, (k + 0.5) / 3) + 4 * R(), mix(c + 5, d - 6, R()), 1, R() * 6);
    for (let k = 0; k < 2; k++) put("petani", mix(a + 6, b - 6, R()), mix(c + 2, d - 8, R()), 1, R() * 6, -0.1);
  }
  for (const [name, a, b, c, d, ds, du] of LADANG)
    for (let u = c; u < d; u += du)
      for (let s = a; s < b; s += ds) {
        const p = s + 0.3 * R(),
          q = u + 0.3 * R();
        if (abs(q) > land.lim[q > 0 ? 1 : 0][round(p * 2)] * 0.95 || R() < 0.06) continue;
        put(name, p, q, 0.8 + 0.4 * R(), R() * 6, -0.05);
      }
  // ---------- trees the way they stand there: palms in the villages, teak on the hills, casuarinas toward the beach, bananas everywhere
  const steep = (s, u) => {
      const p = path.at(s),
        z = (q) => land.by(s, q, p.x + cos(p.h) * q, p.y - sin(p.h) * q);
      return abs(z(u + 1) - z(u - 1)) / 2;
    },
    spare = [...plan.taken],
    open = (s, u, m) => !spare.some(([a, b, c, d]) => s > a - m && s < b + m && u > c - m && u < d + m) && !(built(s, u, 7) && abs(u) < 19) && !(yard(s, u, 2) && abs(u) < 17) && !(abs(u) < 17 && [381, 2075, 4570, 5270].some((q) => u > 0 && abs(q - s) < 4)) && !BRIDGES.some(([a, b]) => s > a - 6 && s < b + 6 && abs(u) < 14);
  const grow = (names, a, b, gap, e, u0, u1, k0 = 0.85, k1 = 1.25, most = 1.1) => {
    for (let i = a; i < b; i += gap)
      for (let t = 0; t < 6; t++) {
        const s = i + R() * gap,
          u = e * mix(u0, u1, R() ** 1.35);
        if (s > path.len - 2 || abs(u) > land.lim[e > 0 ? 1 : 0][round(s * 2)] * 0.95 || !open(s, u, 1.2) || steep(s, u) > most) continue;
        put(pick(names), s, u, mix(k0, k1, R()), R() * 6.28, -0.18);
        break;
      }
  };
  const PALM = ["kelapa", "kelapaB", "kelapaC"],
    TEAK = ["jati", "jatiB"];
  for (const [a, b] of [[20, 640], [776, 1010], [4560, 4905], [5062, 5550]]) {
    grow(PALM, a, b, 7, -1, 8, 60);
    grow(PALM, a, b, 9, 1, 9, 58);
    grow(["pisang"], a, b, 8, 1, 7.5, 40);
    grow(["pisang"], a, b, 9, -1, 8, 40);
    grow(["bambu"], a, b, 46, 1, 17, 55, 0.8, 1.15);
    grow(["bambu"], a, b, 60, -1, 17, 50, 0.8, 1.15);
  }
  for (const [a, b] of [[1010, 1980], [2060, 2380], [2560, 3640], [3740, 4560]]) {
    grow(TEAK, a, b, 9, 1, 11, 58, 0.85, 1.35, 1.3);
    grow(PALM, a, b, 34, 1, 9, 45);
    grow(PALM, a, b, 42, -1, 8, 34, 0.85, 1.2, 1.2);
    grow(["pisang"], a, b, 15, 1, 8, 36);
    grow(["pisang"], a, b, 24, -1, 8, 30, 0.85, 1.2, 1.3);
    grow(["bambu"], a, b, 70, 1, 16, 50, 0.8, 1.2);
  }
  for (const [a, b] of [[420, 632], [1980, 2040], [5080, 5550]]) {
    grow(["cemara"], a, b, 8, -1, 17, 58, 0.8, 1.3);
    grow(["cemara"], a, b, 14, -1, 9, 18, 0.7, 1.05);
  }
  grow(["cemara"], 2430, 2540, 11, 1, 9, 30, 0.8, 1.2);
  // tall grass with silver plumes on the edge toward the sea
  for (const [a, b, gap] of [[24, 400, 1.7], [960, 1500, 1.6], [1530, 1980, 1.7], [2050, 2425, 1.4], [2540, 3640, 1.5], [3740, 4060, 1.6], [4100, 4550, 1.7], [5360, 5550, 1.7]])
    for (let i = a; i < b; i += gap) {
      const s = i + R() * gap,
        u = -5.75 - 3.4 * R() ** 1.7;
      if (open(s, u, 0.4)) put("ilalang", s, u, 0.75 + 0.6 * R(), R() * 6.28, -0.08);
    }
  // ---------- boats: at anchor in the bays, out on the water, and hauled up beside the landing
  const float = (s, d, i) => {
    const p = path.at(s),
      x = p.x - cos(p.h) * d,
      y = p.y + sin(p.h) * d;
    if (land.wide(x, y) > SEA - 1.2) return false;
    const q = put("jukung" + (i % 4), s, -8, 0.95 + 0.2 * R(), R() * 0.9 - 0.45 + (i % 2) * PI);
    Object.assign(q, { x, y, z: SEA + 0.1, v: 1 });
    return true;
  };
  let boat = 0;
  for (const [s0, s1, n, spread] of [[330, 640, 16, 120], [4600, 4900, 12, 130], [5060, 5520, 26, 170], [1040, 1320, 5, 260], [2140, 2480, 6, 420], [2780, 3400, 6, 500], [3640, 4000, 5, 420]])
    for (let i = 0; i < n; i++) {
      const s = s0 + ((s1 - s0) * (i + R())) / n,
        out = 14 + spread * R() ** 1.4;
      for (let d = 60; d < 1300; d += 8)
        if (float(s, d + out, boat)) {
          boat++;
          break;
        }
    }
  for (const [s, u, yaw] of [[4829, -8.4, 0.25], [4853.5, -11.6, 0.1], [4856.4, -12.2, 0.16], [600.5, -13.4, 0.1]]) put("jukungD", s, u, 0.95, yaw, 0.34);
  for (const [name, list] of groups) set(name, list, /^jukung\d/.test(name));
}
