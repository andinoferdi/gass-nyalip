//! The person at the wheel in a crash. The body is a handful of points held apart by rods, as in the fall of Low Sun: every joint has a muscle of its own that pulls toward an aim of its own, tight at a blow and slack between blows, and what it gives to a limb it takes from what the limb hangs on.
//! Here he sits in a car: the seat carries him, belts hold him back as hard as webbing can and no harder, and wheel, dash, door, roof and glass are in his way. He starts with the speed the car had before the blow.
use crate::chassis::{ID, M4, about, xp};
use crate::math::*;
use crate::mobil::Ukuran;
use crate::rusak::Rusak;

/// The points, left before right: hips, shoulders, neck, head, knees, ankles, toes, elbows, wrists, fingers.
pub const TITIK: usize = 18;
pub const HL: usize = 0;
pub const HR: usize = 1;
pub const SL: usize = 2;
pub const SR: usize = 3;
pub const N: usize = 4;
pub const D: usize = 5;
pub const K: usize = 6;
pub const A: usize = 8;
pub const B: usize = 10;
pub const E: usize = 12;
pub const W: usize = 14;
pub const T: usize = 16;
/// Kilograms, by the shares of de Leva 1996 on a man of 70 kg, each part's weight laid on the joints at its ends.
const KG: [f64; TITIK] = [13.0, 13.0, 6.8, 6.8, 3.8, 5.0, 6.0, 6.0, 1.8, 1.8, 0.6, 0.6, 1.7, 1.7, 0.7, 0.7, 0.3, 0.3];
const JARI: [f64; TITIK] = [0.09, 0.09, 0.085, 0.085, 0.06, 0.105, 0.06, 0.06, 0.045, 0.045, 0.035, 0.035, 0.045, 0.045, 0.035, 0.035, 0.03, 0.03];
/// How far the back of the seat leans.
pub const REBAH: f64 = 0.30;
/// Where his hands lie on the wheel, from its right: a little above a quarter to three.
const GENGGAM: V2 = [PI - 0.3, 0.3];
/// The middle of the rim.
const LINGKAR: f64 = 0.183;
/// The strongest pull of a joint (Nm), how much it brakes without any pull, and how far off its aim it pulls with all it has (rad).
const PINGGUL: V3 = [280.0, 10.0, 0.6];
const LUTUT: V3 = [180.0, 4.0, 0.6];
const BAHU: V3 = [85.0, 3.6, 0.7];
const SIKU: V3 = [55.0, 1.1, 0.7];
const LEHER: V3 = [45.0, 3.0, 0.5];
const PINGGANG: V3 = [220.0, 16.0, 0.6];
/// What webbing gives before it stretches, m/s2 of what it holds: over the lap, over the chest.
const SABUK: V2 = [480.0, 300.0];

