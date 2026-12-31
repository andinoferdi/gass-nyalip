//! What drives, stands and floats along the south coast: the step-through motorbikes and their riders, the painted truck, the tipper, the family wagon, the pickups with fish or fruit, the digger of the road works, the food cart and the outrigger boats.
//! Metres, z up, the front towards -y, wheels on z = 0. l 0: close, l 1: intermediate, l 2: distant.
#![allow(non_snake_case)]
use crate::build::alat::*;
use crate::build::orang::{Bahan, Bawah, KULIT, Kaki, Pengendara, Tangan, pengendara};
use crate::build::perabot::*;

mod hijauan;
mod pasar;
mod pesisir;
pub use pasar::pikap;
pub use pesisir::{kapsul, pikap_ikan};

#[derive(Clone, Copy)]
pub struct Tempel {
    pub karet: f64,
    pub bibir: Warna,
    pub way: f64,
    pub e: f64,
    pub l: usize,
    pub isi: bool,
}
impl Default for Tempel {
    fn default() -> Self {
        Tempel { karet: 0.007, bibir: KARET, way: 1.0, e: 0.004, l: 0, isi: true }
    }
}
#[derive(Clone, Copy)]
pub struct Bodi<'a> {
    pub bawah: f64,
    pub depan: f64,
    pub belakang: f64,
    pub sabuk: f64,
    pub naik: &'a [f64],
    pub kubah: f64,
    pub w: &'a dyn Fn(f64) -> f64,
    pub f: &'a dyn Fn(f64) -> f64,
    pub b: &'a dyn Fn(f64) -> f64,
    pub r: &'a dyn Fn(f64) -> f64,
    pub bow: f64,
    pub bowB: Option<f64>,
    pub roda: &'a [[f64; 3]],
    pub dalam: f64,
    pub pita: Option<(f64, f64, Warna)>,
}
impl Default for Bodi<'_> {
    fn default() -> Self {
        Bodi {
            bawah: 0.0,
            depan: 0.0,
            belakang: 0.0,
            sabuk: 0.0,
            naik: &[],
            kubah: 0.0,
            w: &|_| 0.0,
            f: &|_| 0.0,
            b: &|_| 0.0,
            r: &|_| 0.0,
            bow: 0.0,
            bowB: None,
            roda: &[],
            dalam: 0.3,
            pita: None,
        }
    }
}
pub const TAU: f64 = PI * 2.0;
pub const KARET: [f64; 4] = ban(0.018, 0.018, 0.02);
pub const BAN: [f64; 4] = ban(0.024, 0.023, 0.022);
pub const BESI: [f64; 4] = cat(0.05, 0.05, 0.054);
pub const KROM: [f64; 4] = logam(0.72, 0.72, 0.7);
pub const ALU: [f64; 4] = logam(0.5, 0.5, 0.5);
pub const LAMPU: [f64; 4] = logam(0.86, 0.87, 0.88);
pub const LENSA: [f64; 4] = lensa(0.86, 0.87, 0.88);
pub const MERAH: [f64; 4] = cat(0.42, 0.012, 0.01);
pub const REM: [f64; 4] = lampu(0.36, 0.012, 0.01);
const JINGGA: Warna = lensa(0.92, 0.265, 0.012);
pub const SEIN: [f64; 4] = cat(0.75, 0.2, 0.01);
pub const TEMBUS: Warna = kaca;
pub fn selesai(l: usize, f: impl Fn(&Mesh), o: Option<Gelap>) -> Mesh {
    let m = Mesh {
        min_bevel: match l {
            0 => 0.,
            1 => 0.018,
            _ => 0.06,
        },
        ..Mesh::default()
    };
    f(&m);
    if l < 2 {
        let biasa = Gelap { rays: 0, cell: if l != 0 { 0.12 } else { 0.0 }, reach: 1.4, dark: 0.85, ..Default::default() };
        gelap(&m, Gelap { rays: if l != 0 { 10 } else { 16 }, ..o.unwrap_or(biasa) });
    }
    m
}
/// what turns with a wheel gets a hundred added to its material: the shader takes it off again and rolls it about its axle (vsRig)
pub fn putar(m: &Mesh, f: impl Fn()) {
    let a = m.v.borrow().len();
    f();
    for p in m.v.borrow_mut()[a..].chunks_exact_mut(10) {
        p[8] += 100.0;
    }
}
/// corners of an outline taken off with a curve
pub fn tumpul(P: &[V2], r: f64, n: usize) -> Vec<V2> {
    let mut O = vec![];
    for (i, p) in P.tiap().enumerate() {
        let a = P[(i + P.len() - 1) % P.len()];
        let b = P[(i + 1) % P.len()];
        let la = hypot(&[a[0] - p[0], a[1] - p[1]]);
        let lb = hypot(&[b[0] - p[0], b[1] - p[1]]);
        let k = min(min(r, la * 0.45), lb * 0.45);
        let A = [mix(p[0], a[0], k / la), mix(p[1], a[1], k / la)];
        let B = [mix(p[0], b[0], k / lb), mix(p[1], b[1], k / lb)];
        for j in 0..=n {
            let t = (j as f64) / (n as f64);
            let u = 1.0 - t;
            O.push([u * u * A[0] + 2.0 * u * t * p[0] + t * t * B[0], u * u * A[1] + 2.0 * u * t * p[1] + t * t * B[1]]);
        }
    }
    O
}
/// a piece laid on a curved body: outline in the two numbers of `at`, a rubber round it. way: which side is out
pub fn tempel(m: &Mesh, O: &[V2], at: impl Fn(f64, f64) -> V3, a: Warna, o: Tempel) {
    let Tempel { karet, bibir, way, e, l, isi, .. } = o;
    // long edges are cut up, so that the piece follows the curve under it
    let gap = match l {
        0 => 0.12,
        1 => 0.32,
        _ => 0.55,
    };
    let O = O.datar(|p, i| {
        let b = O[(i + 1) % O.len()];
        let n = 1usize.max((hypot(&[b[0] - p[0], b[1] - p[1]]) / gap).ceil() as usize);
        (0..n).map(|k| [mix(p[0], b[0], (k as f64) / (n as f64)), mix(p[1], b[1], (k as f64) / (n as f64))]).collect::<Vec<_>>()
    });
    let c = [0, 1].peta(|k, _| O.lipat(0.0, |s, p, _| s + p[k]) / (O.len() as f64));
    let q = 1e-3;
    let N = |p: [f64; 2]| {
        let d = |i: usize| {
            let mut s = [0.0, 0.0];
            s[i] = q;
            sub(at(p[0] + s[0], p[1] + s[1]), at(p[0] - s[0], p[1] - s[1]))
        };
        let n = nrm(cross(d(0), d(1)));
        if way > 0.0 { n } else { n.peta(|v, _| -v) }
    };
    // Preserve the outline. Only close glass needs the additional rings to follow its curvature.
    let T: &[f64] = match l {
        0 => &[0.28, 0.56, 0.82, 1.],
        1 => &[0.55, 1.],
        _ => &[1.],
    };
    let put = |p: [f64; 2]| {
        let n = N(p);
        let P = at(p[0], p[1]);
        m.add([0, 1, 2].peta(|k, _| P[k] + n[k] * e), n, a)
    };
    if isi {
        let o = put(c);
        let R = T.peta(|t, _| O.peta(|p, _| put([mix(c[0], p[0], t), mix(c[1], p[1], t)])));
        let n = O.len();
        // the outline may run either way round
        let area = O.lipat(0.0, |s, p, i| s + p[0] * O[(i + 1) % n][1] - O[(i + 1) % n][0] * p[1]) * way > 0.0;
        for i in 0..n {
            let j = (i + 1) % n;
            if area {
                m.tri(o, R[0][i], R[0][j]);
            } else {
                m.tri(o, R[0][j], R[0][i]);
            }
            let mut k = 0;
            while k + 1 < R.len() {
                if area {
                    m.quad(R[k][i], R[k + 1][i], R[k + 1][j], R[k][j]);
                } else {
                    m.quad(R[k][i], R[k][j], R[k + 1][j], R[k + 1][i]);
                }
                k += 1;
            }
        }
    }
    if (karet != 0.0) && !(l != 0) {
        pipa(
            m,
            larik![@O, (O[0]), (O[1])].peta(|p, _| {
                let n = N(p);
                let P = at(p[0], p[1]);
                [0, 1, 2].peta(|k, _| P[k] + n[k] * 0.002)
            }),
            karet,
            bibir,
            6,
        );
    }
}
/// a body pulled up from the plan of a rounded box. w, f, b, r of z: half width, front, back, corner. roda: [y, z, R] of the arches, cut out of its lower edge
pub fn badan<'a>(m: &Mesh, S: &'a Bodi<'a>, a: Warna, l: usize) -> Muka<'a> {
    let (nC, nF, arc) = match l {
        0 => (9, 14, 18),
        1 => (3, 4, 6),
        _ => (2, 3, 4),
    };
    let R = |z: f64| (S.r)(z);
    let fr = |x: f64, z: f64| S.fr(x, z);
    let bk = |x: f64, z: f64| S.bk(x, z);
    let F0 = |z: f64| fr((S.w)(z), z);
    let B0 = |z: f64| bk((S.w)(z), z);
    let zb = S.sabuk;
    let y0 = F0(zb);
    let y1 = B0(zb);
    let mut ys = vec![];
    let step = if l != 0 { 0.4 } else { 0.1 };
    let n = round((y1 - y0) / step) as usize;
    for i in 0..=n {
        ys.push(mix(y0, y1, (i as f64) / (n as f64)));
    }
    for &[y, _, r] in S.roda {
        for i in 0..=arc {
            ys.push(y - r * cos((i as f64) / (arc as f64) * PI));
        }
    }
    ys.sort_by(|p, q| urut(p - q));
    let Y = ys.saring(|y, i| (y >= y0 - 1e-6 && y <= y1 + 1e-6) && (i == 0 || y - ys[i - 1] > 0.012));
    let foot = |y: f64| {
        let mut z = S.bawah;
        for &[yw, zw, r] in S.roda {
            if (y - yw).abs() < r {
                z = max(z, zw + (r * r - sq(y - yw)).sqrt());
            }
        }
        z
    };
    type Tepi<'f> = &'f dyn Fn(Option<f64>, f64) -> f64;
    let ring = |zOf: Tepi, k: f64| {
        let mut P = vec![];
        let side = |s: f64| {
            let Q = Y.peta(|y, _| {
                let z = zOf(Some(y), 0.0);
                let t = (y - y0) / (y1 - y0);
                let yy = if z <= zb { y } else { mix(F0(z), B0(z), t) };
                [s * (S.w)(z), yy, z]
            });
            if s > 0.0 { Q } else { Q.balik() }
        };
        let zf = zOf(None, -1.0);
        let zk = zOf(None, 1.0);
        let w = (S.w)(zf);
        let r = R(zf);
        let wk = (S.w)(zk);
        let rk = R(zk);
        for i in 0..nF {
            let x = mix(-(w - r), w - r, (i as f64) / ((nF as f64) - 1.0));
            P.push([x, fr(x, zf), zf]);
        }
        for i in 1..nC {
            let x = w - r + r * sin((i as f64) / (nC as f64) * PI / 2.0);
            P.push([x, fr(x, zf), zf]);
        }
        P.extend(side(1.0));
        for i in (1..nC).rev() {
            let x = wk - rk + rk * sin((i as f64) / (nC as f64) * PI / 2.0);
            P.push([x, bk(x, zk), zk]);
        }
        for i in 0..nF {
            let x = mix(wk - rk, -(wk - rk), (i as f64) / ((nF as f64) - 1.0));
            P.push([x, bk(x, zk), zk]);
        }
        for i in 1..nC {
            let x = -(wk - rk + rk * sin((i as f64) / (nC as f64) * PI / 2.0));
            P.push([x, bk(x, zk), zk]);
        }
        P.extend(side(-1.0));
        for i in (1..nC).rev() {
            let x = -(w - r + r * sin((i as f64) / (nC as f64) * PI / 2.0));
            P.push([x, fr(x, zf), zf]);
        }
        if k < 1.0 {
            let c = ((S.f)(zf) + (S.b)(zf)) / 2.0;
            return P.peta(|p, _| [p[0] * k, c + (p[1] - c) * k, p[2] + S.kubah * (1.0 - k * k)]);
        }
        P
    };
    let K = if l != 0 { 2 } else { 6 };
    let low = |y: Option<f64>, e: f64| match y {
        None => {
            if e < 0.0 {
                S.depan
            } else {
                S.belakang
            }
        }
        Some(y) => foot(y),
    };
    let mut rings = vec![];
    let mut tint = vec![];
    let mut add = |r: Vec<V3>, c: Warna| {
        rings.push(r);
        tint.push(c);
    };
    if let Some((g0, g1, c)) = S.pita {
        // a painted band with a sharp upper and lower edge
        let at = |g: f64| move |y: Option<f64>, e: f64| max(low(y, e), g);
        for k in 0..=K / 2 {
            add(ring(&|y, e| mix(low(y, e), max(low(y, e), g0), (k as f64) / ((K as f64) / 2.0)), 1.0), a);
        }
        add(ring(&at(g0), 1.0), c);
        add(ring(&at(g1), 1.0), c);
        add(ring(&at(g1), 1.0), a);
        add(ring(&|y, e| mix(at(g1)(y, e), zb, 0.5), 1.0), a);
        add(ring(&|_, _| zb, 1.0), a);
    } else {
        for k in 0..=K {
            add(ring(&|y, e| mix(low(y, e), zb, (k as f64) / (K as f64)), 1.0), a);
        }
    }
    for &z in S.naik {
        add(ring(&|_, _| z, 1.0), a);
    }
    let top = S.naik[S.naik.len() - 1];
    for k in (if l != 0 { vec![0.6] } else { vec![0.93, 0.8, 0.55, 0.25] }).tiap() {
        add(ring(&|_, _| top, k), a);
    }
    kulitan(m, &rings, |i: usize, _| tint[i], Kulitan { ends: [0.0, 1.0], ..Default::default() });
    // wells of the wheels, and the floor
    for &[yw, zw, r] in S.roda {
        for s in [-1.0, 1.0] {
            let wide = S.dalam;
            lembar(
                m,
                |u, v| {
                    let q = PI * u;
                    let y = yw - r * cos(q);
                    let z = zw + r * sin(q);
                    [s * mix((S.w)(z) - 0.002, (S.w)(z) - wide, if s < 0.0 { v } else { 1.0 - v }), y, z]
                },
                arc,
                1,
                BESI,
                false,
            );
            if !(l != 0) {
                let lip = (0..arc + 1)
                    .map(|i| {
                        let q = PI * ((i as f64) / (arc as f64));
                        let z = zw + r * sin(q);
                        [s * ((S.w)(z) + 0.001), yw - r * cos(q), z]
                    })
                    .collect::<Vec<_>>();
                pipa(m, &lip, 0.012, BESI, 7);
            }
        }
    }
    balok(m, 0.0, ((S.f)(zb) + (S.b)(zb)) / 2.0, S.bawah - 0.02, ((S.w)(S.bawah) - (S.dalam)) * 2.0, (S.b)(zb) - (S.f)(zb) - 0.16, 0.12, BESI, 0.0);
    Muka { S }
}
impl Bodi<'_> {
    /// how far to the front the body reaches at x and z
    fn fr(&self, x: f64, z: f64) -> f64 {
        let S = self;
        let w = (S.w)(z);
        let r = (S.r)(z);
        let inner = w - r;
        let X = x.abs();
        let bow = |q: f64| (S.f)(z) + S.bow * sq(q / w);
        if X <= inner {
            return bow(X);
        }
        let d = min(X - inner, r);
        bow(inner) + r - max(0.0, r * r - d * d).sqrt()
    }
    /// and to the back
    fn bk(&self, x: f64, z: f64) -> f64 {
        let S = self;
        let w = (S.w)(z);
        let r = (S.r)(z);
        let inner = w - r;
        let X = x.abs();
        let bow = |q: f64| (S.b)(z) - S.bowB.unwrap_or(S.bow * 0.5) * sq(q / w);
        if X <= inner {
            return bow(X);
        }
        let d = min(X - inner, r);
        bow(inner) - r + max(0.0, r * r - d * d).sqrt()
    }
}
/// The faces of a finished body, to lay windows and lamps on.
pub struct Muka<'a> {
    S: &'a Bodi<'a>,
}
impl Muka<'_> {
    fn sisi(&self, s: f64) -> impl Fn(f64, f64) -> V3 {
        move |y, z| [s * (self.S.w)(z), y, z]
    }
    fn depan(&self) -> impl Fn(f64, f64) -> V3 {
        |x, z| [x, self.S.fr(x, z), z]
    }
    fn belakang(&self) -> impl Fn(f64, f64) -> V3 {
        |x, z| [x, self.S.bk(x, z), z]
    }
}
/// a road wheel, its outer face to +x or -x. gaya: "pelek" pressed steel, "truk" with nuts and hand holes, "racing" alloy
pub fn roda4(m: &Mesh, x: f64, y: f64, z: f64, r: f64, w: f64, side: f64, gaya: &str, l: usize) {
    let n = match l {
        0 => 36,
        1 => 14,
        _ => 10,
    };
    let h = w / 2.0;
    let rr = r * (if gaya == "truk" { 0.55 } else { 0.6 });
    let q = bikin(|o| {
        // The tread grooves and flanges fall below one pixel before the first switch.
        if l > 0 {
            bubut(o, 0., 0., 0., [[0., -h * 0.82], [r * 0.87, -h], [r, -h * 0.78], [r, h * 0.78], [r * 0.87, h], [rr, h * 0.92]], n, BAN, 1., 1.);
            bubut(o, 0., 0., 0., [[rr, h * 0.92], [rr * 0.68, h * 0.44], [0., h * 0.72]], n, ALU, 1., 1.);
            return;
        }
        let tread = [
            [r * 0.985, -h * 0.8],
            [r, -h * 0.66],
            [r, -h * 0.4],
            [r - 0.009, -h * 0.38],
            [r - 0.009, -h * 0.3],
            [r, -h * 0.28],
            [r, h * 0.28],
            [r - 0.009, h * 0.3],
            [r - 0.009, h * 0.38],
            [r, h * 0.4],
            [r, h * 0.66],
            [r * 0.985, h * 0.8],
        ];
        bubut(
            o,
            0.0,
            0.0,
            0.0,
            larik![([rr, -h * 0.86]), ([r * 0.8, -h]), ([r * 0.93, -h * 0.94]), @tread, ([r * 0.93, h * 0.94]), ([r * 0.8, h]), ([rr + 0.012, h * 0.86])],
            n,
            BAN,
            1.0,
            1.0,
        );
        let c = if gaya == "truk" { cat(0.44, 0.44, 0.42) } else { if gaya == "racing" { ALU } else { logam(0.42, 0.42, 0.42) } };
        bubut(
            o,
            0.0,
            0.0,
            0.0,
            [
                [rr + 0.014, h * 0.84],
                [rr + 0.012, h * 0.93],
                [rr - 0.006, h * 0.95],
                [rr - 0.014, h * 0.8],
                [rr - 0.022, h * 0.3],
                [rr * 0.72, h * (if gaya == "truk" { 0.1 } else { 0.42 })],
                [rr * 0.5, h * (if gaya == "truk" { 0.16 } else { 0.6 })],
                [rr * 0.3, h * (if gaya == "truk" { 0.75 } else { 0.58 })],
                [rr * 0.24, h * (if gaya == "truk" { 0.95 } else { 0.7 })],
                [0.0, h * (if gaya == "truk" { 1.0 } else { 0.72 })],
            ],
            n,
            c,
            1.0,
            1.0,
        );
        bubut(o, 0.0, 0.0, 0.0, [[0.0, -h * 0.4], [rr, -h * 0.4]].balik(), n, BESI, 1.0, 1.0);
        // Raised sidewall bead, dust cap and a recessed valve on the rim.
        bubut(o, 0.0, 0.0, 0.0, [[r * 0.77, h * 0.99], [r * 0.78, h * 1.025], [r * 0.8, h]], n, BAN, 1.0, 1.0);
        bubut(o, 0.0, 0.0, h * (if gaya == "truk" { 0.94 } else { 0.67 }), [[rr * 0.22, 0.0], [rr * 0.19, 0.01], [0.0, 0.013]], 20, ALU, 1.0, 1.0);
        bubut(o, 0.0, rr * 0.87, h * 0.65, [[0.006, 0.0], [0.005, 0.032], [0.0, 0.033]], 8, KARET, 1.0, 1.0);
        let k = if gaya == "truk" { 6 } else { 5 };
        for i in 0..k {
            let t = (i as f64) / (k as f64) * TAU;
            bubut(
                o,
                cos(t) * rr * 0.4,
                sin(t) * rr * 0.4,
                h * (if gaya == "truk" { 0.4 } else { 0.56 }),
                [[0.012, 0.0], [0.012, 0.02], [0.0, 0.021]],
                6,
                KROM,
                1.0,
                1.0,
            );
        }
        for i in 0..8 {
            let t = ((i as f64) + 0.5) / 8.0 * TAU;
            bubut(
                o,
                cos(t) * rr * 0.74,
                sin(t) * rr * 0.74,
                h * (if gaya == "truk" { 0.105 } else { 0.43 }),
                [[rr * 0.1, 0.0], [rr * 0.095, 0.004], [0.0, 0.0045]],
                10,
                BESI,
                1.0,
                1.0,
            );
        }
    });
    putar(m, || pasang(m, &q, Pasang { x, y, z, roll: side * PI / 2.0, ..Default::default() }));
}
pub fn persegi(y0: f64, z0: f64, y1: f64, z1: f64) -> [V2; 4] {
    [[y0, z0], [y1, z0], [y1, z1], [y0, z1]]
}
/// A pane, lens or trim panel following the face of the body under it.
fn panel(m: &Mesh, l: usize, at: impl Fn(f64, f64) -> V3, way: f64, outline: &[V2], radius: f64, color: Warna, rim: f64) {
    let path = tumpul(outline, radius, if l == 0 { 4 } else { 1 });
    tempel(m, &path, at, color, Tempel { way, l, karet: rim, e: if l == 0 { 0.005 } else { 0.012 }, ..Default::default() });
}

