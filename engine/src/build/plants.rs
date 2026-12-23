//! Plants grown by code: grass blade by blade, shrubs and trees bough by bough. The leaves are small pictures of real sprays hung on the twigs, the far ones a picture of the whole plant.
#![allow(non_snake_case)]
use crate::build::kit::{Dadu, Mesh, dice};
use crate::build::leaves::{SPRAY, WHOLE};
use crate::math::*;

const PX: f64 = 1.0 / 2048.0;
// ---------- grass
/// A tuft of blades: count, height, how far the roots spread, how far the tips lean out, half width, kind (6 straw, 6.05 bunch, 6.25 green).
#[derive(Clone, Copy)]
pub struct Rumpun {
    pub n: usize,
    pub high: f64,
    pub low: f64,
    pub root: f64,
    pub lean: f64,
    pub w: f64,
    pub kind: f64,
    pub rows: usize,
    pub flat: f64,
    pub fat: f64,
}
const RUMPUN: Rumpun = Rumpun { n: 0, high: 0.0, low: 0.45, root: 0.0, lean: 0.0, w: 0.0, kind: 6.0, rows: 3, flat: 0.0, fat: 1.0 };
pub fn tuft(seed: usize, o: Rumpun) -> Mesh {
    let Rumpun { n, high, low, root, lean, w, kind, rows, flat, fat } = o;
    let r = dice(seed);
    let m = Mesh::new();
    for _ in 0..n {
        let a = r.r() * 6.283;
        let q = r.r().sqrt() * root;
        let x = cos(a) * q;
        let y = sin(a) * q;
        let da = a + r.antara(-1.1, 1.1);
        let h = high * r.antara(low, 1.0);
        let L = lean * r.antara(0.35, 1.0) * (0.4 + (0.8 * q) / max(root, 0.01));
        let (dx, dy) = (cos(da), sin(da));
        let id = r.r();
        let ww = w * fat * r.antara(0.75, 1.25);
        let mut row: Vec<Vec<usize>> = vec![];
        for i in 0..=rows {
            let t = i as f64 / rows as f64;
            let out = L * (t * t * 0.85 + t * 0.15);
            let z = h * (t - flat * t * t * 0.55);
            let px = x + dx * out;
            let py = y + dy * out;
            let sl = (L * (1.7 * t + 0.15)) / h;
            let n = nrm([-dx, -dy, sl * 0.8 + 0.2]);
            let T = [-n[1], n[0]];
            let l = nz(hypot(&T), 1.0);
            let k = ww * (if i == rows { 0.0 } else { 1.0 - 0.35 * t });
            if i == rows {
                row.push(vec![m.add([px, py, z], n, [1.0, id, kind, k])]);
            } else {
                row.push([-1.0, 1.0].map(|s| m.add([px + (T[0] / l) * k * s, py + (T[1] / l) * k * s, z], n, [t, id, kind, k * s])).to_vec());
            }
        }
        for i in 0..rows {
            let (p, q) = (&row[i], &row[i + 1]);
            if q.len() == 1 {
                m.tri(p[0], p[1], q[0]);
            } else {
                m.quad(p[0], p[1], q[1], q[0]);
            }
        }
    }
    m
}
// ---------- trees and shrubs
/// How a plant grows. sheet: which picture sheet, m: metres to one width of the sheet, bark: which layer.
pub struct Jenis {
    twist: f64,
    lift: f64,
    foot: f64,
    wind: [f64; 2],
    tilt: f64,
    splay: f64,
    card: f64,
    sheet: usize,
    bark: f64,
    m: f64,
    high: f64,
    stems: usize,
    trunk: f64,
    rad: f64,
    depth: usize,
    clear: &'static [f64],
    kids: &'static [f64],
    spread: &'static [f64],
    ratio: f64,
    leafy: usize,
    cards: usize,
}
struct Dahan {
    P: Vec<V3>,
    R: Vec<f64>,
    lvl: usize,
}
struct Ujung {
    p: V3,
    d: V3,
}
struct Tumbuh<'a> {
    o: &'a Jenis,
    r: Dadu,
    limbs: Vec<Dahan>,
    tips: Vec<Ujung>,
}
impl Tumbuh<'_> {
    #[allow(clippy::too_many_arguments)]
    fn bough(&mut self, p: V3, d: V3, len: f64, rad: f64, lvl: usize, bend: V3) {
        let o = self.o;
        let seg = 3usize.max(round(len / (o.high * 0.075)) as usize);
        let segf = seg as f64;
        let mut P = vec![p];
        let mut R = vec![rad];
        let mut q = p;
        let mut v = nrm(d);
        for i in 1..=seg {
            let t = i as f64 / segf;
            let k = o.twist * (if lvl != 0 { 1.25 } else { 1.0 });
            let r = &self.r;
            v = nrm([
                v[0] + r.antara(-k, k) + bend[0],
                v[1] + r.antara(-k, k) + bend[1],
                v[2] + r.antara(-k, k) * 0.7 + (if lvl != 0 { o.lift } else { 0.0 }) + bend[2],
            ]);
            q = [0, 1, 2].map(|j| q[j] + (v[j] * len) / segf);
            if q[2] < 0.02 && lvl != 0 {
                q[2] = 0.02 + r.r() * 0.05;
            }
            P.push(q);
            R.push(rad * (1.0 - 0.62 * t));
            if lvl < o.depth && t > o.clear[lvl] {
                let c = if lvl == 0 { o.kids[0] / (segf * (1.0 - o.clear[0])) } else { o.kids[lvl] / (segf * (1.0 - o.clear[lvl])) };
                let m = (c + self.r.r()).floor() as usize;
                for _ in 0..m {
                    let r = &self.r;
                    let az = r.r() * 6.283;
                    let w = nrm(cross(v, if v[2].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }));
                    let z = cross(v, w);
                    let sp = o.spread[lvl] * r.antara(0.75, 1.25);
                    let dd = [0, 1, 2].map(|j| v[j] * cos(sp) + (w[j] * cos(az) + z[j] * sin(az)) * sin(sp));
                    let l = len * o.ratio * r.antara(0.7, 1.15) * (1.0 - 0.35 * t * (if lvl != 0 { 0.0 } else { 1.0 }));
                    self.bough(q, dd, l, rad * (1.0 - 0.62 * t) * 0.62, lvl + 1, [0.0; 3]);
                }
            }
            if lvl >= o.leafy && t > 0.25 {
                self.tips.push(Ujung { p: q, d: v });
            }
        }
        self.limbs.push(Dahan { P, R, lvl });
    }
}
fn grow(seed: usize, o: &Jenis) -> (Vec<Dahan>, Vec<Ujung>) {
    let mut g = Tumbuh { o, r: dice(seed), limbs: vec![], tips: vec![] };
    for s in 0..o.stems {
        let r = &g.r;
        let a = (s as f64 / o.stems as f64) * 6.283 + r.r() * 1.2;
        let l = if o.stems > 1 { o.splay * r.antara(0.5, 1.1) } else { o.tilt };
        let p = [cos(a) * o.foot * r.r(), sin(a) * o.foot * r.r(), -0.06];
        let d = [cos(a) * l + o.wind[0], sin(a) * l + o.wind[1], 1.0];
        let len = o.high * o.trunk * r.antara(0.85, 1.1);
        g.bough(p, d, len, o.rad, 0, [o.wind[0] * 0.05, o.wind[1] * 0.05, 0.0]);
    }
    // the crown is as high as it should be
    let mut top = 0.0;
    for t in &g.tips {
        top = max(top, t.p[2]);
    }
    let k = (o.high * 0.94) / top;
    for l in &mut g.limbs {
        for p in &mut l.P {
            *p = p.map(|x| x * k);
        }
    }
    for t in &mut g.tips {
        t.p = t.p.map(|x| x * k);
    }
    (g.limbs, g.tips)
}
fn plant(seed: usize, o: &Jenis, cards: usize, fine: f64) -> Mesh {
    let (limbs, tips) = grow(seed, o);
    let r = dice(seed + 99);
    let m = Mesh::new();
    let S = SPRAY[o.sheet];
    let (mut cx, mut cy, mut cz) = (0.0, 0.0, 0.0);
    for t in &tips {
        cx += t.p[0];
        cy += t.p[1];
        cz += t.p[2];
    }
    let banyak = tips.len() as f64;
    cx /= banyak;
    cy /= banyak;
    cz = (cz / banyak) * 0.82;
    for l in &limbs {
        if fine < 1.0 && l.lvl > (if o.stems > 1 { 0 } else { 1 }) {
            continue;
        }
        let g = match l.lvl {
            0 => round(mix(5.0, 8.0, fine)) as usize,
            1 => mix(3.0, 5.0, fine) as usize,
            _ => 3,
        };
        let ada = |i: &usize| fine >= 1.0 || i % 2 == 0 || *i == l.P.len() - 1;
        let P: Vec<V3> = (0..l.P.len()).filter(ada).map(|i| l.P[i]).collect();
        let R: Vec<f64> = (0..l.P.len()).filter(ada).map(|i| l.R[i]).collect();
        let mut len = 0.0;
        let Z: Vec<f64> = (0..P.len())
            .map(|i| {
                if i != 0 {
                    len += hypot(&[P[i][0] - P[i - 1][0], P[i][1] - P[i - 1][1], P[i][2] - P[i - 1][2]]);
                    len
                } else {
                    0.0
                }
            })
            .collect();
        let round_ = max(1.0, round(l.R[0] * 8.0));
        m.tube(&P, &R, g, |i: usize, j: usize| [(j as f64 / g as f64) * round_, Z[i] * 0.55, 20.0 + o.bark, max(P[i][2], 0.05)], false);
    }
    let step = banyak / cards as f64;
    for c in 0..cards {
        let t = &tips[(tips.len() - 1).min(((c as f64 + r.r()) * step).floor() as usize)];
        let s = S[(r.r() * S.len() as f64).floor() as usize];
        let big = if fine < 1.0 { 1.45 } else { 1.0 };
        let w = s[2] * PX * o.m * big * o.card;
        let h = s[3] * PX * o.m * big * o.card;
        let v = nrm([
            t.d[0] + r.antara(-0.7, 0.7) + (t.p[0] - cx) * 0.25,
            t.d[1] + r.antara(-0.7, 0.7) + (t.p[1] - cy) * 0.25,
            t.d[2] * 0.6 + r.antara(-0.45, 0.6),
        ]);
        let q = nrm([r.antara(-1.0, 1.0), r.antara(-1.0, 1.0), r.antara(-0.35, 1.0)]);
        let u = nrm(cross(v, q));
        let f = cross(u, v);
        let C = nrm([t.p[0] - cx, t.p[1] - cy, (t.p[2] - cz) * 1.1 + 0.15]);
        let b = [0, 1, 2].map(|j| t.p[j] - v[j] * h * 0.18);
        let bow = h * 0.16 * (if r.r() < 0.5 { -1.0 } else { 1.0 });
        let at = |a: f64, e: f64| {
            let y = e * h;
            let z = bow * (e - 0.5) * (e - 0.5) * 4.0 - bow;
            [0, 1, 2].map(|j| b[j] + u[j] * a + v[j] * y + f[j] * z)
        };
        let uv = |a: f64, e: f64| [(s[0] + (if a > 0.0 { s[2] } else { 0.0 })) * PX, (s[1] + s[3] * (1.0 - e)) * PX];
        let cut: &[f64] = if fine < 1.0 { &[0.0, 1.0] } else { &[0.0, 0.5, 1.0] };
        let mut id = vec![];
        for &e in cut {
            for a in [-w / 2.0, w / 2.0] {
                let p = at(a, e);
                let n = nrm([p[0] - cx, p[1] - cy, (p[2] - cz) * 1.1 + 0.12]);
                let [s, t] = uv(a, e);
                id.push(m.add(p, [0, 1, 2].map(|j| n[j] * 0.8 + C[j] * 0.2), [s, t, 10.0 + o.sheet as f64, max(p[2], 0.05)]));
            }
        }
        for i in 0..cut.len() - 1 {
            m.quad(id[i * 2], id[i * 2 + 1], id[i * 2 + 3], id[i * 2 + 2]);
        }
    }
    m
}
fn whole(k: &str) -> Mesh {
    let m = Mesh::new();
    for i in 0..3 {
        let name = format!("{k}_{i}");
        let [l, u0, v0, u1, v1, x0, x1, z1] = WHOLE.iter().find(|q| q.0 == name).unwrap().1;
        let a = (i as f64 * PI) / 3.0;
        let (c, s) = (cos(a), sin(a));
        let id = [[x0, 0.0], [x1, 0.0], [x1, 1.0], [x0, 1.0]].map(|[x, t]| {
            m.add(
                [x * c, x * s, z1 * t],
                nrm([x * c, x * s, z1 * (t - 0.4)]),
                [(if x == x0 { u0 } else { u1 }) * PX, mix(v1, v0, t) * PX, 10.0 + l, max(z1 * t, 0.05)],
            )
        });
        m.quad(id[0], id[1], id[2], id[3]);
    }
    m
}
#[rustfmt::skip]
pub const KINDS: [(&str, Jenis); 11] = [
    ("tree1", Jenis { twist: 0.16, lift: 0.03, foot: 0.02, wind: [0.0,0.0], tilt: 0.22, splay: 0.6, card: 1.0, sheet: 0, bark: 8.0, m: 22.2, high: 8.8, stems: 1, trunk: 0.62, rad: 0.21, depth: 3, clear: &[0.28, 0.22, 0.2], kids: &[8.0, 5.0, 4.0], spread: &[0.85, 0.8, 0.75], ratio: 0.56, leafy: 2, cards: 470 }),
    ("tree2", Jenis { twist: 0.16, lift: 0.03, foot: 0.02, wind: [0.1,-0.25], tilt: 0.4, splay: 0.6, card: 1.0, sheet: 1, bark: 10.0, m: 25.0, high: 6.6, stems: 1, trunk: 0.62, rad: 0.17, depth: 3, clear: &[0.22, 0.2, 0.2], kids: &[8.0, 5.0, 4.0], spread: &[0.95, 0.85, 0.8], ratio: 0.62, leafy: 2, cards: 380 }),
    ("tree3", Jenis { twist: 0.16, lift: 0.03, foot: 0.02, wind: [0.0,0.0], tilt: 0.12, splay: 0.35, card: 1.0, sheet: 1, bark: 12.0, m: 27.6, high: 4.7, stems: 2, trunk: 0.6, rad: 0.11, depth: 3, clear: &[0.2, 0.2, 0.2], kids: &[7.0, 5.0, 3.0], spread: &[0.9, 0.8, 0.8], ratio: 0.6, leafy: 2, cards: 330 }),
    ("tree4", Jenis { twist: 0.16, lift: 0.03, foot: 0.02, wind: [0.0,-0.12], tilt: 0.25, splay: 0.6, card: 1.0, sheet: 2, bark: 14.0, m: 24.0, high: 9.6, stems: 1, trunk: 0.7, rad: 0.19, depth: 3, clear: &[0.3, 0.22, 0.2], kids: &[10.0, 5.0, 4.0], spread: &[0.8, 0.75, 0.75], ratio: 0.48, leafy: 2, cards: 470 }),
    ("tree5", Jenis { twist: 0.16, lift: 0.03, foot: 0.02, wind: [0.0,0.0], tilt: 0.15, splay: 0.6, card: 1.0, sheet: 3, bark: 16.0, m: 24.0, high: 12.8, stems: 1, trunk: 0.58, rad: 0.3, depth: 3, clear: &[0.3, 0.2, 0.2], kids: &[9.0, 6.0, 4.0], spread: &[0.95, 0.85, 0.75], ratio: 0.64, leafy: 2, cards: 560 }),
    ("shrub1", Jenis { twist: 0.16, lift: 0.03, foot: 0.16, wind: [0.0,0.0], tilt: 0.12, splay: 0.85, card: 1.0, sheet: 4, bark: 17.0, m: 13.6, high: 1.98, stems: 8, trunk: 0.62, rad: 0.024, depth: 2, clear: &[0.2, 0.15], kids: &[4.0, 3.0], spread: &[0.7, 0.7], ratio: 0.55, leafy: 1, cards: 165 }),
    ("shrub2", Jenis { twist: 0.16, lift: 0.03, foot: 0.12, wind: [0.0,0.0], tilt: 0.12, splay: 0.75, card: 1.0, sheet: 4, bark: 17.0, m: 13.6, high: 1.52, stems: 7, trunk: 0.66, rad: 0.02, depth: 2, clear: &[0.2, 0.15], kids: &[4.0, 3.0], spread: &[0.7, 0.7], ratio: 0.5, leafy: 1, cards: 140 }),
    ("shrub3", Jenis { twist: 0.16, lift: 0.03, foot: 0.1, wind: [0.0,0.0], tilt: 0.12, splay: 0.6, card: 1.0, sheet: 4, bark: 17.0, m: 13.6, high: 1.35, stems: 6, trunk: 0.7, rad: 0.018, depth: 2, clear: &[0.2, 0.15], kids: &[4.0, 2.0], spread: &[0.65, 0.7], ratio: 0.5, leafy: 1, cards: 105 }),
    ("shrub4", Jenis { twist: 0.16, lift: 0.03, foot: 0.1, wind: [0.0,0.0], tilt: 0.12, splay: 0.55, card: 1.0, sheet: 5, bark: 18.0, m: 10.8, high: 1.44, stems: 7, trunk: 0.7, rad: 0.016, depth: 2, clear: &[0.2, 0.15], kids: &[4.0, 2.0], spread: &[0.6, 0.7], ratio: 0.5, leafy: 1, cards: 130 }),
    ("shrub5", Jenis { twist: 0.16, lift: 0.03, foot: 0.08, wind: [0.0,0.0], tilt: 0.12, splay: 0.55, card: 1.0, sheet: 5, bark: 18.0, m: 10.8, high: 1.06, stems: 6, trunk: 0.7, rad: 0.013, depth: 2, clear: &[0.2, 0.15], kids: &[3.0, 2.0], spread: &[0.6, 0.7], ratio: 0.5, leafy: 1, cards: 95 }),
    ("shrub6", Jenis { twist: 0.16, lift: 0.03, foot: 0.06, wind: [0.0,0.0], tilt: 0.12, splay: 0.45, card: 1.0, sheet: 5, bark: 18.0, m: 10.8, high: 1.04, stems: 5, trunk: 0.75, rad: 0.011, depth: 2, clear: &[0.2, 0.15], kids: &[3.0, 2.0], spread: &[0.55, 0.7], ratio: 0.45, leafy: 1, cards: 58 }),
];
pub fn plants(mut put: impl FnMut(&str, Mesh)) {
    let mut i = 0;
    for (k, o) in &KINDS {
        i += 1;
        put(k, plant(i * 911, o, o.cards, 1.0));
        put(&format!("{k}1"), plant(i * 911, o, round(o.cards as f64 * 0.42) as usize, 0.4));
        put(&format!("{k}2"), whole(k));
    }
    for (k, [l, u0, v0, u1, v1, x0, x1, z1]) in WHOLE {
        let m = Mesh::new();
        let w = max(-x0, x1);
        let id = [[x0, 0.0], [x1, 0.0], [x1, 1.0], [x0, 1.0]].map(|[x, t]| {
            m.add([x, 0.0, z1 * t], [(x / w) * 0.9, t * 1.4 - 0.4, 0.0], [(if x == x0 { u0 } else { u1 }) * PX, mix(v1, v0, t) * PX, 40.0 + l, t])
        });
        m.quad(id[0], id[1], id[2], id[3]);
        put(&format!("far_{k}"), m);
    }
    #[rustfmt::skip]
    let G = [
        ("gA", Rumpun { n: 48, high: 0.36, root: 0.16, lean: 0.24, w: 0.005, ..RUMPUN }, 9, 1),
        ("gB", Rumpun { n: 62, high: 0.7, low: 0.4, root: 0.17, lean: 0.3, w: 0.0042, rows: 3, ..RUMPUN }, 11, 1),
        ("gC", Rumpun { n: 44, high: 0.1, root: 0.3, lean: 0.3, w: 0.0042, flat: 0.5, ..RUMPUN }, 8, 2),
        ("gD", Rumpun { n: 34, high: 0.16, root: 0.12, lean: 0.22, w: 0.0085, kind: 6.25, ..RUMPUN }, 7, 1),
        ("gE", Rumpun { n: 220, high: 1.03, low: 0.35, root: 0.22, lean: 0.72, w: 0.0045, kind: 6.05, rows: 4, flat: 0.35, ..RUMPUN }, 36, 8),
    ];
    for (k, o, a, b) in G {
        i += 1;
        let e = k == "gE";
        put(k, tuft(i * 37, o));
        put(&format!("{k}1"), tuft(i * 37, Rumpun { n: a, rows: 2, fat: 2.6, ..o }));
        put(&format!("{k}2"), tuft(i * 37, Rumpun { n: b.max(if e { 14 } else { 3 }), rows: if e { 2 } else { 1 }, fat: 5.0, ..o }));
    }
}
