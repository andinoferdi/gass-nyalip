// Road furniture as it stands on the southern road: signs on galvanised posts, guardrail, concrete markers, stone-lined drains, solar street lamps, and what a village adds itself: banners, pennants, straw figures and rice fields.
// fronts look to -y, z 0 is the ground, x to the right of who comes driving
import { dice } from "./kit.js";
import { cat, logam, polos, tembok, balok, pipa, bola, bubut, lembar, kain, poster, tone, gelap, bikin, pasang } from "./bentuk.js";
import { spot } from "../gambar.js";

const TAU = Math.PI * 2,
  { sin, cos, PI } = Math,
  mix = (a, b, t) => a + (b - a) * t,
  GALV = logam(0.42, 0.43, 0.44),
  PUTIH = cat(0.66, 0.66, 0.63),
  HITAM = cat(0.03, 0.03, 0.032),
  MERAH = cat(0.45, 0.02, 0.015),
  BETON = tembok(0.4, 0.39, 0.36),
  BATU = tembok(0.25, 0.24, 0.22),
  BAMBU = polos(0.42, 0.34, 0.14);
const jadi = (l, f) => {
  const m = bikin((m) => f(m));
  if (l < 1) gelap(m, { dark: 0.9 });
  return m;
};
// a sheet of aluminium with rounded corners, folded edge, two rails and brackets behind
function papan(m, name, z, w, h, l, posts = [0]) {
  const r = Math.min(w, h) * 0.07,
    S = spot(name),
    n = l ? 1 : 5,
    O = [];
  for (const [cx, cz, a0] of [[w / 2 - r, r, -PI / 2], [w / 2 - r, h - r, 0], [-w / 2 + r, h - r, PI / 2], [-w / 2 + r, r, PI]])
    for (let i = 0; i <= n; i++) {
      const a = a0 + (i / n) * (PI / 2);
      O.push([cx + cos(a) * r, cz + sin(a) * r]);
    }
  lapis(m, O, z, (x, y) => S.uv(x / w + 0.5, y / h), S.id);
  if (l < 2) {
    for (const q of [0.22, 0.78]) balok(m, 0, 0.035, z + h * q - 0.02, w * 0.96, 0.03, 0.04, GALV, 0.004);
    for (const x of posts) for (const q of [0.22, 0.78]) balok(m, x, 0.075, z + h * q - 0.03, 0.12, 0.09, 0.06, GALV, 0.006);
  }
  for (const x of posts) {
    pipa(m, [[x, 0.1, -0.7], [x, 0.1, z + h * 0.94]], w > 1.5 ? 0.057 : 0.036, GALV, l ? 5 : 12);
    if (l < 1) {
      bola(m, x, 0.1, z + h * 0.94, w > 1.5 ? 0.057 : 0.036, GALV, 8, 0.4);
      balok(m, x, 0.1, -0.5, 0.36, 0.36, 0.56, BETON, 0.03);
    }
  }
}
// the outline O filled with a picture in front, bare metal behind, with an edge of 3 mm
function lapis(m, O, z, uv, id) {
  const P = O.map(([x, y]) => [x, 0, z + y]);
  m.face(P, O.map(([x, y]) => [...uv(x, y), id, 0]), [0, -1, 0]);
  m.face(P.map(([x, , q]) => [x, 0.004, q]).reverse(), O.map(() => GALV), [0, 1, 0]);
}
function bundar(m, name, z, r, l) {
  const S = spot(name),
    n = l ? 14 : 36,
    O = Array.from({ length: n }, (_, i) => [cos((i / n) * TAU) * r, r + sin((i / n) * TAU) * r]);
  lapis(m, O, z, (x, y) => S.uv(0.5 + (x / r) * 0.492, 0.5 + ((y - r) / r) * 0.492), S.id);
  if (l < 2) balok(m, 0, 0.04, z + r - 0.03, 0.12, 0.07, 0.06, GALV, 0.006);
  pipa(m, [[0, 0.08, -0.6], [0, 0.08, z + 1.9 * r]], 0.032, GALV, l ? 5 : 12);
  if (l < 1) balok(m, 0, 0.08, -0.5, 0.34, 0.34, 0.55, BETON, 0.03);
}
const R = { jauh: 900, lod: [26, 90], back: 6, tabrak: [0.08, 2.6] },
  besar = { ...R, jauh: 1500, tabrak: [0.09, 3, 1.05] };