fn seam(m: &Mesh, at: impl Fn(f64, f64) -> V3, way: f64, outline: &[V2]) {
    tempel(m, &tumpul(outline, 0.035, 3), at, KARET, Tempel { way, isi: false, karet: 0.0035, ..Default::default() });
}

/// Rest the blades just above the cowl, following the curve of the glass.
fn wipers(m: &Mesh, cab: &Muka, base: f64) {
    let glass = |x, z| add(cab.depan()(x, z), [0.0, -0.02, 0.0]);
    for x in [-0.09, 0.5] {
        pipa(m, [glass(x, base), glass(x - 0.27, base + 0.046)], 0.008, BESI, 5);
        pipa(m, [-0.54, -0.27, 0.0].map(|u| glass(x + u, base + 0.046 - 0.03 * u)), 0.009, KARET, 5);
    }
}

/// Close the inner faces of the wheel wells above the chassis.
fn liners(m: &Mesh, y: f64) {
    balok(m, 0., y, 0.298, 1.125, 0.79, 0.424, KARET, 0.);
}

/// Fluted glass over a recessed reflector. The bright lower bowl catches the sky.
fn reflektor(m: &Mesh, surface: impl Fn(f64, f64) -> V3) {
    lembar(
        m,
        |u, v| {
            let [x, y, z] = surface(u, v);
            [x, y - 0.002 * cos(16. * TAU * u) - 0.005 * sin(PI * v), z]
        },
        24,
        8,
        |u: f64, v: f64| {
            let r = hypot(&[(u - 0.5) * 3.0, (v - 0.5) * 2.]);
            let bowl = if r < 0.22 {
                0.26
            } else if r < 0.88 {
                1.20 - 0.9 * v
            } else if r < 1.04 {
                0.2
            } else {
                0.59
            };
            tone(LENSA, bowl * (0.85 + 0.15 * cos(16. * TAU * u)))
        },
        false,
    );
}