/// Low in the car, by how high it is.
fn lantai(u: &Ukuran) -> f64 {
    0.155 * u.atap + 0.03
}
/// Ahead of the back of the seat, and up along it.
fn sandar() -> [V3; 2] {
    [[0.0, cos(REBAH), sin(REBAH)], [0.0, -sin(REBAH), cos(REBAH)]]
}
/// A place on the rim, a: angle from its right, turned as far as it takes his hands along.
fn pelek(u: &Ukuran, a: f64, putar: f64) -> V3 {
    let a = a - genggaman(putar);
    let (c, s) = (cos(a) * LINGKAR, sin(a) * LINGKAR);
    [u.stir[0] + c, u.stir[1] + s * sin(u.rebah), u.stir[2] + s * cos(u.rebah)]
}
/// The elbow of an arm of lengths a and b from s to w, on the side of `to`.
fn siku(s: V3, w: V3, a: f64, b: f64, to: V3) -> V3 {
    let d = sub(w, s);
    let l = min(hypot(&d), (a + b) * 0.999);
    let n = nrm(d);
    let x = (a * a - b * b + l * l) / (2.0 * l);
    let o = nrm(sub(to, mul(n, dot(to, n))));
    add(s, add(mul(n, x), mul(o, max(0.0, a * a - x * x).sqrt())))
}
/// The same for one of his arms: 0 the left, 1 the right.
pub fn sikut(k: usize, s: V3, w: V3) -> V3 {
    siku(s, w, 0.265, 0.25, [if k == 0 { -0.55 } else { 0.55 }, -0.1, -1.0])
}
/// How far the rim takes his hands along: past a third of a radian it slips through them, his arms are no longer than that.
fn genggaman(putar: f64) -> f64 {
    clamp(putar, -0.34, 0.34)
}
/// What moves with his hands when the wheel is turned.
pub fn ikut(u: &Ukuran, putar: f64) -> M4 {
    about(u.stir, [0.0, -cos(u.rebah), sin(u.rebah)], -genggaman(putar))
}
/// How he sits, seen from the car. putar: how far the wheel is turned.
pub fn duduk(u: &Ukuran, putar: f64) -> [V3; TITIK] {
    let h = u.pinggul;
    let [maju, naik] = sandar();
    let mut p = [[0.0; 3]; TITIK];
    p[N] = add(h, mul(naik, 0.5));
    p[D] = add(p[N], [0.0, 0.045, 0.165]);
    for k in 0..2 {
        let x = if k == 0 { -1.0 } else { 1.0 };
        p[HL + k] = add(h, [0.088 * x, 0.0, 0.0]);
        p[SL + k] = add(add(h, mul(naik, 0.43)), add(mul(maju, 0.02), [0.178 * x, 0.0, 0.0]));
        let lutut = add(h, [0.15 * x, 0.385, 0.10]);
        let z = lantai(u) + 0.09;
        let turun = min(0.39, lutut[2] - z);
        p[K + k] = lutut;
        p[A + k] = [lutut[0] - 0.03 * x, lutut[1] + max(0.0, 0.16 - turun * turun).sqrt(), lutut[2] - turun];
        p[B + k] = add(p[A + k], [0.0, 0.13, 0.05]);
        let t = pelek(u, GENGGAM[k], 0.0);
        let dari = nrm(sub(add(p[SL + k], [0.05 * x, 0.1, -0.35]), t));
        // the palm lies against the outside of the rim
        let keluar = mul(sub(t, u.stir), 0.03 / LINGKAR);
        let w = add(add(t, keluar), add(mul(dari, 0.085), mul([0.0, -cos(u.rebah), sin(u.rebah)], 0.02)));
        let ikut = ikut(u, putar);
        p[T + k] = xp(&ikut, t);
        p[W + k] = xp(&ikut, w);
        // when the rim is far the shoulder goes with the hand
        let d = sub(p[W + k], p[SL + k]);
        let l = hypot(&d);
        p[SL + k] = add(p[SL + k], mul(d, max(0.0, 1.0 - 0.505 / l)));
        p[E + k] = sikut(k, p[SL + k], p[W + k]);
    }
    p
}
fn tengah(a: V3, b: V3) -> V3 {
    mul(add(a, b), 0.5)
}
/// Right, ahead and up of hips and of chest.
fn rangka(x: &[V3; TITIK]) -> [[V3; 3]; 2] {
    let (h, s) = (tengah(x[HL], x[HR]), tengah(x[SL], x[SR]));
    let up = nrm(sub(s, h));
    [sub(x[HR], x[HL]), sub(x[SR], x[SL])].map(|r| {
        let r = nrm(sub(r, mul(up, dot(r, up))));
        [r, cross(up, r), up]
    })
}
/// What takes the frame a at p to the frame b at q.
fn alih(a: &[V3; 3], p: V3, b: &[V3; 3], q: V3) -> M4 {
    let mut m = ID;
    for i in 0..3 {
        // where the car's axis i goes
        let e = dari(b, [a[0][i], a[1][i], a[2][i]]);
        m[i * 4..i * 4 + 3].copy_from_slice(&e);
    }
    let o = sub(q, xp(&m, p));
    m[12..15].copy_from_slice(&o);
    m
}
/// How the hips have moved since he sat like `a`, how the chest has, and how the head has.
pub fn pindah_pinggul(a: &[V3; TITIK], b: &[V3; TITIK]) -> M4 {
    alih(&rangka(a)[0], tengah(a[HL], a[HR]), &rangka(b)[0], tengah(b[HL], b[HR]))
}
pub fn pindah(a: &[V3; TITIK], b: &[V3; TITIK]) -> M4 {
    alih(&rangka(a)[1], a[N], &rangka(b)[1], b[N])
}
pub fn pindah_kepala(a: &[V3; TITIK], b: &[V3; TITIK]) -> M4 {
    let f = |q: &[V3; TITIK]| {
        let up = nrm(sub(q[D], q[N]));
        let r = rangka(q)[1][0];
        let r = nrm(sub(r, mul(up, dot(r, up))));
        [r, cross(up, r), up]
    };
    alih(&f(a), a[N], &f(b), b[N])
}
fn dari(a: &[V3; 3], d: V3) -> V3 {
    [0, 1, 2].map(|i| a[0][i] * d[0] + a[1][i] * d[1] + a[2][i] * d[2])
}
fn ke(a: &[V3; 3], d: V3) -> V3 {
    a.map(|q| dot(q, d))
}
/// The way a joint's limb x points once the limb before it has swung from n to u by the shortest way.
fn bawa(n: V3, u: V3, x: V3) -> V3 {
    let c = cross(n, u);
    let d = 1.0 + dot(n, u);
    if d < 0.02 {
        return x;
    }
    let y = cross(c, x);
    add(add(x, y), mul(cross(c, y), 1.0 / d))
}
/// A knock he takes: which point, how hard, m/s.
pub type Ketuk = (usize, f64);
#[derive(Clone)]
pub struct Tubuh {
    u: &'static Ukuran,
    /// In the world.
    x: [V3; TITIK],
    v: [V3; TITIK],
    /// As the car sees them.
    pub q: [V3; TITIK],
    /// What the joints aim at: thigh and shin seen from the hips, upper arm, forearm and head from the chest.
    niat: [[V3; 2]; 4],
    kepala: V3,
    batang: Vec<(usize, usize, f64, f64)>,
    jarak: Vec<(usize, usize, f64)>,
    sabuk: f64,
    genggam: [bool; 2],
    pub tegang: f64,
    /// 1 awake, 0 out.
    pub sadar: f64,
    t: f64,
    lama: V3,
    pub ketuk: Vec<Ketuk>,
    sejak: [f64; TITIK],
}
/// What a muscle did: its pull, how its limb turns, which way it points, how long it is.
struct Tarik {
    m: V3,
    w: V3,
    u: V3,
    r: V3,
    l2: f64,
}
impl Tubuh {
    /// v: how fast he goes, which is how fast the car went before it was struck.
    pub fn baru(u: &'static Ukuran, car: &M4, v: V3, putar: f64) -> Tubuh {
        let q = duduk(u, putar);
        let [p, d] = rangka(&q);
        let see = |f: &[V3; 3], a: usize, b: usize| ke(f, nrm(sub(q[b], q[a])));
        let panjang = |a: usize, b: usize| hypot(&sub(q[a], q[b]));
        let mut batang = vec![(HL, HR, 1.0), (SL, SR, 1.0), (N, SL, 1.0), (N, SR, 1.0), (N, D, 1.0), (N, HL, 0.10), (N, HR, 0.10)];
        let mut jarak = vec![(K, K + 1, 0.13), (A, A + 1, 0.11), (W, W + 1, 0.09), (E, E + 1, 0.28), (B, B + 1, 0.09)];
        for k in 0..2 {
            batang.extend([
                (SL + k, E + k, 1.0),
                (E + k, W + k, 1.0),
                (W + k, T + k, 1.0),
                (HL + k, K + k, 1.0),
                (K + k, A + k, 1.0),
                (A + k, B + k, 1.0),
            ]);
            batang.extend([(HL + k, SL, 0.08), (HL + k, SR, 0.08), (E + k, T + k, 0.12), (K + k, B + k, 0.15)]);
            jarak.extend([
                (SL + k, W + k, 0.20),
                (HL + k, A + k, 0.24),
                (SL + k, K + k, 0.20),
                (D, HL + k, 0.42),
                (D, K + k, 0.20),
                (D, W + k, 0.15),
            ]);
        }
        Tubuh {
            u,
            x: q.map(|p| xp(car, p)),
            v: [v; TITIK],
            niat: [
                [see(&p, HL, K), see(&p, K, A)],
                [see(&p, HR, K + 1), see(&p, K + 1, A + 1)],
                [see(&d, SL, E), see(&d, E, W)],
                [see(&d, SR, E + 1), see(&d, E + 1, W + 1)],
            ],
            kepala: see(&d, N, D),
            batang: batang.into_iter().map(|(a, b, k)| (a, b, panjang(a, b), k)).collect(),
            jarak,
            sabuk: Self::panjang_sabuk(u, &q).0 + 0.02,
            q,
            genggam: [true; 2],
            tegang: 1.0,
            sadar: 1.0,
            t: 0.0,
            lama: v,
            ketuk: vec![],
            sejak: [9.0; TITIK],
        }
    }
    /// The belt over his chest, from the pillar to the buckle: how long, and which way shortens it.
    fn panjang_sabuk(u: &Ukuran, q: &[V3; TITIK]) -> (f64, V3) {
        let h = u.pinggul;
        let c = add(add(mul(q[SR], 0.40), mul(q[SL], 0.15)), add(mul(q[HL], 0.30), mul(q[HR], 0.15)));
        let c = add(c, mul(rangka(q)[1][1], 0.10));
        let a = sub(c, [u.setengah[0] - 0.12, h[1] - 0.25, h[2] + 0.62]);
        let b = sub(c, [h[0] - 0.22, h[1] - 0.05, h[2] - 0.08]);
        (hypot(&a) + hypot(&b), add(nrm(a), nrm(b)))
    }
    /// Pulls the limb from p to q toward aim, as hard as s, and gives p the same turned the other way.
    fn sendi(&mut self, p: usize, q: usize, aim: V3, j: V3, s: f64, wp: V3, h: f64) -> Tarik {
        let r = sub(self.x[q], self.x[p]);
        let l2 = max(1e-6, dot(r, r));
        let u = mul(r, 1.0 / l2.sqrt());
        let w = mul(cross(r, sub(self.v[q], self.v[p])), 1.0 / l2);
        let e = cross(u, aim);
        let k = hypot(&e);
        let a = atan2(k, dot(u, aim));
        let d = sub(w, wp);
        let m = add(mul(e, j[0] * s * min(1.0, a / j[2]) / nz(k, 1.0)), mul(sub(d, mul(u, dot(d, u))), -j[1] * (0.5 + s)));
        let f = mul(cross(m, r), h / l2);
        self.v[q] = add(self.v[q], mul(f, 1.0 / KG[q]));
        self.v[p] = sub(self.v[p], mul(f, 1.0 / KG[p]));
        Tarik { m, w, u, r, l2 }
    }
    fn otot(&mut self, h: f64, car: &M4) {
        const BADAN: [usize; 5] = [HL, HR, SL, SR, N];
        let [p, d] = rangka(&self.x);
        // how the trunk moves as a whole
        let berat: f64 = BADAN.iter().map(|&i| KG[i]).sum();
        let sum = |f: &dyn Fn(usize) -> V3| BADAN.iter().fold([0.0; 3], |a, &i| add(a, mul(f(i), KG[i] / berat)));
        let (c, v) = (sum(&|i| self.x[i]), sum(&|i| self.v[i]));
        let mut l = [0.0; 3];
        let mut i6 = [1e-3, 1e-3, 1e-3, 0.0, 0.0, 0.0];
        for &i in &BADAN {
            let ([x, y, z], m) = (sub(self.x[i], c), KG[i]);
            l = add(l, mul(cross([x, y, z], sub(self.v[i], v)), m));
            for (o, q) in i6.iter_mut().zip([y * y + z * z, x * x + z * z, x * x + y * y, -x * y, -x * z, -y * z]) {
                *o += m * q;
            }
        }
        let [a, b, e, f, g, k] = i6;
        let (x, y, z) = ([a, f, g], [f, b, k], [g, k, e]);
        let (yz, zx, xy) = (cross(y, z), cross(z, x), cross(x, y));
        let det = 1.0 / dot(x, yz);
        let turn = |q: V3| [dot(q, yz) * det, dot(q, zx) * det, dot(q, xy) * det];
        let w = turn(l);
        let mut balik = [0.0; 3];
        let e = self.tegang;
        let mut give = |m: V3| balik = sub(balik, mul(m, h));
        // the back holds him upright against the seat
        let car_ = [[car[0], car[1], car[2]], [car[4], car[5], car[6]], [car[8], car[9], car[10]]];
        let tegak = dari(&car_, sandar()[1]);
        let s = (0.10 + 0.55 * e) * (0.25 + 0.75 * self.sadar);
        let miring = cross(p[2], tegak);
        let m = add(mul(miring, PINGGANG[0] * s / max(0.35, hypot(&miring))), mul(w, -PINGGANG[1] * 0.4));
        give(mul(m, -1.0));
        // the head: held up as long as he is awake
        let s = (0.16 + 0.75 * e) * self.sadar * self.sadar + 0.03;
        let t = self.sendi(N, D, dari(&d, self.kepala), LEHER, s, w, h);
        give(t.m);
        for k in 0..2 {
            // legs brace against the floor, arms against the wheel
            let s = (0.10 + 0.55 * e) * (0.2 + 0.8 * self.sadar);
            let [n0, n1] = self.niat[k].map(|n| dari(&p, n));
            self.dua(HL + k, K + k, A + k, n0, n1, [PINGGUL, LUTUT], s, w, h, &mut give);
            let s = if self.genggam[k] { 0.12 + 0.60 * e } else { (0.05 + 0.20 * e) * self.sadar };
            let [mut n0, mut n1] = self.niat[2 + k].map(|n| dari(&d, n));
            if !self.genggam[k] {
                // once off the wheel they hang down on him
                let x = if k == 0 { -1.0 } else { 1.0 };
                (n0, n1) = (dari(&d, nrm([0.25 * x, 0.35, -0.9])), dari(&d, nrm([-0.3 * x, 0.9, -0.3])));
            }
            self.dua(SL + k, E + k, W + k, n0, n1, [BAHU, SIKU], s, w, h, &mut give);
        }
        let w = turn(balik);
        for i in BADAN {
            self.v[i] = add(self.v[i], cross(w, sub(self.x[i], c)));
        }
    }
    /// Both muscles of a limb: from p over q to o.
    #[allow(clippy::too_many_arguments)]
    fn dua(&mut self, p: usize, q: usize, o: usize, n0: V3, n1: V3, j: [V3; 2], s: f64, w: V3, h: f64, give: &mut impl FnMut(V3)) {
        let a = self.sendi(p, q, n0, j[0], s, w, h);
        give(a.m);
        let b = self.sendi(q, o, bawa(n0, a.u, n1), j[1], s, a.w, h);
        let f = mul(cross(b.m, a.r), h / a.l2);
        self.v[q] = sub(self.v[q], mul(f, 1.0 / KG[q]));
        self.v[p] = add(self.v[p], mul(f, 1.0 / KG[p]));
        give(mul(a.u, dot(b.m, a.u)));
    }
    /// On by h. car: where the car now is, v: how fast it goes, putar: how far the wheel is turned.
    pub fn langkah(&mut self, h: f64, car: &M4, v: V3, putar: f64, rusak: &Rusak) {
        self.t += h;
        // a blow draws everything tight, and it lets go again after it
        let g = hypot(&sub(v, self.lama)) / h;
        self.lama = v;
        self.tegang = if g > 60.0 { min(1.0, self.tegang + h / 0.05) } else { self.tegang * exp(-h / 0.35) };
        self.sadar = min(1.0, self.sadar + h * if self.t > 2.2 { 0.35 } else { 0.0 });
        self.otot(h, car);
        let ax = [[car[0], car[1], car[2]], [car[4], car[5], car[6]], [car[8], car[9], car[10]]];
        let o = [car[12], car[13], car[14]];
        let x0 = self.x;
        let mut q = [[0.0; 3]; TITIK];
        for i in 0..TITIK {
            self.v[i][2] -= 9.81 * h;
            q[i] = ke(&ax, sub(add(self.x[i], mul(self.v[i], h)), o));
        }
        let mut sentuh = [([0.0; 3], 0.0); TITIK];
        self.tahan(&mut q, h, rusak, putar, &mut sentuh);
        let most = 14.0;
        let badan = mul(add(self.v[HL], self.v[HR]), 0.5);
        for i in 0..TITIK {
            self.sejak[i] += h;
            // what it struck: how fast it came at that, seen from the car
            let (n, d) = sentuh[i];
            if d > 0.0 {
                let vn = -dot(sub(q[i], self.q[i]), n) / h;
                let come = max(vn, d / h * 0.5);
                if come > 1.6 && self.sejak[i] > 0.12 {
                    self.ketuk.push((i, come));
                    self.sejak[i] = 0.0;
                    if i == D && come > 5.0 {
                        self.sadar = min(self.sadar, clamp(1.6 - come / 7.0, 0.0, 1.0));
                    }
                }
            }
            self.x[i] = add(o, dari(&ax, q[i]));
            self.v[i] = mul(sub(self.x[i], x0[i]), 1.0 / h);
            // no limb outruns the body by more than a joint can take
            let e = sub(self.v[i], badan);
            let l = hypot(&e);
            if l > most {
                self.v[i] = add(badan, mul(e, most / l));
            }
        }
        self.q = q;
    }
    /// Everything that holds him or is in his way, as the car sees it.
    fn tahan(&mut self, q: &mut [V3; TITIK], h: f64, rusak: &Rusak, putar: f64, sentuh: &mut [(V3, f64); TITIK]) {
        const KALI: usize = 8;
        let u = self.u;
        let old = self.q;
        let hip = u.pinggul;
        let [maju, naik] = sandar();
        let [w, _] = u.setengah;
        // the dash comes toward him, but never so far that his legs have no room left
        let dash = max(rusak.geser([hip[0], u.kaca[0] - 0.1, 0.8]).0[1], -0.14);
        let stir = add(u.stir, mul(rusak.geser([u.stir[0], u.kaca[0] - 0.3, 0.8]).0, 0.7));
        let poros = [0.0, -cos(u.rebah), sin(u.rebah)];
        let atap = rusak.geser([hip[0], hip[1], u.atap]).0[2];
        let pintu = [-w, w].map(|x| rusak.geser([x, hip[1] + 0.1, hip[2] + 0.3]).0[0]);
        // the glass leans back from the dash to the roof
        let kaca = nrm([0.0, -(u.atap - 0.05 - u.kaca[1]), -0.79]);
        let lap = SABUK[0] * h * h / KALI as f64;
        let dada = SABUK[1] * h * h / KALI as f64;
        let mut dorong = |q: &mut [V3; TITIK], i: usize, n: V3, d: f64, k: f64, mu: f64| {
            q[i] = add(q[i], mul(n, d * k));
            // what rubs along it is held back
            let e = sub(q[i], old[i]);
            let t = sub(e, mul(n, dot(e, n)));
            let l = hypot(&t);
            if l > 1e-7 {
                q[i] = sub(q[i], mul(t, min(1.0, mu * d * k / l)));
            }
            if d > sentuh[i].1 {
                sentuh[i] = (n, d);
            }
        };
        for _ in 0..KALI {
            for &(a, b, l, k) in &self.batang {
                let d = sub(q[b], q[a]);
                let m = max(1e-6, hypot(&d));
                let (wa, wb) = (1.0 / KG[a], 1.0 / KG[b]);
                let f = mul(d, k * (m - l) / m / (wa + wb));
                q[a] = add(q[a], mul(f, wa));
                q[b] = sub(q[b], mul(f, wb));
            }
            for &(a, b, l) in &self.jarak {
                let d = sub(q[b], q[a]);
                let m = max(1e-6, hypot(&d));
                if m < l {
                    let (wa, wb) = (1.0 / KG[a], 1.0 / KG[b]);
                    let f = mul(d, 0.6 * (m - l) / m / (wa + wb));
                    q[a] = add(q[a], mul(f, wa));
                    q[b] = sub(q[b], mul(f, wb));
                }
            }
            self.engsel(q);
            // the lap belt holds his hips down and back, and the seat its sides
            for i in [HL, HR] {
                let rest = add(hip, [if i == HL { -0.088 } else { 0.088 }, 0.0, 0.0]);
                let e = sub(q[i], rest);
                q[i][1] -= clamp(e[1] - 0.015, 0.0, lap);
                q[i][2] -= clamp(e[2] - 0.025, 0.0, lap);
                q[i][0] -= clamp(e[0], -lap * 0.6, lap * 0.6) * step(0.05, e[0].abs());
            }
            let (l, g) = Self::panjang_sabuk(u, q);
            let lebih = l - self.sabuk;
            if lebih > 0.0 {
                let m = max(1e-6, hypot(&g));
                let t = mul(g, -min(lebih / m, dada) / m);
                for (i, k) in [(SR, 1.25), (SL, 0.7), (N, 1.0), (HL, 0.35), (HR, 0.2)] {
                    q[i] = add(q[i], mul(t, k));
                }
            }
            // hands stay on the wheel until they are torn off it
            for k in 0..2 {
                if self.genggam[k] {
                    let d = sub(add(pelek(u, GENGGAM[k], putar), sub(stir, u.stir)), q[T + k]);
                    let l = hypot(&d);
                    if l > 0.07 {
                        self.genggam[k] = false;
                    } else if l > 1e-6 {
                        q[T + k] = add(q[T + k], mul(d, min(1.0, 0.0022 / l)));
                    }
                }
            }
            for i in 0..TITIK {
                let r = JARI[i];
                let kaki = (K..E).contains(&i);
                let p = q[i];
                let dekat = (p[0] - hip[0]).abs() < 0.30;
                // cushion and back of the seat give a little
                if dekat && !(A..E).contains(&i) {
                    let e = sub(p, hip);
                    let (maju_, naik_) = (dot(e, maju), dot(e, naik));
                    let z = if i < 2 { 0.0 } else { r - 0.09 };
                    if e[2] < z && e[1] > -0.15 && e[1] < 0.36 {
                        dorong(q, i, [0.0, 0.0, 1.0], z - e[2], 0.45, 0.6);
                    }
                    let y = match i {
                        D => 0.03,
                        K..E => -9.0,
                        E.. => r - 0.10,
                        _ => -0.005,
                    };
                    if maju_ < y && naik_ > -0.1 && naik_ < 0.86 {
                        dorong(q, i, maju, y - maju_, 0.45, 0.5);
                    }
                }
                let p = q[i];
                for (s, x) in [(1.0, w - 0.115 + pintu[1]), (-1.0, w - 0.115 - pintu[0])] {
                    let d = p[0] * s + r - x;
                    if d > 0.0 {
                        dorong(q, i, [-s, 0.0, 0.0], d, 0.8, 0.4);
                    }
                }
                let d = p[2] + r - (u.atap - 0.075 + atap);
                if d > 0.0 {
                    dorong(q, i, [0.0, 0.0, -1.0], d, 0.8, 0.5);
                }
                let d = lantai(u) + r - p[2];
                if d > 0.0 {
                    dorong(q, i, [0.0, 0.0, 1.0], d, 0.8, 0.8);
                }
                let y = if kaki {
                    if i < A { u.stir[1] + 0.13 } else { u.kaca[0] - 0.02 }
                } else if p[2] < u.stir[2] + 0.06 {
                    u.stir[1] + 0.30
                } else {
                    9.0
                };
                let d = p[1] + r - (y + dash);
                if d > 0.0 {
                    dorong(q, i, [0.0, -1.0, 0.0], d, 0.6, 0.4);
                }
                if !kaki {
                    let d = r + 0.03 - dot(sub(p, [0.0, u.kaca[0], u.kaca[1]]), kaca);
                    if d > 0.0 {
                        dorong(q, i, kaca, d, 0.7, 0.3);
                    }
                }
                // the steering wheel: a disc that gives as its rim bends
                if i < K {
                    let e = sub(q[i], stir);
                    let a = dot(e, poros);
                    let rho = hypot(&sub(e, mul(poros, a)));
                    let d = r + 0.02 - a;
                    if d > 0.0 && a > -0.22 && rho < LINGKAR + r * 0.6 {
                        dorong(q, i, poros, d, 0.35, 0.4);
                    }
                }
            }
            // and his chest between the shoulders, which no point stands for
            let c = add(mul(add(q[SL], q[SR]), 0.33), mul(add(q[HL], q[HR]), 0.17));
            let e = sub(c, stir);
            let a = dot(e, poros);
            let d = 0.14 - a;
            if d > 0.0 && a > -0.2 && hypot(&sub(e, mul(poros, a))) < LINGKAR + 0.08 {
                for (i, k) in [(SL, 0.42), (SR, 0.42), (N, 0.42), (HL, 0.14), (HR, 0.14)] {
                    dorong(q, i, poros, d, k * 0.8, 0.3);
                }
            }
        }
    }
    /// Knees and elbows bend one way only, thighs do not go through the belly, and the head stays over the shoulders.
    fn engsel(&self, q: &mut [V3; TITIK]) {
        let geser = |q: &mut [V3; TITIK], d: V3, ujung: &[usize], pangkal: &[usize]| {
            let l = hypot(&d);
            let d = if l > 0.02 { mul(d, 0.02 / l) } else { d };
            let a: f64 = ujung.iter().map(|&i| KG[i]).sum();
            let b: f64 = pangkal.iter().map(|&i| KG[i]).sum();
            for &i in ujung {
                q[i] = add(q[i], mul(d, 0.5 * b / (a + b)));
            }
            for &i in pangkal {
                q[i] = sub(q[i], mul(d, 0.5 * a / (a + b)));
            }
        };
        let [p, d] = rangka(q);
        for k in 0..2 {
            let x = if k == 0 { -1.0 } else { 1.0 };
            // up to 130 degrees at the knee, forward only so far as straight; the elbow the other way
            let lipat = |q: &mut [V3; TITIK], a: usize, b: usize, c: usize, o: usize, ke: V3, ct: f64| {
                let th = nrm(sub(q[b], q[a]));
                let r = sub(q[c], q[b]);
                let l = max(1e-6, hypot(&r));
                let f = nrm(sub(ke, mul(th, dot(ke, th))));
                let s = cross(th, f);
                let (c0, y0, z0) = (dot(r, th) / l, dot(r, f) / l, dot(r, s) / l);
                let lo = ct * z0.abs() - 0.05;
                let (mut y, mut z) = (y0, z0);
                if y < lo {
                    let k = (lo - y) / (1.0 + ct * ct);
                    y += k;
                    z -= sign(z) * k * ct;
                }
                let c1 = max(c0, -0.70);
                if y == y0 && c1 == c0 {
                    return;
                }
                let m = 1.0 / hypot(&[c1, y, z]);
                let to = add(add(mul(th, c1 * m * l), mul(f, y * m * l)), mul(s, z * m * l));
                geser(q, sub(to, r), &[c, o], &[b, a]);
            };
            let paha = nrm(sub(q[K + k], q[HL + k]));
            let depan = bawa(mul(p[2], -1.0), paha, mul(p[1], -1.0));
            lipat(q, HL + k, K + k, A + k, B + k, depan, 1.0);
            let atas = nrm(sub(q[E + k], q[SL + k]));
            let depan = bawa(d[1], atas, add(mul(d[2], 0.86), mul(d[0], -0.5 * x)));
            lipat(q, SL + k, E + k, W + k, T + k, depan, 0.2);
            // the thigh: not higher than against the chest, not behind him
            let r = sub(q[K + k], q[HL + k]);
            let l = hypot(&r);
            let e = ke(&p, mul(r, 1.0 / l));
            let to = [clamp(e[0] * x, -0.35, 0.72) * x, max(e[1], 0.05), min(e[2], 0.72)];
            if to != e {
                geser(q, sub(mul(dari(&p, nrm(to)), l), r), &[K + k, A + k, B + k], &[HL, HR, SL, SR]);
            }
        }
        let r = sub(q[D], q[N]);
        let l = hypot(&r);
        let z = nrm(add(d[2], mul(d[1], 0.22)));
        let u = mul(r, 1.0 / l);
        let c = dot(u, z);
        if c < 0.60 {
            let s = nrm(sub(u, mul(z, c)));
            geser(q, mul(sub(add(mul(z, 0.60), mul(s, 0.80)), u), l), &[D], &[N, SL, SR]);
        }
    }
}
fn step(a: f64, x: f64) -> f64 {
    if x > a { 1.0 } else { 0.0 }
}
