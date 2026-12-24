//! Where a thing touches the ground: what of its own mesh stands as high as a bumper, as a handful of upright cylinders. So a truck is solid from end to end, a gate only at its legs, and a stall where its posts and its counter are.
use crate::math::*;
use crate::tumble::Batang;

/// Between these heights a thing is in the way of a car, in metres over its own nought. Houses have their floor there, half a metre over the ground, so with them it begins lower.
pub fn pita(k: &str) -> V2 {
    let rumah = ["rumah", "limas", "musholla", "warung", "ikan", "ronda", "tpi"].iter().any(|a| k.starts_with(a));
    [if rumah { -0.2 } else { 0.3 }, 1.2]
}
/// One cylinder for every square this wide.
const SEL: f64 = 0.6;
/// How closely the faces are felt.
const RAPAT: f64 = 0.12;
/// A pole is at least this thick, or a fast car would step over it.
const TIPIS: f64 = 0.06;

/// A cylinder of a mesh: right and ahead of its middle, how thick, how high.
pub type Kaki = [f64; 4];

/// Solid things that have no size of their own in the list of models.
pub fn padat(k: &str) -> bool {
    ["gapura", "spanduk", "pita", "orangan", "gang", "jukungD"].contains(&k) || k.starts_with("umbul")
}
/// Vehicles, buildings and whatever else is larger than its middle. Trunks and poles stay the plain cylinders they are.
pub fn berbentuk(k: &str) -> bool {
    const AWAL: [&str; 9] = ["rumah", "truk", "angkot", "pikap", "motor", "arah", "batas", "iklan", "umbul"];
    const NAMA: [&str; 24] = [
        "limas",
        "musholla",
        "warung",
        "ikan",
        "ronda",
        "tpi",
        "tenda",
        "gapura",
        "dump",
        "gerobak",
        "ekska",
        "jukungD",
        "spanduk",
        "pita",
        "orangan",
        "gang",
        "evakuasi",
        "ombak",
        "namakali",
        "larangberhenti",
        "tebing",
        "parkir",
        "proyek",
        "lampu",
    ];
    AWAL.iter().any(|a| k.starts_with(a)) || NAMA.contains(&k)
}
/// Every point of the mesh that is as high as a bumper, no further apart than RAPAT.
pub fn raba(v: &[f64], i: &[u32], pita: V2, mut di: impl FnMut(V3)) {
    for t in i.chunks_exact(3) {
        let p = [0, 1, 2].map(|k| [0, 1, 2].map(|j| v[t[k] as usize * 10 + j]));
        let z = p.map(|q| q[2]);
        if z.iter().all(|z| *z < pita[0]) || z.iter().all(|z| *z > pita[1]) {
            continue;
        }
        let (a, b) = (sub(p[1], p[0]), sub(p[2], p[0]));
        let n = (max(max(hypot(&a), hypot(&b)), hypot(&sub(a, b))) / RAPAT).ceil().clamp(1.0, 400.0) as usize;
        for j in 0..=n {
            for k in 0..=n - j {
                let q = add(p[0], add(mul(a, j as f64 / n as f64), mul(b, k as f64 / n as f64)));
                if q[2] >= pita[0] && q[2] <= pita[1] {
                    di(q);
                }
            }
        }
    }
}
/// The cylinders of a mesh, ten numbers a corner.
pub fn tapak(v: &[f64], i: &[u32], pita: V2) -> Vec<Kaki> {
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    raba(v, i, pita, |q| {
        for k in 0..2 {
            lo[k] = min(lo[k], q[k]);
            hi[k] = max(hi[k], q[k]);
        }
    });
    if lo[0] > hi[0] {
        return vec![];
    }
    let n = [0, 1].map(|k| ((hi[k] - lo[k]) / SEL) as usize + 1);
    // the squares begin at its edge, or a thin wall could fall on the line between two of them
    let mut sel = vec![[f64::MAX, f64::MAX, f64::MIN, f64::MIN]; n[0] * n[1]];
    raba(v, i, pita, |q| {
        let [x, y] = [0, 1].map(|k| (((q[k] - lo[k]) / SEL) as usize).min(n[k] - 1));
        let s = &mut sel[y * n[0] + x];
        *s = [min(s[0], q[0]), min(s[1], q[1]), max(s[2], q[0]), max(s[3], q[1])];
    });
    let atap = v.chunks_exact(10).map(|c| c[2]).fold(pita[1], max);
    let isi = |x: usize, y: usize| sel[y * n[0] + x][0] <= sel[y * n[0] + x][2];
    let mut o = vec![];
    for y in 0..n[1] {
        for x in 0..n[0] {
            // nothing gets as far as the inside
            let dalam = x > 0 && y > 0 && x + 1 < n[0] && y + 1 < n[1] && isi(x - 1, y) && isi(x + 1, y) && isi(x, y - 1) && isi(x, y + 1);
            if !isi(x, y) || dalam {
                continue;
            }
            let s = sel[y * n[0] + x];
            o.push([(s[0] + s[2]) / 2.0, (s[1] + s[3]) / 2.0, max(TIPIS, max(s[2] - s[0], s[3] - s[1]) / 2.0), atap]);
        }
    }
    o
}
/// The cylinders of a thing where it stands: place, size and turn as in its instance.
pub fn pasang(kaki: &[Kaki], [x, y, z]: V3, k: f64, turn: f64) -> impl Iterator<Item = Batang> + '_ {
    let (c, s) = (cos(turn), sin(turn));
    kaki.iter().map(move |q| [x + k * (q[0] * c - q[1] * s), y + k * (q[0] * s + q[1] * c), q[2] * k, z + q[3] * k, q[2] * k])
}