/// A truck's rear lighting board is suspended from the chassis on two brackets.
fn buritan_truk(m: &Mesh, y: f64, plat: &str) {
    balok(m, 0., y - 0.053, 0.678, 1.897, 0.109, 0.211, BESI, 0.008);
    for s in [-1., 1.] {
        balok(m, s * 0.419, y - 0.06, 0.557, 0.082, 0.119, 0.387, BESI, 0.006);
        balok(m, s * 0.732, y, 0.693, 0.415, 0.046, 0.179, KARET, 0.011);
        for (x, w, c) in [(0.595, 0.103, LENSA), (0.729, 0.147, REM), (0.866, 0.106, JINGGA)] {
            balok(m, s * x, y + 0.025, 0.708, w, 0.032, 0.145, c, 0.008);
        }
    }
    belakang(m, plat, 0., y + 0.008, 0.713, 0.435, 0.135, 0.);
}
/// a plate or a picture on the back
pub fn belakang(m: &Mesh, name: &str, x: f64, y: f64, z: f64, w: f64, h: f64, cloth: f64) {
    pasang(m, &bikin(|o| poster(o, name, 0.0, 0.0, z, w, h, cloth)), Pasang { x, y, yaw: PI, ..Default::default() })
}
pub fn samping(m: &Mesh, name: &str, s: f64, x: f64, y: f64, z: f64, w: f64, h: f64, cloth: f64) {
    pasang(m, &bikin(|o| poster(o, name, 0.0, 0.0, z, w, h, cloth)), Pasang { x: s * x, y, yaw: s * PI / 2.0, ..Default::default() })
}
/// an arm with a mirror at its end
fn spion(m: &Mesh, s: f64, x: f64, y: f64, z: f64, l: usize) {
    pipa(
        m,
        [[s * x, y, z + 0.3], [s * (x + 0.17), y - 0.09, z + 0.3], [s * (x + 0.19), y - 0.09, z - 0.12], [s * x, y, z - 0.12]],
        0.01,
        BESI,
        if l != 0 { 4 } else { 6 },
    );
    balok(m, s * (x + 0.19), y - 0.09, z - 0.06, 0.15, 0.045, 0.28, BESI, 0.016);
    balok(m, s * (x + 0.19), y - 0.066, z - 0.045, 0.125, 0.006, 0.25, LAMPU, 0.0);
}
// ------------------------------------------------------------------ the truck
/// the cab of a six-wheeler, tilted forward to open. front at y0
fn kabin(m: &Mesh, y0: f64, warna: Warna, l: usize, plat: &str) {
    let S = Bodi {
        bawah: 0.62,
        depan: 0.6,
        belakang: 0.62,
        sabuk: 1.36,
        naik: &if l != 0 { vec![1.95, 2.17] } else { vec![1.45, 1.6, 1.78, 1.95, 2.07, 2.14, 2.17] },
        kubah: 0.045,
        w: &|z: f64| {
            0.93 - 0.055 * clamp((z - 1.36) / 0.75, 0.0, 1.0)
                - 0.075 * sq(clamp((z - 2.02) / 0.15, 0.0, 1.0))
                - 0.02 * clamp((0.9 - z) / 0.3, 0.0, 1.0)
        },
        f: &|z: f64| {
            y0 + 0.02 * sq(clamp((1.0 - z) / 0.4, 0.0, 1.0))
                + 0.21 * pow(clamp((z - 1.33) / 0.84, 0.0, 1.0), 1.15)
                + 0.1 * sq(clamp((z - 2.02) / 0.15, 0.0, 1.0))
        },
        b: &|z: f64| y0 + 1.58 - 0.04 * sq(clamp((z - 2.02) / 0.15, 0.0, 1.0)),
        r: &|z: f64| 0.13 + 0.03 * clamp((z - 1.4) / 0.6, 0.0, 1.0),
        bow: 0.05,
        bowB: Some(0.0),
        roda: &[[y0 + 0.98, 0.42, 0.5]],
        dalam: 0.36,
        ..Default::default()
    };
    let B = badan(m, &S, warna, l);
    let k = if l != 0 { 1 } else { 4 };
    tempel(
        m,
        &tumpul(&[[-0.813, 1.395], [0.813, 1.395], [0.74, 2.024], [-0.74, 2.024]], 0.09, k),
        B.depan(),
        TEMBUS,
        Tempel { karet: 0.016, l, way: 1.0, ..Default::default() },
    );
    for s in [-1.0, 1.0] {
        tempel(
            m,
            &tumpul(&[[y0 + 0.245, 1.39], [y0 + 1.12, 1.39], [y0 + 1.1, 1.985], [y0 + 0.402, 1.985]], 0.06, k),
            B.sisi(s),
            TEMBUS,
            Tempel { karet: 0.012, way: s, l, ..Default::default() },
        );
        tempel(
            m,
            &tumpul(&[[y0 + 1.2, 1.46], [y0 + 1.46, 1.46], [y0 + 1.44, 1.94], [y0 + 1.19, 1.94]], 0.05, k),
            B.sisi(s),
            TEMBUS,
            Tempel { karet: 0.01, way: s, l, ..Default::default() },
        );
        if l != 0 {
            continue;
        }
        // door: its gap, its handle, the step below it
        tempel(
            m,
            &tumpul(&[[y0 + 0.3, 1.0], [y0 + 0.46, 0.94], [y0 + 1.15, 0.98], [y0 + 1.16, 2.03], [y0 + 0.39, 2.03], [y0 + 0.201, 1.4]], 0.05, 4),
            B.sisi(s),
            warna,
            Tempel { karet: 0.0035, way: s, isi: false, ..Default::default() },
        );
        balok(m, s * 0.945, y0 + 1.04, 1.24, 0.03, 0.13, 0.035, BESI, 0.008);
        balok(m, s * 0.86, y0 + 0.307, 0.47, 0.29, 0.38, 0.067, BESI, 0.014);
        balok(m, s * 0.994, y0 + 0.307, 0.48, 0.03, 0.364, 0.029, ALU, 0.006);
        pipa(m, [[s * 0.926, y0 + 0.54, 1.39], [s * 0.886, y0 + 0.61, 1.985]], 0.012, KARET, 6);
        spion(m, s, 0.9, y0 + 0.24, 1.5, l);
    }
    pasar::muka_truk(m, l, &B, y0, warna, plat);
    if l > 0 {
        return;
    }
    wipers(m, &B, 1.425);
    // A sun visor and a row of marker lamps.
    lembar(
        m,
        |u, v| [mix(-0.78, 0.78, u), y0 + 0.25 - 0.29 * v + 0.06 * sq(2.0 * u - 1.0), 2.084 - 0.095 * v - 0.025 * sq(2. * u - 1.)],
        10,
        2,
        tone(warna, 0.64),
        true,
    );
    balok(m, 0., y0 + 0.414, 2.157, 1.361, 0.086, 0.061, KARET, 0.016);
    for i in -2..=2 {
        let x = i as f64 * 0.3;
        balok(m, x, y0 + 0.402, 2.156, 0.095, 0.159, 0.067, BESI, 0.021);
        balok(m, x, y0 + 0.373, 2.202, 0.084, 0.131, 0.053, JINGGA, 0.019);
    }
    pipa(m, [[0.7, y0 + 0.42, 2.18], [0.72, y0 + 0.5, 2.75]], [0.005, 0.002], BESI, 4);
}
/// chassis, tank, spare and wheels behind the cab
pub fn rangka(m: &Mesh, y0: f64, y1: f64, ya: f64, l: usize) {
    for s in [-1.0, 1.0] {
        balok(m, s * 0.4, (y0 + y1) / 2.0, 0.66, 0.07, y1 - y0, 0.2, BESI, 0.008);
    }
    for s in [-1.0, 1.0] {
        roda4(m, s * 0.8, ya, 0.39, 0.39, 0.2, s, "truk", l);
        if l < 2 {
            roda4(m, s * 0.575, ya, 0.39, 0.39, 0.2, s, "truk", 1usize.max(l));
        }
    }
    pipa(m, [[-0.7, ya, 0.39], [0.7, ya, 0.39]], 0.06, BESI, if l != 0 { 5 } else { 10 });
    if l != 0 {
        return;
    }
    bola(m, 0.0, ya, 0.4, 0.17, BESI, 14, 1.0);
    pipa(m, [[0.0, y0 + 0.8, 0.56], [0.0, ya, 0.42]], 0.035, BESI, 8);
    for s in [-1.0, 1.0] {
        for k in 0..4 {
            pipa(
                m,
                lengkung(
                    [
                        [s * 0.47, ya - 0.62 + (k as f64) * 0.08, 0.64],
                        [s * 0.47, ya, 0.5 + (k as f64) * 0.014],
                        [s * 0.47, ya + 0.62 - (k as f64) * 0.08, 0.64],
                    ],
                    8,
                ),
                0.016,
                BESI,
                4,
            );
        }
    }

    pasang(
        m,
        &bikin(|o| {
            bubut(
                o,
                0.0,
                0.0,
                0.0,
                [[0.0, 0.0], [0.2, 0.01], [0.21, 0.03], [0.21, 0.67], [0.2, 0.69], [0.0, 0.7]],
                18,
                logam(0.4, 0.41, 0.42),
                1.0,
                1.0,
            )
        }),
        Pasang { x: 0.68, y: ya - 1.05, z: 0.62, tilt: PI / 2.0, ..Default::default() },
    );
    balok(m, -0.68, ya - 1.35, 0.44, 0.34, 0.5, 0.34, BESI, 0.02);
    for s in [-1.0, 1.0] {
        // Rails protect the tank and hanging box between the axles.
        for y in [y0 + 1.416, ya - 0.72] {
            balok(m, s * 0.934, y, 0.395, 0.05, 0.061, 0.533, BESI, 0.005);
        }
        for h in [0.405, 0.611] {
            balok(m, s * 0.965, (y0 + ya + 0.696) * 0.5, h, 0.047, ya - y0 - 2.046, 0.063, ALU, 0.009);
        }
        // mudflaps
        lembar(m, |u, v| [s * 0.7 + (u - 0.5) * 0.46, ya + 0.6 + 0.05 * v * v, 0.86 - 0.62 * v], 4, 5, KARET, true);
        balok(m, s * 0.7, ya + 0.665, 0.3, 0.44, 0.006, 0.035, WARNA.putih, 0.0);
    }
}
/// the six-wheeler with its high painted sides. v 0: PUTRA DLODO, yellow cab, tarpaulin. v 1: SUMBER BAROKAH, green, open and full of sacks
pub fn truk(l: usize, v: usize) -> Mesh {
    selesai(
        l,
        |m| {
            let y0 = -3.0;
            let ya = 1.45;
            let A = -1.32;
            let Z = 3.0;
            let zf = 1.02;
            let H = 1.3;
            let warna = if v != 0 { otomotif(0.02, 0.2, 0.1) } else { otomotif(0.74, 0.4, 0.015) };
            let bak = if v != 0 { papan(0.05, 0.24, 0.1) } else { papan(0.06, 0.14, 0.34) };
            let kerangka = if v != 0 { otomotif(0.66, 0.42, 0.03) } else { otomotif(0.72, 0.68, 0.56) };
            kabin(m, y0, warna, l, "plat2");
            for s in [-1.0, 1.0] {
                roda4(m, s * 0.79, y0 + 0.98, 0.39, 0.39, 0.2, s, "truk", l);
            }
            rangka(m, y0 + 0.4, Z - 0.1, ya, l);
            // floor and cross beams
            balok(m, 0.0, (A + Z) / 2.0, zf - 0.09, 2.04, Z - A, 0.09, PINUS, 0.01);
            if !(l != 0) {
                let mut y = A + 0.3;
                while y < Z {
                    balok(m, 0.0, y, zf - 0.19, 1.96, 0.08, 0.1, JATI, 0.008);
                    y += 0.55;
                }
            }
            // sides: posts, planks, the painted board
            for s in [-1.0, 1.0] {
                balok(m, s * 1.0, (A + Z) / 2.0, zf, 0.035, Z - A, H, bak, 0.004);
                for z in [zf, zf + H - 0.09] {
                    balok(m, s * 1.022, (A + Z) / 2.0, z, 0.055, Z - A, 0.09, kerangka, 0.01);
                }
                if l < 2 {
                    for i in 0..6 {
                        balok(m, s * 1.026, mix(A + 0.04, Z - 0.04, (i as f64) / 5.0), zf - 0.06, 0.05, 0.08, H + 0.1, kerangka, 0.01);
                    }
                }
                samping(m, if v != 0 { "samping2" } else { "samping" }, s, 1.056, (A + Z) / 2.0, zf + 0.2, 4.02, 0.92, 0.0);
            }
            balok(m, 0.0, A, zf, 2.0, 0.05, H + 0.35, bak, 0.006);
            // the board over the cab
            balok(m, 0.0, A - 0.02, zf + H, 1.9, 0.05, 0.42, kerangka, 0.02);
            // the tailgate: the picture everybody behind it reads
            balok(m, 0.0, Z, zf, 2.0, 0.05, H, bak, 0.006);
            belakang(m, if v != 0 { "truk2" } else { "truk" }, 0.0, Z + 0.032, zf + 0.13, 1.9, 1.02, 0.0);
            for z in [zf, zf + H - 0.1] {
                balok(m, 0.0, Z + 0.012, z, 2.04, 0.07, 0.1, kerangka, 0.01);
            }
            for s in [-1.0, 1.0] {
                balok(m, s * 0.985, Z + 0.012, zf, 0.07, 0.075, H, kerangka, 0.01);
                if !(l != 0) {
                    for z in [zf + 0.3, zf + 0.95] {
                        pipa(m, [[s * 0.985, Z + 0.06, z], [s * 0.985, Z + 0.06, z + 0.12]], 0.014, KROM, 6);
                    }
                }
            }
            // bumper with its stripes, lamps, plate
            balok(m, 0.0, Z - 0.02, 0.52, 1.96, 0.09, 0.13, WARNA.putih, 0.012);
            if l < 2 {
                for i in 0..6 {
                    balok(m, -0.82 + (i as f64) * 0.328, Z + 0.027, 0.525, 0.16, 0.006, 0.12, MERAH, 0.0);
                }
            }
            buritan_truk(m, Z - 0.02, "plat2");
            if v != 0 {
                // The closed bed hides the whole bottom row of sacks.
                for i in 0..if l != 0 { 5 } else { 8 } {
                    for q in 0..3 {
                        let y = mix(A + 0.35, Z - 0.3, ((i as f64) + 0.5) / (if l != 0 { 5.0 } else { 8.0 }));
                        let x = ((q as f64) - 1.0) * 0.62;
                        let z = zf + 0.92;
                        let w = 0.31;
                        let d = if l != 0 { 0.44 } else { 0.29 };
                        kain(
                            m,
                            "karung",
                            |a, b| {
                                let t = a * TAU;
                                let k = max(0.0, 1.0 - pow(2.0 * b - 1.0, 6.0)).sqrt();
                                [x + (b - 0.5) * 2.0 * w, y + d * cos(t) * (0.55 + 0.45 * k), z + 0.17 * sin(t) * k + 0.15]
                            },
                            if l != 0 { 6 } else { 12 },
                            if l != 0 { 3 } else { 6 },
                            [2.0, 1.0],
                            0.3,
                            false,
                        );
                    }
                }
            } else {
                // blue tarpaulin over the hoops, tied down along the sides
                let g = |u: f64, w: f64| {
                    let x = 2.0 * u - 1.0;
                    let y = mix(A - 0.03, Z + 0.05, w);
                    let sag = 0.05 * sq(sin(w * PI * 5.0));
                    [
                        x * 1.09 * (1.0 - 0.05 * pow(x, 6.0)),
                        y,
                        zf + H + 0.42 * (1.0 - pow(x.abs(), 2.6)) - sag * (1.0 - x * x) - 0.12 * pow(x.abs(), 9.0) + 0.02,
                    ]
                };
                kain(m, "terpal", g, if l != 0 { 6 } else { 16 }, if l != 0 { 5 } else { 28 }, [2.0, 5.0], 0.35, true);
                if !(l != 0) {
                    for s in [-1.0, 1.0] {
                        for i in 0..9 {
                            let y = mix(A + 0.1, Z - 0.1, (i as f64) / 8.0);
                            pipa(
                                m,
                                [[s * 1.075, y, zf + H - 0.06], [s * 1.07, y + 0.12, zf + H - 0.42], [s * 1.07, y + 0.24, zf + H - 0.06]],
                                0.006,
                                cat(0.5, 0.42, 0.24),
                                4,
                            );
                        }
                    }
                }
            }
        },
        None,
    )
}
/// the tipper of the road works
pub fn dumptruk(l: usize) -> Mesh {
    selesai(
        l,
        |m| {
            let y0 = -3.0;
            let ya = 1.3;
            let A = -1.28;
            let Z = 2.75;
            let zf = 1.06;
            let H = 0.95;
            let c = otomotif(0.7, 0.36, 0.012);
            kabin(m, y0, otomotif(0.03, 0.12, 0.42), l, "plat3");
            for s in [-1.0, 1.0] {
                roda4(m, s * 0.79, y0 + 0.98, 0.39, 0.39, 0.2, s, "truk", l);
            }
            rangka(m, y0 + 0.4, Z - 0.3, ya, l);
            balok(m, 0.0, (A + Z) / 2.0, zf - 0.12, 1.96, Z - A, 0.12, c, 0.01);
            for s in [-1.0, 1.0] {
                balok(m, s * 0.985, (A + Z) / 2.0, zf, 0.04, Z - A, H, c, 0.004);
                balok(m, s * 1.0, (A + Z) / 2.0, zf + H - 0.1, 0.09, Z - A + 0.04, 0.11, tone(c, 0.8), 0.012);
                if l < 2 {
                    for i in 0..7 {
                        balok(m, s * 1.02, mix(A + 0.05, Z - 0.05, (i as f64) / 6.0), zf - 0.05, 0.05, 0.09, H, tone(c, 0.85), 0.012);
                    }
                }
                if l < 2 {
                    balok(m, s * 0.5, (A + Z) / 2.0, zf - 0.26, 0.1, Z - A - 0.2, 0.14, BESI, 0.01);
                }
            }
            balok(m, 0.0, A, zf, 1.96, 0.05, H + 0.4, c, 0.006);
            lembar(m, |u, v| [mix(-0.95, 0.95, u), A - 0.55 * v, zf + H + 0.4 + 0.1 * v], 1, 1, c, true);
            balok(m, 0.0, Z, zf, 1.92, 0.05, H - 0.05, c, 0.006);
            for x in [-0.6, 0.0, 0.6] {
                if l < 2 {
                    balok(m, x, Z + 0.035, zf + 0.05, 0.08, 0.04, H - 0.18, tone(c, 0.85), 0.01);
                }
            }
            // a load of broken stone
            let R = dice(31);
            lembar(
                m,
                |u, v| {
                    let x = 2.0 * u - 1.0;
                    let y = 2.0 * v - 1.0;
                    [
                        x * 0.95,
                        mix(A + 0.05, Z - 0.05, v),
                        zf + H - 0.14 + 0.42 * (1.0 - x * x) * (1.0 - pow(y, 4.0)) + 0.03 * sin(u * 31.0) * sin(v * 47.0),
                    ]
                },
                if l != 0 { 5 } else { 14 },
                if l != 0 { 6 } else { 24 },
                cat(0.25, 0.22, 0.18),
                false,
            );
            if !(l != 0) {
                for _ in 0..90 {
                    let x = R.r() * 1.7 - 0.85;
                    let v = R.r();
                    let k = 0.05 + 0.06 * R.r();
                    let q = 0.18 + 0.16 * R.r();
                    bola(
                        m,
                        x,
                        mix(A + 0.15, Z - 0.15, v),
                        zf + H - 0.12 + 0.42 * (1.0 - sq(x / 0.95)) * (1.0 - pow(2.0 * v - 1.0, 4.0)),
                        k,
                        cat(q, q * 0.92, q * 0.8),
                        6,
                        0.75,
                    );
                }
            }
            balok(m, 0.0, Z - 0.25, 0.55, 1.9, 0.09, 0.12, WARNA.putih, 0.012);
            buritan_truk(m, Z - 0.25, "plat3");
        },
        None,
    )
}
fn bak_pikap(m: &Mesh, l: usize, warna: Warna, A: f64, Z: f64, zf: f64, H: f64) {
    let gelapan = tone(warna, 0.82);
    // the bed: floor, ribbed sides, the gate at the back, the rail behind the cab
    balok(m, 0.0, (A + Z) / 2.0, zf - 0.07, 1.68, Z - A, 0.07, gelapan, 0.008);
    for s in [-1.0, 1.0] {
        balok(m, s * 0.83, (A + Z) / 2.0, zf - 0.02, 0.035, Z - A, H, warna, 0.006);
        balok(m, s * 0.835, (A + Z) / 2.0, zf + H - 0.05, 0.06, Z - A, 0.05, warna, 0.012);
        if l == 0 {
            for i in 0..9 {
                balok(m, s * 0.852, mix(A + 0.16, Z - 0.16, (i as f64) / 8.0), zf + 0.03, 0.014, 0.05, H - 0.1, gelapan, 0.005);
            }
            for i in 0..6 {
                pipa(
                    m,
                    [
                        [s * 0.87, mix(A + 0.2, Z - 0.2, (i as f64) / 5.0) - 0.04, zf - 0.03],
                        [s * 0.89, mix(A + 0.2, Z - 0.2, (i as f64) / 5.0), zf - 0.05],
                        [s * 0.87, mix(A + 0.2, Z - 0.2, (i as f64) / 5.0) + 0.04, zf - 0.03],
                    ],
                    0.006,
                    BESI,
                    5,
                );
            }
        }
    }
    balok(m, 0.0, Z, zf - 0.02, 1.66, 0.035, H, warna, 0.006);
    balok(m, 0.0, Z + 0.005, zf + H - 0.05, 1.7, 0.055, 0.05, warna, 0.012);
    if l < 2 {
        for i in 0..5 {
            balok(m, -0.6 + (i as f64) * 0.3, Z + 0.022, zf + 0.03, 0.05, 0.014, H - 0.1, gelapan, 0.005);
        }
        for s in [-1.0, 1.0] {
            pipa(m, [[s * 0.76, A + 0.05, zf], [s * 0.76, A + 0.05, zf + 0.95]], 0.02, BESI, 7);
        }
        for z in [0.6, 0.94] {
            pipa(m, [[-0.76, A + 0.05, zf + z], [0.76, A + 0.05, zf + z]], 0.018, BESI, 7);
        }
    }
    balok(m, 0.0, A, zf - 0.02, 1.66, 0.035, H, warna, 0.006);
}
// ------------------------------------------------------------------ motorbikes
pub fn elips(y: f64, z: f64, a: f64, b: f64, n: usize, p: f64, x: f64) -> Vec<V3> {
    (0..n)
        .map(|i| {
            let q = (i as f64) / (n as f64) * TAU;
            let c = cos(q);
            let s = sin(q);
            [x + a * sign(c) * pow(c.abs(), 2.0 / p), y, z - b * sign(s) * pow(s.abs(), 2.0 / p)]
        })
        .collect::<Vec<_>>()
}
pub fn rodamotor(m: &Mesh, y: f64, z: f64, r: f64, w: f64, l: usize, jari: usize) {
    let n = match l {
        0 => 36,
        1 => 14,
        _ => 10,
    };
    let rr = r - w * 0.95;
    let q = bikin(|o| {
        if l > 0 {
            bubut(o, 0., 0., 0., [[rr, -w * 0.34], [r, -w * 0.35], [r, w * 0.35], [rr, w * 0.34], [rr, -w * 0.34]], n, BAN, 1., 1.);
            bubut(o, 0., 0., 0., [[rr - 0.015, -w * 0.33], [rr, -w * 0.34], [rr, w * 0.34], [rr - 0.015, w * 0.33]], n, KROM, 1., 1.);
            if l > 1 {
                return;
            }
        } else {
            bubut(
                o,
                0.0,
                0.0,
                0.0,
                [
                    [rr, -w * 0.3],
                    [r - w * 0.35, -w * 0.5],
                    [r - w * 0.1, -w * 0.36],
                    [r, 0.0],
                    [r - w * 0.1, w * 0.36],
                    [r - w * 0.35, w * 0.5],
                    [rr, w * 0.3],
                    [rr, -w * 0.3],
                ],
                n,
                BAN,
                1.0,
                1.0,
            );
            bubut(
                o,
                0.0,
                0.0,
                0.0,
                [
                    [rr - 0.018, -w * 0.32],
                    [rr + 0.006, -w * 0.34],
                    [rr + 0.006, w * 0.34],
                    [rr - 0.018, w * 0.32],
                    [rr - 0.022, 0.0],
                    [rr - 0.018, -w * 0.32],
                ],
                n,
                KROM,
                1.0,
                1.0,
            );
        }
        bubut(
            o,
            0.0,
            0.0,
            0.0,
            [[0.02, -0.075], [0.055, -0.06], [0.06, 0.02], [0.03, 0.05], [0.02, 0.075], [0.0, 0.076]],
            if l != 0 { 8 } else { 14 },
            ALU,
            1.0,
            1.0,
        );
        bubut(o, 0.0, 0.0, 0.0, [[0.0, -0.075], [0.02, -0.075]], 8, ALU, 1.0, 1.0);
        if !(l != 0) && y < 0.0 {
            // The rotor turns with the front hub. The caliper stays on the fork.
            bubut(o, 0.0, 0.0, 0.041, [[0.036, 0.0], [0.113, 0.0], [0.113, 0.005], [0.036, 0.005]], n, ALU, 1.0, 1.0);
            for i in 0..18 {
                let t = (i as f64) / 18.0 * TAU;
                bubut(o, 0.097 * cos(t), 0.097 * sin(t), 0.046, [[0.005, 0.0], [0.0, 0.0005]], 6, BESI, 1.0, 1.0);
            }
        }
        for i in 0..if l != 0 { 7 } else { jari } {
            let t = (i as f64) / (if l != 0 { 7.0 } else { jari as f64 }) * TAU;
            let e = if i % 2 != 0 { 1.0 } else { -1.0 };
            pipa(
                o,
                [[0.05 * cos(t + e * 0.5), 0.05 * sin(t + e * 0.5), e * 0.035], [(rr - 0.012) * cos(t), (rr - 0.012) * sin(t), 0.0]],
                if l != 0 { 0.005 } else { 0.0022 },
                KROM,
                3,
            );
        }
    });
    putar(m, || pasang(m, &q, Pasang { y, z, roll: PI / 2.0, ..Default::default() }));
    if !(l != 0) && y < 0.0 {
        balok(m, 0.058, y + 0.066, z + 0.042, 0.048, 0.064, 0.074, BESI, 0.012);
    }
}
/// the step-through ("bebek"): the most common machine on any road of the country. a: its colour
pub fn bebek(m: &Mesh, a: Warna, l: usize, plat: &str) {
    let n = match l {
        0 => 20,
        1 => 8,
        _ => 6,
    };
    let ya = -0.62;
    let yb = 0.62;
    let r = 0.285;
    let b = otomotif(a[0], a[1], a[3]);
    let H = KARET;
    rodamotor(m, ya, r, r, 0.075, l, 18);
    rodamotor(m, yb, r, r, 0.085, l, 18);
    // front: fork, mudguard, the shield with its two wings, lamp and handlebar
    for s in [-1.0, 1.0] {
        pipa(m, [[s * 0.075, ya, r], [s * 0.075, ya + 0.13, 0.62]], [0.022, 0.024], ALU, if l != 0 { 5 } else { 9 });
        if l < 2 {
            pipa(m, [[s * 0.075, ya + 0.045, 0.4], [s * 0.075, ya + 0.13, 0.64]], 0.03, BESI, if l != 0 { 5 } else { 9 });
        }
    }
    lembar(
        m,
        |u, v| {
            let t = -0.35 + 2.1 * v;
            let x = 2.0 * u - 1.0;
            let R = r + 0.05 - 0.035 * x * x;
            [x * 0.062, ya - R * sin(t - 0.9), r + R * cos(t - 0.9)]
        },
        if l != 0 { 3 } else { 6 },
        if l != 0 { 6 } else { 12 },
        b,
        true,
    );
    // the steering head and its cover
    kulitan(
        m,
        [[-0.4, 0.55, 0.06, 0.05], [-0.42, 0.68, 0.085, 0.09], [-0.36, 0.86, 0.09, 0.08], [-0.33, 0.95, 0.07, 0.05]].peta(|[y, z, w, d], _| {
            (0..n)
                .map(|i| {
                    let q = (i as f64) / (n as f64) * TAU;
                    [w * cos(q), y + d * sin(q), z]
                })
                .collect::<Vec<_>>()
        }),
        b,
        Kulitan::default(),
    );
    for s in [-1.0, 1.0] {
        lembar(
            m,
            |u, v| {
                let z = mix(0.88, 0.32, v);
                let x = 0.05 + u * (0.13 + 0.1 * sin(min(1.0, v * 1.25) * 2.2));
                let y = -0.42 + 0.2 * v + 0.2 * u * u + 0.05 * sin(v * 3.0);
                [s * x, y, z]
            },
            if l != 0 { 3 } else { 7 },
            if l != 0 { 4 } else { 12 },
            |_u: f64, v: f64| if v > 0.86 { H } else { b },
            true,
        );
    }
    if !(l != 0) {
        for s in [-1.0, 1.0] {
            lembar(
                m,
                |u, v| {
                    let z = mix(0.8, 0.52, v);
                    let x = 0.12 + u * 0.07;
                    [s * x, -0.418 + 0.2 * ((0.88 - z) / 0.56) + 0.2 * sq(0.55 + 0.4 * u), z]
                },
                3,
                6,
                WARNA.putih,
                true,
            );
        }
    }
    // A swept handlebar cowl, with the indicator lenses in the cheeks.
    kulitan(
        m,
        [
            [-0.518, 0.979, 0.097, 0.053],
            [-0.484, 0.986, 0.146, 0.071],
            [-0.42, 1., 0.171, 0.074],
            [-0.354, 1.016, 0.135, 0.057],
            [-0.288, 1.022, 0.076, 0.027],
        ]
        .peta(|[y, z, w, h], _| elips(y, z, w, h, n, 2.55, 0.)),
        b,
        Kulitan { ends: [1., 1.], ..Default::default() },
    );
    let lens = |x: f64, z| [x, -0.527 + 0.012 * sq(x / 0.092) + 0.21 * (z - 0.973), z];
    panel(m, l, lens, 1., &[[-0.074, 0.935], [0.074, 0.935], [0.099, 1.025], [-0.099, 1.025]], 0.025, tone(LENSA, 0.48), 0.006);
    if l == 0 {
        reflektor(m, |u, v| add(lens((2. * u - 1.) * (0.061 + 0.021 * v), 0.942 + 0.075 * v), [0., -0.012, 0.]));
        balok(m, 0., -0.478, 0.782, 0.219, 0.041, 0.087, BESI, 0.006);
        for z in [0.716, 0.742] {
            pipa(m, [[-0.055, -0.483, z + 0.019], [0., -0.509, z], [0.055, -0.483, z + 0.019]], 0.008, KARET, 5);
        }
    }
    for s in [-1.0, 1.0] {
        pipa(m, lengkung([[s * 0.1, -0.4, 1.02], [s * 0.2, -0.38, 1.035], [s * 0.35, -0.33, 1.01]], 5), 0.011, KROM, if l != 0 { 5 } else { 8 });
        pipa(m, [[s * 0.24, -0.368, 1.03], [s * 0.36, -0.328, 1.008]], 0.018, H, if l != 0 { 5 } else { 8 });
        if l > 1 {
            continue;
        }
        pipa(m, [[s * 0.21, -0.39, 1.03], [s * 0.36, -0.4, 0.99]], 0.005, ALU, 4);
        pipa(m, lengkung([[s * 0.2, -0.39, 1.04], [s * 0.24, -0.42, 1.14], [s * 0.3, -0.42, 1.21]], 5), 0.005, BESI, 5);
        pasang(
            m,
            &bikin(|o| {
                bubut(o, 0.0, 0.0, 0.0, [[0.0, 0.0], [0.05, 0.004], [0.056, 0.016], [0.05, 0.02]], if l != 0 { 8 } else { 14 }, H, 1.2, 0.8);
                bubut(o, 0.0, 0.0, 0.0195, [[0.05, 0.0], [0.0, 0.001]], if l != 0 { 8 } else { 14 }, LAMPU, 1.2, 0.8);
            }),
            Pasang { x: s * 0.3, y: -0.42, z: 1.22, tilt: -PI / 2.0, ..Default::default() },
        );
        let cheek = |x: f64, z| [x, -0.521 + 0.55 * (x.abs() - 0.093), z];
        panel(m, l, cheek, 1., &[[s * 0.093, 0.95], [s * 0.146, 0.974], [s * 0.15, 1.018], [s * 0.111, 1.025]], 0.009, JINGGA, 0.004);
    }
    // body under the seat, side covers, tail
    kulitan(
        m,
        [
            [-0.3, 0.42, 0.055, 0.06],
            [-0.16, 0.44, 0.06, 0.07],
            [-0.02, 0.52, 0.085, 0.13],
            [0.12, 0.57, 0.115, 0.15],
            [0.34, 0.62, 0.12, 0.13],
            [0.56, 0.69, 0.1, 0.085],
            [0.76, 0.75, 0.065, 0.05],
            [0.86, 0.775, 0.035, 0.025],
        ]
        .peta(|[y, z, w, h], _| elips(y, z, w, h, n, 2.6, 0.0)),
        |i: usize, _| if i < 2 { H } else { b },
        Kulitan::default(),
    );
    // the long seat
    kulitan(
        m,
        [
            [-0.1, 0.71, 0.05, 0.02],
            [-0.05, 0.725, 0.095, 0.035],
            [0.12, 0.735, 0.125, 0.04],
            [0.3, 0.75, 0.13, 0.045],
            [0.38, 0.775, 0.13, 0.05],
            [0.6, 0.795, 0.12, 0.045],
            [0.74, 0.805, 0.09, 0.03],
            [0.78, 0.805, 0.05, 0.015],
        ]
        .peta(|[y, z, w, h], _| elips(y, z, w, h, n, 3.0, 0.0)),
        H,
        Kulitan::default(),
    );
    if l > 1 {
        // Keep the engine, swing arm and tail silhouette. Individual springs,
        // foot pegs and the exhaust are below pixel size at this distance.
        balok(m, 0., 0.014, 0.235, 0.227, 0.29, 0.189, ALU, 0.);
        balok(m, 0., 0.799, 0.688, 0.158, 0.186, 0.078, REM, 0.);
        balok(m, 0., 0.854, 0.494, 0.213, 0.034, 0.194, H, 0.);
        for s in [-1., 1.] {
            pipa(m, [[s * 0.075, 0.14, 0.33], [s * 0.09, yb, r], [s * 0.11, 0.5, 0.613]], 0.019, BESI, 4);
        }
        return;
    }
    if !(l != 0) {
        pipa(m, lengkung([[-0.13, 0.5, 0.76], [-0.13, 0.78, 0.83], [0.0, 0.9, 0.85], [0.13, 0.78, 0.83], [0.13, 0.5, 0.76]], 14), 0.011, ALU, 7);
    }
    // engine, crank case, exhaust
    pasang(
        m,
        &bikin(|o| {
            bubut(
                o,
                0.0,
                0.0,
                0.0,
                if l != 0 {
                    vec![[0.0, 0.0], [0.055, 0.0], [0.06, 0.2], [0.0, 0.2]]
                } else {
                    larik![([0.0, 0.0]), ([0.05, 0.0]), @(0..7).map(|i| [[0.05, (i as f64) * 0.022 + 0.01], [0.066, (i as f64) * 0.022 + 0.012], [0.066, (i as f64) * 0.022 + 0.02], [0.05, (i as f64) * 0.022 + 0.022]]).collect::<Vec<_>>().concat(), ([0.056, 0.18]), ([0.05, 0.215]), ([0.0, 0.22])]
                },
                if l != 0 { 8 } else { 16 },
                ALU,
                1.0,
                1.0,
            );
        }),
        Pasang { y: -0.05, z: 0.335, tilt: 1.42, ..Default::default() },
    );
    pasang(
        m,
        &bikin(|o| {
            bubut(
                o,
                0.0,
                0.0,
                -0.13,
                [[0.0, 0.0], [0.09, 0.008], [0.105, 0.03], [0.105, 0.23], [0.09, 0.252], [0.0, 0.26]],
                if l != 0 { 8 } else { 18 },
                ALU,
                1.25,
                1.0,
            )
        }),
        Pasang { y: 0.05, z: 0.325, roll: PI / 2.0, ..Default::default() },
    );
    pipa(m, lengkung([[0.05, -0.26, 0.31], [0.08, -0.24, 0.2], [0.12, -0.02, 0.19], [0.13, 0.22, 0.24]], 9), 0.014, KROM, if l != 0 { 5 } else { 8 });
    pipa(
        m,
        [[0.13, 0.2, 0.235], [0.135, 0.26, 0.25], [0.14, 0.62, 0.33], [0.142, 0.78, 0.365], [0.142, 0.8, 0.37]],
        [0.016, 0.036, 0.042, 0.04, 0.012],
        KROM,
        if l != 0 { 6 } else { 12 },
    );
    // swing arm, chain cover and springs
    for s in [-1.0, 1.0] {
        pipa(m, [[s * 0.075, 0.14, 0.33], [s * 0.09, yb, r]], 0.016, BESI, if l != 0 { 4 } else { 7 });
        pipa(m, [[s * 0.1, 0.6, 0.33], [s * 0.115, 0.5, 0.6]], 0.011, KROM, if l != 0 { 4 } else { 7 });
        if !(l != 0) {
            pipa(
                m,
                (0..73)
                    .map(|i| {
                        let t = (i as f64) / 72.0;
                        let q = t * TAU * 9.0;
                        [s * mix(0.101, 0.114, t) + 0.024 * cos(q), mix(0.585, 0.515, t) + 0.024 * sin(q), mix(0.36, 0.56, t)]
                    })
                    .collect::<Vec<_>>(),
                0.004,
                if s > 0.0 { MERAH } else { MERAH },
                4,
            );
        }
        pipa(m, [[s * 0.05, -0.02, 0.27], [s * 0.249, -0.03, 0.275]], 0.012, H, if l != 0 { 5 } else { 8 });
        if l < 2 {
            pipa(m, [[s * 0.09, 0.36, 0.34], [s * 0.2, 0.37, 0.345]], 0.012, H, if l != 0 { 5 } else { 8 });
        }
    }
    balok(m, -0.088, 0.34, 0.3, 0.02, 0.52, 0.09, BESI, 0.012);
    // back mudguard, lamp, plate
    lembar(
        m,
        |u, v| {
            let t = -0.35 + 1.9 * v;
            let x = 2.0 * u - 1.0;
            let R = r + 0.065 - 0.03 * x * x;
            [x * 0.07, yb + R * sin(t), r + R * cos(t)]
        },
        if l != 0 { 3 } else { 6 },
        if l != 0 { 5 } else { 10 },
        H,
        true,
    );
    balok(m, 0.0, 0.875, 0.7, 0.13, 0.05, 0.065, REM, 0.018);
    for s in [-1.0, 1.0] {
        bola(m, s * 0.1, 0.88, 0.7, 0.025, SEIN, if l != 0 { 6 } else { 10 }, 1.0);
    }
    balok(m, 0.0, 0.93, 0.5, 0.25, 0.006, 0.11, H, 0.0);
    belakang(m, plat, 0.0, 0.936, 0.505, 0.24, 0.1, 0.0);
    if l < 2 {
        pasang(m, &bikin(|o| poster(o, plat, 0.0, 0.0, 0.0, 0.2, 0.075, 0.0)), Pasang { y: -0.511, z: 0.79, tilt: 0.1, ..Default::default() });
    }
}
pub const GRIP: [f64; 3] = [0.3, -0.35, 1.035];
pub const PIJAK: [f64; 3] = [0.204, -0.01, 0.37];
pub fn pengemudi(m: &Mesh, l: usize, mut o: Pengendara) {
    o.kiri.di = Some(GRIP);
    o.kanan.di = Some([-GRIP[0], GRIP[1], GRIP[2]]);
    o.kakiKiri.di = Some(PIJAK);
    o.kakiKanan.di = Some([-PIJAK[0], PIJAK[1], PIJAK[2]]);
    pasang(m, &pengendara(l, o), Pasang::default());
}
/// v 0: a young man alone. 1: a couple. 2: a farmer bringing grass home. 3: the greengrocer on wheels. 4: a woman in a headscarf. 5: nobody on it, standing beside the road
pub fn motor(l: usize, v: usize) -> Mesh {
    selesai(
        l,
        |m| {
            let W = [
                cat(0.012, 0.012, 0.014),
                cat(0.5, 0.012, 0.01),
                cat(0.02, 0.07, 0.3),
                cat(0.5, 0.02, 0.012),
                cat(0.6, 0.58, 0.55),
                cat(0.02, 0.14, 0.32),
            ][v];
            bebek(m, W, l, if v % 3 == 0 { "plat" } else { "plat2" });
            if l < 2 {
                // The kickstand folds back along the chain guard when someone rides.
                let foot = if v == 5 { [-0.2, 0.16, 0.01] } else { [-0.135, 0.33, 0.225] };
                pipa(m, [[-0.08, 0.08, 0.24], foot], 0.01, BESI, 5);
                balok(m, foot[0], foot[1], foot[2] - 0.008, 0.039, 0.055, 0.012, BESI, 0.);
            }
            if v == 5 {
                return;
            }
            if v == 0 {
                pengemudi(
                    m,
                    l,
                    Pengendara {
                        bibit: 3.0,
                        helm: WARNA.merah,
                        baju: polos(0.045, 0.06, 0.09),
                        bawah: Bawah { jenis: "celana", warna: Bahan::Cat(polos(0.05, 0.075, 0.14)), sampai: Some(1.92), ..Default::default() },
                        alas: "sepatu",
                        ..Default::default()
                    },
                );
            }
            if v == 1 {
                pengemudi(
                    m,
                    l,
                    Pengendara { bibit: 5.0, helm: WARNA.hitam, baju: polos(0.3, 0.045, 0.03), di: [0.0, 0.1, 0.86], ..Default::default() },
                );
                pasang(
                    m,
                    &pengendara(
                        l,
                        Pengendara {
                            bibit: 8.0,
                            wanita: 1.0,
                            kulit: KULIT.LANGSAT,
                            helm: cat(0.62, 0.3, 0.34),
                            baju: polos(0.5, 0.33, 0.36),
                            di: [0.0, 0.47, 0.91],
                            condong: 0.12,
                            yaw: 0.35,
                            kiri: Tangan { di: Some([0.16, 0.16, 1.02]), telapak: Some([-1.0, 0.0, 0.0]), ..Pengendara::default().kiri },
                            kanan: Tangan { di: Some([-0.16, 0.16, 1.02]), telapak: Some([1.0, 0.0, 0.0]), ..Pengendara::default().kanan },
                            kakiKiri: Kaki { di: Some([0.2, 0.33, 0.45]), ..Pengendara::default().kakiKiri },
                            kakiKanan: Kaki { di: Some([-0.2, 0.33, 0.45]), ..Pengendara::default().kakiKanan },
                            ..Default::default()
                        },
                    ),
                    Pasang::default(),
                );
            }
            if v == 2 {
                pengemudi(
                    m,
                    l,
                    Pengendara {
                        bibit: 11.0,
                        kulit: KULIT.GELAP,
                        helm: cat(0.5, 0.5, 0.47),
                        baju: polos(0.12, 0.16, 0.1),
                        di: [0.0, 0.06, 0.86],
                        bawah: Bawah { jenis: "celana", warna: Bahan::Cat(polos(0.1, 0.085, 0.06)), sampai: Some(1.5), ..Default::default() },
                        ..Default::default()
                    },
                );
                hijauan::pakan(m, l);
            }
            if v == 3 {
                pengemudi(
                    m,
                    l,
                    Pengendara {
                        bibit: 14.0,
                        helm: WARNA.biru,
                        baju: polos(0.1, 0.24, 0.3),
                        di: [0.0, 0.04, 0.86],
                        condong: 0.2,
                        ..Default::default()
                    },
                );
                // two wooden boxes, a rack over them with greens, and plastic bags hanging from everything
                for s in [-1, 1] {
                    balok(m, (s as f64) * 0.37, 0.58, 0.42, 0.36, 0.74, 0.52, papan(0.26, 0.17, 0.09), 0.012);
                    if l < 2 {
                        for z in [0.44, 0.88] {
                            balok(m, (s as f64) * 0.37, 0.58, z, 0.385, 0.765, 0.04, PINUS, 0.006);
                        }
                    }
                    hijauan::sawi(m, s as f64, l);
                }
                balok(m, 0.0, 0.62, 0.92, 0.44, 0.6, 0.1, PINUS, 0.01);
                for s in [-1.0, 1.0] {
                    for y in [0.3, 0.92] {
                        tiang(m, [s * 0.5, y, 0.9], [s * 0.5, y, 1.62], 0.022, JATI, 0.022, 0.008);
                    }
                }
                for s in [-1.0, 1.0] {
                    tiang(m, [s * 0.5, 0.28, 1.6], [s * 0.5, 0.94, 1.6], 0.022, JATI, 0.022, 0.008);
                }
                for y in [0.3, 0.92] {
                    tiang(m, [-0.52, y, 1.62], [0.52, y, 1.62], 0.022, JATI, 0.022, 0.008);
                }
                hijauan::dagangan(m, l);
            }
            if v == 4 {
                pengemudi(
                    m,
                    l,
                    Pengendara {
                        bibit: 21.0,
                        wanita: 1.0,
                        kulit: KULIT.LANGSAT,
                        helm: cat(0.5, 0.34, 0.36),
                        baju: polos(0.16, 0.3, 0.32),
                        bawah: Bawah { jenis: "celana", warna: Bahan::Cat(polos(0.05, 0.05, 0.06)), sampai: Some(1.95), ..Default::default() },
                        condong: 0.18,
                        ..Default::default()
                    },
                );
            }
        },
        Some(Gelap { cell: if l != 0 { 0.08 } else { 0.03 }, reach: 0.8, floor: false, dark: 0.85, ..Default::default() }),
    )
}
// ------------------------------------------------------------------ beside the road
/// the cart that sells meatball soup: glass case with noodles and balls, pot with steam, hanging bowls
pub fn gerobak(l: usize) -> Mesh {
    selesai(
        l,
        |m| {
            let c = cat(0.03, 0.17, 0.4);
            let w = 1.5;
            let d = 0.72;
            balok(m, 0.0, 0.0, 0.42, w, d, 0.5, c, 0.015);
            poster(m, "bakso", 0.0, -d / 2.0 - 0.004, 0.45, 0.88, 0.44, 0.0);
            for s in [-1.0, 1.0] {
                balok(m, s * 0.6, -d / 2.0 - 0.006, 0.46, 0.2, 0.012, 0.4, WARNA.putih, 0.004);
            }
            balok(m, 0.0, 0.0, 0.92, w + 0.1, d + 0.08, 0.035, logam(0.55, 0.56, 0.57), 0.006);
            for x in [-0.72, 0.72] {
                for y in [-0.32, 0.32] {
                    tiang(m, [x, y, 0.95], [x, y, 1.95], 0.03, WARNA.putih, 0.03, 0.008);
                }
            }
            // glass case
            for x in [-0.7, -0.02] {
                for y in [-0.3, 0.1] {
                    tiang(m, [x, y, 0.95], [x, y, 1.42], 0.018, ALU, 0.018, 0.008);
                }
            }
            for z in [1.18, 1.42] {
                balok(m, -0.36, -0.1, z, 0.72, 0.44, 0.012, if z > 1.3 { ALU } else { WARNA.putih }, 0.0);
            }
            if l < 2 {
                let R = dice(3);
                for i in 0..34 {
                    bola(
                        m,
                        -0.64 + 0.56 * R.r(),
                        -0.26 + 0.3 * R.r(),
                        1.215 + 0.03 * ((i as f64) % 3.0),
                        0.026,
                        cat(0.24, 0.17, 0.12),
                        if l != 0 { 5 } else { 8 },
                        1.0,
                    );
                }
                for _ in 0..if l != 0 { 6 } else { 26 } {
                    pipa(
                        m,
                        lengkung(
                            [
                                [-0.6 + 0.5 * R.r(), -0.26 + 0.3 * R.r(), 0.965],
                                [-0.6 + 0.5 * R.r(), -0.26 + 0.3 * R.r(), 1.04],
                                [-0.6 + 0.5 * R.r(), -0.26 + 0.3 * R.r(), 0.965],
                            ],
                            6,
                        ),
                        0.006,
                        cat(0.62, 0.48, 0.2),
                        4,
                    );
                }
            }
            bubut(
                m,
                0.4,
                0.0,
                0.955,
                [[0.2, 0.0], [0.21, 0.02], [0.215, 0.26], [0.225, 0.27], [0.2, 0.265], [0.0, 0.262]],
                if l != 0 { 10 } else { 24 },
                KROM,
                1.0,
                1.0,
            );
            bubut(
                m,
                0.4,
                0.0,
                1.222,
                [[0.21, 0.0], [0.15, 0.045], [0.03, 0.065], [0.025, 0.09], [0.0, 0.095]],
                if l != 0 { 10 } else { 20 },
                KROM,
                1.0,
                1.0,
            );
            for i in 0..4 {
                toples(
                    m,
                    0.62 - (i as f64) * 0.12 * 0.9,
                    -0.28,
                    0.955,
                    if i % 2 != 0 { cat(0.5, 0.03, 0.01) } else { cat(0.05, 0.02, 0.01) },
                    0.16,
                    0.036,
                    WARNA.putih,
                );
            }
            // tin roof with a scalloped edge
            lembar(
                m,
                |u, v| {
                    let y = mix(-0.62, 0.55, v);
                    let x = mix(-0.95, 0.95, u);
                    [x, y, 1.97 + 0.16 * (1.0 - sq(2.0 * v - 1.0)) + (if l != 0 { 0.0 } else { 0.008 * sin(u * 150.0) })]
                },
                if l != 0 { 4 } else { 96 },
                if l != 0 { 3 } else { 8 },
                WARNA.merah,
                true,
            );
            kain(
                m,
                "lukis",
                |u, v| [mix(-0.95, 0.95, u), -0.63 + 0.01 * sin(u * 40.0), mix(1.78, 1.98, v) + (1.0 - v) * 0.03 * sin(u * 30.0).abs()],
                if l != 0 { 8 } else { 40 },
                2,
                [1.0, 1.0],
                0.3,
                true,
            );
            for s in [-1.0, 1.0] {
                let q = bikin(|o| rodamotor(o, 0.0, 0.0, 0.3, 0.05, l, 16));
                pasang(m, &q, Pasang { x: s * 0.62, y: 0.1, z: 0.3, ..Default::default() });
            }
            pipa(m, [[-0.74, 0.34, 0.6], [-0.74, 0.34, 0.02]], 0.02, JATI, 6);
            for s in [-1.0, 1.0] {
                tiang(m, [s * 0.4, 0.36, 0.84], [s * 0.4, 0.8, 0.86], 0.035, JATI, 0.035, 0.008);
            }
            tiang(m, [-0.46, 0.79, 0.86], [0.46, 0.79, 0.86], 0.03, JATI, 0.03, 0.008);
            if l < 2 {
                ember(m, 0.95, 0.5, 0.0, WARNA.hijau);
                ember(m, 1.22, 0.36, 0.0, WARNA.merah);
                galon(m, -1.02, 0.45, 0.0);
            }
        },
        None,
    )
}
/// the digger. arm stretched over the front
pub fn ekskavator(l: usize) -> Mesh {
    selesai(
        l,
        |m| {
            let c = cat(0.72, 0.36, 0.01);
            let n = if l != 0 { 8 } else { 18 };
            for s in [-1.0, 1.0] {
                // a track: shoes on a loop round two wheels
                let L = 1.25;
                let r = 0.38;
                let loop_ = |t: f64| {
                    let P = 4.0 * L + TAU * r;
                    let mut d = (t % 1.0 + 1.0) % 1.0 * P;
                    if d < 2.0 * L {
                        return [-L + d, 2.0 * r, 0.0];
                    }
                    d -= 2.0 * L;
                    if d < PI * r {
                        return [L + r * sin(d / r), r + r * cos(d / r), d / r];
                    }
                    d -= PI * r;
                    if d < 2.0 * L {
                        return [L - d, 0.0, PI];
                    }
                    d -= 2.0 * L;
                    [-L - r * sin(d / r), r - r * cos(d / r), PI + d / r]
                };
                let N = if l != 0 { 20 } else { 52 };
                for i in 0..N {
                    let [y, z, a] = loop_((i as f64) / (N as f64));
                    pasang(
                        m,
                        &bikin(|o| {
                            balok(o, 0.0, 0.0, -0.03, 0.5, (4.0 * L + TAU * r) / (N as f64) * 0.9, 0.05, BESI, 0.006);
                            if !(l != 0) {
                                balok(o, 0.0, 0.0, 0.02, 0.5, 0.025, 0.035, BESI, 0.004);
                            }
                        }),
                        Pasang { x: s * 1.05, y, z: z + 0.04, tilt: -a, ..Default::default() },
                    );
                }
                balok(m, s * 1.05, 0.0, 0.2, 0.3, 2.5, 0.42, tone(BESI, 1.4), 0.03);
                for y in [-L, L] {
                    pasang(
                        m,
                        &bikin(|o| {
                            bubut(
                                o,
                                0.0,
                                0.0,
                                -0.17,
                                [[0.0, 0.0], [0.3, 0.01], [0.33, 0.05], [0.33, 0.29], [0.3, 0.33], [0.0, 0.34]],
                                n,
                                BESI,
                                1.0,
                                1.0,
                            )
                        }),
                        Pasang { x: s * 1.05, y, z: 0.42, roll: PI / 2.0, ..Default::default() },
                    );
                }
                if !(l != 0) {
                    for i in 0..5 {
                        pasang(
                            m,
                            &bikin(|o| {
                                bubut(
                                    o,
                                    0.0,
                                    0.0,
                                    -0.18,
                                    [[0.0, 0.0], [0.11, 0.01], [0.12, 0.03], [0.12, 0.33], [0.11, 0.35], [0.0, 0.36]],
                                    12,
                                    BESI,
                                    1.0,
                                    1.0,
                                )
                            }),
                            Pasang { x: s * 1.05, y: -0.84 + (i as f64) * 0.42, z: 0.19, roll: PI / 2.0, ..Default::default() },
                        );
                    }
                }
            }
            balok(m, 0.0, 0.0, 0.48, 1.8, 1.5, 0.3, BESI, 0.04);
            bubut(m, 0.0, 0.0, 0.78, [[0.62, 0.0], [0.64, 0.05], [0.64, 0.16], [0.0, 0.16]], n + 6, BESI, 1.0, 1.0);
            // house, engine hood, counterweight
            balok(m, 0.0, 0.35, 0.94, 2.4, 2.6, 0.2, BESI, 0.03);
            balok(m, 0.55, 0.75, 1.14, 1.3, 1.7, 0.85, c, 0.06);
            balok(m, -0.62, 1.0, 1.14, 1.0, 1.2, 0.9, c, 0.06);
            kulitan(
                m,
                [[1.14, 0.0], [1.24, 0.05], [1.9, 0.05], [2.02, 0.0]].peta(|[z, k], _| {
                    larik![@(0..18).map(|i| {
      let t = (i as f64) / 17.0 * PI;
      [1.2 * cos(t), 1.6 + (0.42 + k) * pow(sin(t), 0.6), z]
    }).collect::<Vec<_>>(), ([-1.2, 1.4, z]), ([1.2, 1.4, z])]
                }),
                cat(0.03, 0.03, 0.032),
                Kulitan::default(),
            );
            if !(l != 0) {
                for i in 0..7 {
                    balok(m, 1.205, 0.35 + (i as f64) * 0.13, 1.35, 0.012, 0.06, 0.42, BESI, 0.0);
                }
            }
            pipa(m, [[0.7, 1.05, 1.95], [0.7, 1.05, 2.3], [0.7, 1.12, 2.36]], 0.05, BESI, if l != 0 { 6 } else { 10 });
            // cab
            let kab = [[-1.13, -0.95], [-0.25, -0.95], [-0.25, 0.42], [-1.13, 0.42]];
            for [x, y] in kab.tiap() {
                tiang(m, [x, y, 1.14], [x, y + (if y < 0.0 { 0.12 } else { 0.0 }), 2.62], 0.07, c, 0.07, 0.008);
            }
            balok(m, -0.69, -0.2, 2.6, 0.98, 1.4, 0.08, c, 0.03);
            balok(m, -0.69, -0.26, 1.1, 0.95, 1.42, 0.4, c, 0.03);
            flat(m, [[-1.1, -0.93, 1.5], [-0.28, -0.93, 1.5], [-0.28, -0.84, 2.58], [-1.1, -0.84, 2.58]], TEMBUS);
            flat(m, [[-1.14, 0.4, 1.5], [-1.14, -0.9, 1.5], [-1.14, -0.82, 2.58], [-1.14, 0.4, 2.58]], TEMBUS);
            flat(m, [[-0.24, -0.9, 1.5], [-0.24, 0.4, 1.5], [-0.24, 0.4, 2.58], [-0.24, -0.82, 2.58]], TEMBUS);
            flat(m, [[-0.28, 0.43, 1.5], [-1.1, 0.43, 1.5], [-1.1, 0.43, 2.58], [-0.28, 0.43, 2.58]], TEMBUS);
            // boom, stick, bucket and the rams
            let x = 0.12;
            let batang = |P: &[[f64; 3]], w: f64| {
                let rings = (0..P.len()).map(|i| {
                    let [y, z, h] = P[i];
                    let a = P[i.saturating_sub(1)];
                    let b = P[(P.len() - 1).min(i + 1)];
                    let t = nrm([0.0, b[0] - a[0], b[1] - a[1]]);
                    let u = [-t[2], t[1]];
                    [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]]
                        .peta(|[p, q], _| [x + p * w * 1.0, y + u[0] * h * q * 0.5, z + u[1] * h * q * 0.5])
                });
                kulitan(m, rings.collect::<Vec<_>>(), c, Kulitan::default())
            };
            batang(&[[-0.55, 1.5, 0.34], [-1.3, 2.5, 0.5], [-2.3, 3.45, 0.55], [-3.4, 3.62, 0.46], [-4.6, 3.3, 0.3]], 0.17);
            batang(&[[-4.0, 3.75, 0.3], [-4.55, 3.4, 0.42], [-4.95, 2.5, 0.34], [-5.25, 1.35, 0.22]], 0.13);
            let ram = |A: V3, B: V3| {
                let C = A.peta(|v, i| mix(v, B[i], 0.55));
                pipa(m, [A, C], 0.065, c, if l != 0 { 6 } else { 12 });
                pipa(m, [C, B], 0.036, KROM, if l != 0 { 6 } else { 10 });
            };
            for s in [-1.0, 1.0] {
                ram([x + s * 0.26, -0.85, 1.25], [x + s * 0.26, -2.0, 3.0]);
            }
            ram([x, -2.5, 3.9], [x, -4.0, 3.86]);
            ram([x, -4.65, 3.75], [x, -5.42, 1.85]);
            lembar(
                m,
                |u, v| {
                    let t = -0.5 + 3.4 * v;
                    [x + (u - 0.5) * 1.0, -5.15 + 0.42 * cos(t) - 0.12, 0.98 + 0.42 * sin(t) * -1.0 + 0.1]
                },
                4,
                if l != 0 { 5 } else { 12 },
                BESI,
                true,
            );
            for s in [-1.0, 1.0] {
                let P = (0..9)
                    .map(|i| {
                        let t = -0.5 + 3.4 * (i as f64) / 8.0;
                        [x + s * 0.5, -5.27 + 0.42 * cos(t), 1.08 - 0.42 * sin(t)]
                    })
                    .collect::<Vec<_>>();
                flat_n(m, if s < 0.0 { P } else { P.balik() }, BESI, [s, 0.0, 0.0]);
            }
            for i in 0..5 {
                balok(m, x - 0.42 + (i as f64) * 0.21, -5.68, 1.0, 0.08, 0.2, 0.06, ALU, 0.01);
            }
        },
        None,
    )
}
// ------------------------------------------------------------------ boats
/// the outrigger ("jukung") of the Sine fishermen: high painted bows, bamboo floats, an outboard, nets. v: its colours. kering: hauled up on two beams
pub fn jukung(l: usize, v: usize, kering: bool) -> Mesh {
    selesai(
        l,
        |m| {
            let [luar, garis, lis, dalam] = [
                [cat(0.62, 0.62, 0.58), cat(0.02, 0.12, 0.42), cat(0.5, 0.02, 0.012), cat(0.04, 0.3, 0.3)],
                [cat(0.02, 0.15, 0.4), cat(0.7, 0.42, 0.02), cat(0.62, 0.62, 0.58), cat(0.4, 0.03, 0.02)],
                [cat(0.02, 0.26, 0.14), cat(0.62, 0.62, 0.58), cat(0.6, 0.16, 0.012), cat(0.55, 0.42, 0.06)],
                [cat(0.45, 0.03, 0.02), cat(0.62, 0.6, 0.55), cat(0.02, 0.09, 0.3), cat(0.05, 0.22, 0.4)],
            ][v % 4];
            let L = 4.1;
            let nx = if l != 0 { 10 } else { 30 };
            let nr = if l != 0 { 6 } else { 12 };
            let W = |t: f64| 0.56 * pow(1.0 - pow(t.abs(), 2.7), 0.75) + 0.012;
            let top = |t: f64| 0.62 + 0.62 * pow(t.abs(), 3.2) * (if t < 0.0 { 1.25 } else { 0.95 });
            let low = |t: f64| -0.12 + 0.6 * pow(t.abs(), 3.4);
            // one half round of the hull, from edge over keel to edge
            let half = |t: f64, k: f64, e: f64| {
                let q = (k - 0.5) * PI;
                let s = sin(q);
                let c = cos(q);
                let h = top(t) - low(t);
                [(W(t) - e) * sign(s) * pow(s.abs(), 0.62), t * L, top(t) - (h - e) * pow(c, 0.78)]
            };
            // the painted bands end sharply: two points where they meet
            let batas = [0.86, 0.66, 0.32].datar(|h, _| [0.5 - h / 2.0, 0.5 + h / 2.0]);
            let K = urutkan(
                larik![@(0..nr + 1).map(|k| (k as f64) / (nr as f64)).collect::<Vec<_>>().saring(|k, _| batas.semua(|b, _| (b - k).abs() > 0.02)).peta(|k, _| [k, k]), @batas.datar(|b, _| [[b, b - 0.01], [b, b + 0.01]])],
                |a, b| nz(a[0] - b[0], a[1] - b[1]),
            );
            let kulit = |e: f64, way: f64, col: &dyn Fn(f64, f64) -> Warna| {
                let mut id = vec![];
                for i in 0..=nx {
                    let t = clamp((i as f64) / (nx as f64) * 2.0 - 1.0, -0.999, 0.999);
                    for [k, c] in K.tiap() {
                        let d = 1e-3;
                        let a = half(clamp(t - d, -1.0, 1.0), k, e);
                        let b = half(clamp(t + d, -1.0, 1.0), k, e);
                        let u0 = half(t, max(0.0, k - d), e);
                        let u1 = half(t, min(1.0, k + d), e);
                        let n = nrm(cross(sub(b, a), sub(u1, u0)));
                        id.push(m.add(half(t, k, e), n.peta(|q, _| q * way), col(t, c)));
                    }
                }
                for i in 0..nx {
                    for k in 0..K.len() - 1 {
                        let o = i * K.len() + k;
                        let p = o + K.len();
                        if way > 0.0 {
                            m.quad(id[o], id[p], id[p + 1], id[o + 1]);
                        } else {
                            m.quad(id[o], id[o + 1], id[p + 1], id[p]);
                        }
                    }
                }
            };
            kulit(0.0, 1.0, &|_t: f64, k: f64| {
                let h = (k - 0.5).abs() * 2.0;
                if h > 0.86 { lis } else { if h > 0.66 { garis } else { if h > 0.32 { luar } else { tone(garis, 0.8) } } }
            });
            if l < 2 {
                kulit(0.035, -1.0, &|_, _| dalam);
            }
            for s in [-1.0, 1.0] {
                pipa(
                    m,
                    (0..if l != 0 { 9 } else { 25 })
                        .map(|i| {
                            let t = -0.985 + 1.97 * (i as f64) / (if l != 0 { 8.0 } else { 24.0 });
                            [s * W(t), t * L, top(t) + 0.01]
                        })
                        .collect::<Vec<_>>(),
                    0.032,
                    lis,
                    if l != 0 { 5 } else { 8 },
                );
                // floats of thick bamboo on two bent beams
                pipa(
                    m,
                    lengkung(
                        [[s * 2.1, -2.5, 0.14], [s * 2.16, -1.4, 0.02], [s * 2.16, 1.4, 0.02], [s * 2.1, 2.4, 0.1]],
                        if l != 0 { 5 } else { 14 },
                    ),
                    0.085,
                    cat(0.6, 0.56, 0.42),
                    if l != 0 { 6 } else { 10 },
                );
            }
            for y in [-1.5, 1.3] {
                pipa(
                    m,
                    lengkung([[-2.15, y, 0.1], [-1.5, y, 0.66], [0.0, y, 0.84], [1.5, y, 0.66], [2.15, y, 0.1]], if l != 0 { 6 } else { 16 }),
                    0.05,
                    if l != 0 { BAMBU } else { kayu(0.36, 0.25, 0.1) },
                    if l != 0 { 5 } else { 8 },
                );
            }
            // bow and stern posts, thwarts, mast with a flag, engine, nets
            for s in [-1.0, 1.0] {
                let z = top(s);
                pipa(
                    m,
                    lengkung(
                        [
                            [0.0, s * (L - 0.06), low(s) + 0.3],
                            [0.0, s * (L + 0.05), z - 0.1],
                            [0.0, s * (L + 0.02), z + 0.24],
                            [0.0, s * (L - 0.1), z + 0.42],
                        ],
                        8,
                    ),
                    [0.05, 0.05, 0.05, 0.05, 0.045, 0.04, 0.036, 0.03, 0.02],
                    if s < 0.0 { garis } else { lis },
                    if l != 0 { 5 } else { 8 },
                );
            }
            for y in [-2.2, -0.4, 0.6, 2.2] {
                balok(m, 0.0, y, 0.42, W(y / L) * 1.96, 0.24, 0.035, PINUS, 0.006);
            }
            if l < 2 {
                // a painted eye to see the way
                for s in [-1.0, 1.0] {
                    let P = half(-0.8, if s > 0.0 { 0.86 } else { 0.14 }, 0.0);
                    let q = bikin(|o| {
                        bubut(o, 0.0, 0.0, 0.0, [[0.085, 0.0], [0.08, 0.012], [0.0, 0.014]], 14, WARNA.putih, 1.5, 0.9);
                        bubut(o, 0.0, 0.0, 0.01, [[0.04, 0.0], [0.036, 0.01], [0.0, 0.012]], 12, WARNA.hitam, 1.0, 1.0);
                    });
                    pasang(m, &q, Pasang { x: P[0] + s * 0.012, y: P[1], z: P[2], roll: s * PI / 2.0, yaw: 0.16 * s, ..Default::default() });
                }
                pipa(m, [[0.0, -0.42, 0.44], [0.0, -0.42, 2.55]], [0.034, 0.02], BAMBU, 7);
                lembar(
                    m,
                    |u, w| [0.02 + 0.75 * u, -0.42 + 0.07 * sin(u * 7.0) * u, 2.5 - 0.5 * w - 0.05 * u],
                    if l != 0 { 3 } else { 9 },
                    4,
                    |_u: f64, w: f64| if w < 0.49 { cat(0.55, 0.012, 0.012) } else { cat(0.7, 0.69, 0.66) },
                    true,
                );
                balok(m, 0.0, 3.25, 0.72, 0.26, 0.42, 0.34, BESI, 0.05);
                pipa(m, [[0.0, 3.4, 0.85], [0.05, 4.7, 0.05]], 0.022, ALU, 6);
                bubut(m, 0.05, 4.68, 0.0, [[0.0, 0.0], [0.09, 0.02], [0.1, 0.05], [0.0, 0.07]], 8, ALU, 1.0, 1.0);
                let R = dice(8 + v);
                for i in 0..if l != 0 { 5 } else { 16 } {
                    pipa(
                        m,
                        (0..9)
                            .map(|k| {
                                let a = (k as f64) / 8.0 * TAU + (i as f64);
                                [
                                    0.3 * cos(a) * (0.6 + 0.4 * R.r()),
                                    1.55 + 0.34 * sin(a) * (0.6 + 0.4 * R.r()),
                                    0.2 + 0.025 * (i as f64) + 0.03 * R.r(),
                                ]
                            })
                            .collect::<Vec<_>>(),
                        0.022,
                        cat(0.03, 0.2 + 0.06 * R.r(), 0.16),
                        4,
                    );
                }
                for i in 0..5 {
                    bola(m, -0.2 + 0.1 * (i as f64), 1.9, 0.52, 0.055, SEIN, if l != 0 { 6 } else { 9 }, 1.0);
                }
            }
            if kering {
                for y in [-1.9, 1.9] {
                    balok(m, 0.0, y, low(y / L) - 0.2, 1.7, 0.22, 0.2, JATI, 0.015);
                }
            }
        },
        Some(Gelap { cell: if l != 0 { 0.12 } else { 0.0 }, reach: 1.4, floor: false, dark: 0.85, ..Default::default() }),
    )
}