const satu = (name, z, w, h, posts, o = R) => ({ ...o, f: (l) => jadi(l, (m) => papan(m, name, z, w, h, l, posts)) });
export const rambu = {
  arahkota: satu("arahkota", 2.0, 2.7, 1.62, [-0.95, 0.95], besar),
  arahpantai: satu("arahpantai", 2.0, 2.7, 1.62, [-0.95, 0.95], besar),
  evakuasi: satu("evakuasi", 1.9, 0.9, 0.9),
  ombak: satu("ombak", 1.0, 1.15, 1.15, [-0.45, 0.45]),
  tebing: satu("tebing", 0.95, 1.5, 0.75, [-0.55, 0.55]),
  proyek: satu("proyek", 0.8, 1.7, 0.85, [-0.65, 0.65]),
  namakali: satu("jembatan", 1.55, 1.3, 0.65, [-0.45, 0.45]),
  parkir: satu("parkir", 1.2, 0.8, 0.8),
  iklandegan: satu("degan", 0.75, 1.5, 0.75, [-0.55, 0.55]),
  batas40: { ...R, f: (l) => jadi(l, (m) => bundar(m, "batas40", 1.95, 0.34, l)) },
  batas60: { ...R, f: (l) => jadi(l, (m) => bundar(m, "batas60", 1.95, 0.34, l)) },
  larangberhenti: { ...R, f: (l) => jadi(l, (m) => bundar(m, "stop", 1.95, 0.32, l)) },
};
// the W of a guardrail beam: across [out, up]
const GELOMBANG = [[0, 0], [0.012, 0.018], [0.05, 0.05], [0.082, 0.075], [0.082, 0.105], [0.03, 0.142], [0.018, 0.155], [0.03, 0.168], [0.082, 0.205], [0.082, 0.235], [0.05, 0.26], [0.012, 0.292], [0, 0.31]];
// four metres of guardrail, the road on the -x side. along the road it is y
function pagar(l) {
  return jadi(l, (m) => {
    const prof = l > 1 ? [0, 4, 6, 8, 12] : l ? [0, 3, 4, 6, 8, 9, 12] : GELOMBANG.map((_, i) => i),
      n = prof.length - 1;
    lembar(m, (u, v) => {
      const t = v * n,
        i = Math.min(n - 1, Math.floor(t)),
        a = GELOMBANG[prof[i]],
        b = GELOMBANG[prof[i + 1]];
      return [-mix(a[0], b[0], t - i) - 0.1, 2 - u * 4, 0.43 + mix(a[1], b[1], t - i)];
    }, 1, n, GALV, true);
    for (const y of [-1, 1]) {
      balok(m, 0.035, y, -0.6, 0.1, 0.15, 1.36, GALV, 0.012);
      if (l < 2) balok(m, -0.055, y, 0.47, 0.08, 0.13, 0.24, GALV, 0.008);
      if (l < 1) for (const [q, z] of [[0, 0.585], [0.05, 0.5], [-0.05, 0.5]]) bola(m, -0.12, y + q, z, 0.013, GALV, 7, 1);
    }
    // the red reflector every four metres, and the overlap of two beams with its bolts
    balok(m, -0.19, 1, 0.555, 0.012, 0.1, 0.06, cat(0.62, 0.05, 0.02), 0.002);
    if (l < 1) for (const z of [0.47, 0.51, 0.66, 0.7]) for (const y of [-1.93, -1.75]) bola(m, -0.165, y, z, 0.014, GALV, 7, 1);
  });
}
// the concrete marker with its black bands and a reflector, worn at the edges
function patok(l) {
  return jadi(l, (m) => {
    const e = l ? 0.012 : 0.022;
    balok(m, 0, 0, -0.4, 0.17, 0.17, 1.32, PUTIH, e);
    for (const z of [0.1, 0.52]) balok(m, 0, 0, z, 0.174, 0.174, 0.2, HITAM, e);
    balok(m, 0, -0.088, 0.77, 0.075, 0.012, 0.06, cat(0.72, 0.2, 0.01), 0.002);
    balok(m, 0, 0.088, 0.77, 0.075, 0.012, 0.06, cat(0.6, 0.02, 0.01), 0.002);
    if (l < 1) balok(m, 0, 0, -0.35, 0.3, 0.3, 0.38, BETON, 0.03);
  });
}
// two metres of open drain: walls of river stone set in mortar, water at the bottom. tutup: with a slab over it, in front of a house
function selokan(l, tutup) {
  return jadi(l, (m) => {
    const r = dice(tutup ? 5 : 3);
    for (const s of [-1, 1]) {
      balok(m, s * 0.31, 0, -0.5, 0.15, 2.0, 0.6, BETON, l ? 0.004 : 0.018);
      if (l < 1)
        for (let y = -0.93; y < 0.95; y += 0.155) for (let k = 0; k < 2; k++) {
          const g = 0.75 + 0.5 * r();
          pasang(m, bikin((o) => bola(o, 0, 0, 0, 0.075, tembok(0.2 * g, 0.19 * g, 0.175 * g), 8, 0.8)), { x: s * 0.245, y: y + 0.05 * r(), z: -0.06 - k * 0.14, yaw: r() * 6, k: 0.8 + 0.35 * r() });
        }
    }
    balok(m, 0, 0, -0.3, 0.5, 2, 0.06, cat(0.075, 0.085, 0.07), 0);
    if (!tutup) return;
    for (let i = 0; i < 4; i++) balok(m, 0, -0.75 + i * 0.5, 0.1, 0.98, 0.49, 0.1, tone(BETON, 0.9 + 0.2 * r()), 0.012);
    for (let i = 0; i < 4 && l < 1; i++) for (const s of [-1, 1]) pipa(m, [[s * 0.33, -0.8 + i * 0.5, 0.2], [s * 0.33, -0.8 + i * 0.5, 0.235], [s * 0.33, -0.7 + i * 0.5, 0.235], [s * 0.33, -0.7 + i * 0.5, 0.2]], 0.006, GALV, 5);
  });
}
// a solar street lamp: the country puts these where the grid does not reach
function lampu(l) {
  return jadi(l, (m) => {
    balok(m, 0, 0, -0.5, 0.42, 0.42, 0.72, BETON, 0.03);
    bubut(m, 0, 0, 0, l ? [[0.075, 0.2], [0.04, 6.6]] : [[0.13, 0.2], [0.13, 0.23], [0.075, 0.24], [0.07, 2.2], [0.055, 4.4], [0.04, 6.6]], l ? 6 : 14, GALV);
    pipa(m, [[0, 0, 6.1], [-0.4, 0, 6.45], [-1.5, 0, 6.6]], [0.032, 0.03, 0.026], GALV, l ? 5 : 9);
    balok(m, -1.6, 0, 6.555, 0.58, 0.2, 0.07, cat(0.4, 0.41, 0.42), 0.02);
    balok(m, -1.62, 0, 6.548, 0.44, 0.15, 0.012, cat(0.7, 0.7, 0.62), 0);
    const panel = bikin((o) => {
      balok(o, 0, 0, 0, 0.95, 0.68, 0.035, GALV, 0.004);
      balok(o, 0, 0, 0.03, 0.9, 0.63, 0.01, cat(0.012, 0.02, 0.06), 0.002);
      if (l < 1) for (let i = 1; i < 6; i++) balok(o, -0.45 + i * 0.15, 0, 0.0385, 0.006, 0.63, 0.003, GALV, 0);
    });
    pasang(m, panel, { x: 0, y: 0, z: 6.75, tilt: 0.24 });
    balok(m, 0, 0.12, 5.5, 0.3, 0.2, 0.42, cat(0.45, 0.46, 0.46), 0.02);
  });
}
// umbul-umbul: a tall bamboo that bends at the tip, with a long pennant. they line the villages in August
function umbul(l, v) {
  const [a, b] = [[polos(0.5, 0.015, 0.012), PUTIH], [polos(0.62, 0.4, 0.02), polos(0.5, 0.02, 0.012)], [polos(0.02, 0.24, 0.07), polos(0.62, 0.42, 0.03)], [polos(0.02, 0.09, 0.4), polos(0.6, 0.58, 0.54)]][v],
    tiang = (t) => [0.62 * Math.max(0, t - 0.55) ** 2 * 3.4, 0, t * 5.6 - 0.05];
  return jadi(1, (m) => {
    pipa(m, Array.from({ length: l ? 5 : 12 }, (_, i) => tiang(i / (l ? 4 : 11))), Array.from({ length: l ? 5 : 12 }, (_, i) => mix(0.026, 0.006, i / (l ? 4 : 11))), BAMBU, l ? 4 : 8);
    const nv = l > 1 ? 4 : l ? 8 : 26,
      f = (u, q) => {
        const t = 0.17 + 0.81 * q,
          p = tiang(t),
          w = 0.62 * Math.min(1, 0.32 + q * 3.2) * (1 - 0.42 * q);
        return [p[0] + 0.02 + u * w, 0.05 * u * sin(q * 17 + 3 * u + v), p[2] - 0.12 * u * u - 0.05 * u * sin(q * 9)];
      };
    // bands of the second colour, each a piece of its own so that the edge between them stays sharp
    const pita = [0, 0.05, 0.3, 0.36, 0.62, 0.68, 1];
    for (let i = 0; i < 6; i++) lembar(m, (u, q) => f(u, mix(pita[i], pita[i + 1], q)), l ? 2 : 6, Math.max(1, Math.round(nv * (pita[i + 1] - pita[i]))), i % 2 ? a : b, true);
  });
}
// a banner between two bamboos, over the pavement or before a house
function spanduk(l) {
  return jadi(1, (m) => {
    for (const s of [-1, 1]) {
      pipa(m, [[s * 2.62, 0, -0.5], [s * 2.6, 0, 3.4]], [0.038, 0.03], BAMBU, l ? 5 : 9);
      for (const z of [2.02, 3.18]) pipa(m, [[s * 2.6, 0, z + 0.02], [s * 2.4, -0.01, z]], 0.005, PUTIH, 3);
    }
    kain(m, "merdeka", (u, v) => [mix(-2.4, 2.4, u), -0.03 + 0.07 * sin(u * 9) * sin(v * PI), 2.0 + 1.2 * v - 0.07 * (1 - (2 * u - 1) ** 2)], l ? 4 : 20, l ? 1 : 5, [1, 1], 0.4, true);
  });
}
// four metres of police tape between bamboo sticks, along the edge of the cliff
function pita(l) {
  return jadi(1, (m) => {
    pipa(m, [[0, -2, -0.4], [0.02, -2, 1.12]], 0.02, BAMBU, l ? 4 : 8);
    const S = spot("polisi");
    for (const h of [0.95, 0.55])
      for (let i = 0; i < 4; i++) {
        const q = [i, i + 1].map((k) => [h - 0.16 * (1 - ((k - 2) / 2) ** 2) * (h > 0.7 ? 1 : 0.7), k - 2]);
        for (const s of [1, -1]) {
          const P = [[0, q[0][1], q[0][0]], [0, q[1][1], q[1][0]], [0, q[1][1], q[1][0] + 0.075], [0, q[0][1], q[0][0] + 0.075]],
            uv = [[0, 0.28], [1, 0.28], [1, 0.72], [0, 0.72]].map(([u, v]) => [...S.uv(s > 0 ? u : 1 - u, v), S.id, 0.4]);
          m.face(s > 0 ? P : [...P].reverse(), s > 0 ? uv : [...uv].reverse(), [s, 0, 0]);
        }
      }
  });
}
// concrete side road that climbs away from the road: x uphill, spans the drain
function gang(l) {
  return jadi(l, (m) => {
    balok(m, 5.2, 0, -0.6, 10.6, 3.1, 0.66, BETON, 0.03);
    for (const s of [-1, 1]) {
      balok(m, 5.9, s * 1.62, -0.6, 9.2, 0.2, 0.84, BATU, 0.03);
      balok(m, 1.24, s * 1.62, -0.4, 0.34, 0.34, 1.95, tembok(0.6, 0.58, 0.52), 0.02);
      balok(m, 1.24, s * 1.62, 1.55, 0.44, 0.44, 0.1, MERAH, 0.015);
      bola(m, 1.24, s * 1.62, 1.75, 0.13, tembok(0.6, 0.58, 0.52), l ? 6 : 12, 1);
      for (let i = 0; i < 3; i++) balok(m, 1.24, s * 1.62, 0.2 + i * 0.44, 0.35, 0.35, 0.2, MERAH, 0.01);
    }
    for (let i = 0; i < m.v.length; i += 10) m.v[i + 2] += 0.03 * m.v[i];
  });
}
// a straw man in a field, a farmer's old shirt on a cross of bamboo
function orangan(l) {
  return jadi(l, (m) => {
    pipa(m, [[0, 0, -0.3], [0, 0, 1.75]], 0.02, BAMBU, 6);
    pipa(m, [[-0.75, 0, 1.28], [0.75, 0, 1.34]], 0.016, BAMBU, 6);
    bola(m, 0, 0, 1.68, 0.13, polos(0.5, 0.4, 0.2), l ? 6 : 12, 1.15);
    bubut(m, 0, 0, 1.72, [[0.34, 0], [0.18, 0.1], [0.03, 0.2], [0, 0.205]], l ? 8 : 20, polos(0.44, 0.34, 0.16));
    kain(m, "lurik", (u, v) => { const a = u * TAU, w = mix(0.36, 0.2, v); return [w * cos(a), 0.6 * w * sin(a), mix(0.66 + 0.06 * sin(a * 5), 1.42, v)]; }, l ? 8 : 24, 4, [2, 1], 0.4, true);
    for (const s of [-1, 1]) kain(m, "lurik", (u, v) => { const a = u * TAU, r = mix(0.1, 0.13, v); return [s * mix(0.68, 0.16, v), r * cos(a), 1.31 + r * sin(a) - 0.1 * sin(v * PI) * (sin(a) < 0 ? 1 : 0)]; }, l ? 6 : 12, 3, [1, 1], 0.4, true);
  });
}
const T = { jauh: 900, lod: [26, 90], back: 6 };
export const marka = {
  pagar: { ...T, jauh: 1100, lod: [22, 70], f: pagar },
  patok: { ...T, jauh: 700, lod: [18, 60], tabrak: [0.1, 0.9], f: patok },
  selokan: { ...T, jauh: 420, lod: [16, 60], f: (l) => selokan(l, false) },
  akses: { ...T, jauh: 420, lod: [16, 60], f: (l) => selokan(l, true) },
  lampu: { ...T, jauh: 1300, lod: [30, 110], tabrak: [0.12, 7], f: lampu },
  ...Object.fromEntries([0, 1, 2, 3].map((v) => ["umbul" + v, { ...T, jauh: 1100, f: (l) => umbul(l, v) }])),
  spanduk: { ...T, jauh: 1100, f: spanduk },
  pita: { ...T, jauh: 500, lod: [30, 100], f: pita },
  gang: { ...T, f: gang },
  orangan: { ...T, f: orangan },
};
