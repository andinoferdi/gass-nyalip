// Everything along the road that is built from code, by name. The parts are made side by side, each in a worker of its own, so that all of it is there before the first metre is driven.
// jauh: how far it is drawn. lod: where the plainer copies take over. tabrak: what a sliding car strikes [radius, height, half width]
import { Store } from "./kit.js";
import { limas, rumah, warung, ikanBakar, ronda, musholla, tpi, tenda, gapura } from "./rumah.js";
import { warga } from "./orang.js";
import { truk, dumptruk, angkot, pikap, motor, gerobak, ekskavator, jukung } from "./kendaraan.js";
import { kelapa, pisang, jati, singkong, jagung, bambu, cemara, ilalang, padi } from "./kebun.js";
import { rambu, marka } from "./rambu.js";
import { cat } from "./bentuk.js";

const G = { jauh: 2600, lod: [55, 170], back: 14 }, // buildings: never seen to appear
  O = { jauh: 330, lod: [20], back: 3, sun: 0 }, // people
  K = { jauh: 900, lod: [46, 126], back: 6 }, // vehicles
  T = { jauh: 900, lod: [44, 144], back: 11 }; // trees
const put = (f, sifat, part) => ({ f, part, ...sifat });
export const MODEL = {
  rumah: put((l) => rumah(l, 0), { ...G, tabrak: [3.4, 4] }, 0),
  rumahB: put((l) => rumah(l, 1), { ...G, tabrak: [3.4, 4] }, 0),
  rumahC: put((l) => rumah(l, 2), { ...G, tabrak: [3.4, 4] }, 0),
  limas: put(limas, { ...G, tabrak: [3.8, 4] }, 0),
  musholla: put(musholla, { ...G, tabrak: [3.6, 4.5] }, 0),
  warung: put(warung, { ...G, tabrak: [3.1, 4] }, 1),
  ikan: put(ikanBakar, { ...G, tabrak: [3.1, 4] }, 1),
  ronda: put(ronda, { ...G, tabrak: [1.6, 3.6] }, 1),
  tpi: put(tpi, { ...G, tabrak: [3.2, 4] }, 1),
  tenda: put(tenda, { ...G, tabrak: [1.6, 2.4] }, 1),
  gapura: put(gapura, G, 1),
  ...Object.fromEntries(
    ["petani", "mbok", "bakul", "santri", "ngopi", "pembeli", "nelayan", "siswa", "siswi", "pekerja", "foto", "teman"].map((n, i) => [n, put((l) => warga(l, n), O, i < 5 ? 1 : 2)]),
  ),
  truk0: put((l) => truk(l, 0), { ...K, tabrak: [1.25, 2.4] }, 2),
  truk1: put((l) => truk(l, 1), { ...K, tabrak: [1.25, 2.4] }, 2),
  dump: put(dumptruk, { ...K, tabrak: [1.25, 2.4] }, 2),
  angkot: put((l) => angkot(l, 0), { ...K, tabrak: [0.95, 1.9] }, 2),
  angkotB: put((l) => angkot(l, 1), { ...K, tabrak: [0.95, 1.9] }, 2),
  pikapA: put((l) => pikap(l, cat(0.62, 0.62, 0.6), "degan"), { ...K, tabrak: [0.95, 1.7] }, 2),
  pikapB: put((l) => pikap(l, cat(0.03, 0.05, 0.09), "pisang"), { ...K, tabrak: [0.95, 1.7] }, 2),
  ...Object.fromEntries([0, 1, 2, 3, 4, 5].map((v) => ["motor" + v, put((l) => motor(l, v), { ...K, tabrak: [0.46, 1.05] }, 3)])),
  gerobak: put(gerobak, { ...K, tabrak: [0.7, 1.9] }, 3),
  ekska: put(ekskavator, { ...K, jauh: 1400, tabrak: [1.7, 3] }, 3),
  ...Object.fromEntries([0, 1, 2, 3].map((v) => ["jukung" + v, put((l) => jukung(l, v), { jauh: 2600, lod: [60, 200], back: 6 }, 3)])),
  jukungD: put((l) => jukung(l, 1, true), { ...K, jauh: 1400 }, 3),
  kelapa: put((l) => kelapa(l, 0), { ...T, jauh: 1300, tabrak: [0.2, 8] }, 3),
  kelapaB: put((l) => kelapa(l, 1), { ...T, jauh: 1300, tabrak: [0.2, 7] }, 3),
  kelapaC: put((l) => kelapa(l, 2), { ...T, jauh: 1300, tabrak: [0.2, 8] }, 3),
  jati: put((l) => jati(l, 0), { ...T, tabrak: [0.23, 5] }, 3),
  jatiB: put((l) => jati(l, 1), { ...T, tabrak: [0.23, 5] }, 3),
  bambu: put(bambu, { ...T, lod: [24, 80], tabrak: [0.9, 5] }, 3),
  cemara: put(cemara, { ...T, lod: [24, 80], tabrak: [0.25, 8] }, 3),
  pisang: put(pisang, { ...T, jauh: 520, lod: [26, 85] }, 3),
  singkong: put(singkong, { ...T, jauh: 300, lod: [14, 45] }, 3),
  jagung: put(jagung, { ...T, jauh: 340, lod: [14, 48] }, 3),
  padi: put(padi, { ...T, jauh: 420, lod: [16, 46] }, 3),
  ilalang: put(ilalang, { ...T, jauh: 170, lod: [11, 36], back: 3 }, 3),
  ...Object.fromEntries(Object.entries({ ...rambu, ...marka }).map(([n, q]) => [n, put(q.f, q, 1)])),
};
export function models(part, say) {
  const S = new Store(1 << 25),
    mesh = {};
  for (const [n, q] of Object.entries(MODEL)) {
    if (q.part !== part) continue;
    const { f, part: _, ...sifat } = q;
    for (let l = 0; l <= q.lod.length; l++) mesh[n + (l || "")] = S.mesh(f(l));
    mesh[n].sifat = sifat; // how the page has to treat it
    say?.(n);
  }
  return { MJ: mesh, MB: S.done() };
}
