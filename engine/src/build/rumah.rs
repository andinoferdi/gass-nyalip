//! The houses and stalls beside the road, built the way they are built on the south coast of Java: low clay-tiled limasan and gabled houses with a deep veranda, stalls of bamboo and painted board, the watch post, the small prayer house and the open hall of the fishermen.
//! Front towards -y, floor at z = 0, footing down to -1. l 0: everything, every roof tile by itself. l 1: from about fifty metres. l 2: from far away.
#![allow(non_snake_case)]
use crate::build::alat::*;
use crate::build::perabot::*;

#[derive(Clone, Copy)]
pub struct Tapak {
    pub h: f64,
    pub a: Warna,
}
#[derive(Clone, Copy)]
pub struct Dinding {
    pub t: f64,
    pub dalam: Warna,
    pub foot: Option<Tapak>,
    pub step: f64,
}
impl Default for Dinding {
    fn default() -> Self {
        Dinding { t: 0.13, dalam: DALAM, foot: None, step: 0.55 }
    }
}
#[derive(Clone, Copy)]
pub struct Jendela {
    pub a: Warna,
    pub buka: bool,
    pub teralis: bool,
}
impl Default for Jendela {
    fn default() -> Self {
        Jendela { a: JATI, buka: false, teralis: true }
    }
}
#[derive(Clone, Copy)]
pub struct Pintu {
    pub a: Warna,
    pub buka: f64,
}
impl Default for Pintu {
    fn default() -> Self {
        Pintu { a: JATI, buka: 0.0 }
    }
}
#[derive(Clone, Copy)]
pub struct Atap {
    pub warna: Option<V3>,
    pub usuk: bool,
    pub lis: Option<Warna>,
    pub y: f64,
    pub ujung: bool,
}
impl Default for Atap {
    fn default() -> Self {
        Atap { warna: None, usuk: true, lis: None, y: 0.0, ujung: true }
    }
}
pub const BATU: [f64; 4] = tembok(0.27, 0.255, 0.23);
pub const LANTAI: [f64; 4] = cat(0.5, 0.42, 0.33);
pub const DALAM: [f64; 4] = tembok(0.4, 0.37, 0.31);
/// a flat piece cut into small ones, so that the shade in its corners has points to sit on
pub fn bidang(m: &Mesh, [A, B, C, D]: [V3; 4], a: Warna, step: f64, n: Option<V3>) {
    let L = |p: [f64; 3], q: [f64; 3]| hypot(&[p[0] - q[0], p[1] - q[1], p[2] - q[2]]);
    let nu = 1usize.max(round(max(L(A, B), L(D, C)) / step) as usize);
    let nv = 1usize.max(round(max(L(A, D), L(B, C)) / step) as usize);
    let e = [B[0] - A[0], B[1] - A[1], B[2] - A[2]];
    let f = [D[0] - A[0], D[1] - A[1], D[2] - A[2]];
    let c = [e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0]];
    let l = nz(hypot(&c), 1.0);
    let N = n.unwrap_or(c.peta(|v, _| v / l));
    let mut id = vec![];
    for j in 0..=nv {
        for i in 0..=nu {
            let u = (i as f64) / (nu as f64);
            let v = (j as f64) / (nv as f64);
            id.push(m.add([0, 1, 2].peta(|k, _| mix(mix(A[k], B[k], u), mix(D[k], C[k], u), v)), N, a));
        }
    }
    for j in 0..nv {
        for i in 0..nu {
            let o = j * (nu + 1) + i;
            m.quad(id[o], id[o + 1], id[o + nu + 2], id[o + nu + 1]);
        }
    }
}
pub fn alas(m: &Mesh, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, a: Warna, step: f64) {
    bidang(m, [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]], a, step, None)
}
/// a wall along x whose outer side faces -y, with holes [x0, x1, z0, z1] and their thick edges
pub fn dinding(m: &Mesh, x0: f64, x1: f64, z0: f64, z1: f64, y: f64, holes: &[[f64; 4]], a: Warna, o: Dinding) {
    let Dinding { t, dalam, foot, step, .. } = o;
    let mut X = larik![(x0), (x1), @holes.datar(|h, _| [h[0], h[1]])];
    X.sort_by(|p, q| urut(p - q));
    X.dedup();
    let mut i = 0;
    while i + 1 < X.len() {
        let mid = (X[i] + X[i + 1]) / 2.0;
        let mut cut = holes.saring(|h, _| h[0] < mid && h[1] > mid);
        cut.sort_by(|p, q| urut(p[2] - q[2]));
        let mut z = z0;
        let put = |b: f64, c: f64| {
            if c - b < 1e-4 {
                return;
            }
            let parts = match foot {
                Some(foot) if b < z0 + foot.h && c > z0 + foot.h => vec![[b, z0 + foot.h], [z0 + foot.h, c]],
                _ => vec![[b, c]],
            };
            for [p, q] in parts.tiap() {
                let col = foot.filter(|foot| q <= z0 + foot.h + 1e-4).map_or(a, |foot| foot.a);
                bidang(m, [[X[i], y, p], [X[i + 1], y, p], [X[i + 1], y, q], [X[i], y, q]], col, step, None);
            }
            bidang(m, [[X[i + 1], y + t, b], [X[i], y + t, b], [X[i], y + t, c], [X[i + 1], y + t, c]], dalam, step * 1.6, None);
        };
        for h in cut.tiap() {
            put(z, h[2]);
            z = h[3];
        }
        put(z, z1);
        i += 1;
    }
    for [a0, a1, b0, b1] in holes.tiap() {
        flat_n(m, [[a0, y, b0], [a0, y + t, b0], [a0, y + t, b1], [a0, y, b1]], a, [1.0, 0.0, 0.0]);
        flat_n(m, [[a1, y + t, b0], [a1, y, b0], [a1, y, b1], [a1, y + t, b1]], a, [-1.0, 0.0, 0.0]);
        flat_n(m, [[a0, y, b1], [a0, y + t, b1], [a1, y + t, b1], [a1, y, b1]], a, [0.0, 0.0, -1.0]);
        if b0 > z0 + 0.02 {
            flat_n(m, [[a0, y + t, b0], [a0, y, b0], [a1, y, b0], [a1, y + t, b0]], a, [0.0, 0.0, 1.0]);
        }
    }
}
pub fn kusen(m: &Mesh, x0: f64, x1: f64, z0: f64, z1: f64, y: f64, a: Warna, b: f64, low: bool) {
    let d = 0.17;
    let c = y + 0.055;
    balok(m, x0 - b / 2.0 + 0.01, c, z0, b, d, z1 - z0, a, 0.008);
    balok(m, x1 + b / 2.0 - 0.01, c, z0, b, d, z1 - z0, a, 0.008);
    balok(m, (x0 + x1) / 2.0, c, z1 - 0.01, x1 - x0 + 2.0 * b, d + 0.02, b, tone(a, 1.05), 0.008);
    if low {
        balok(m, (x0 + x1) / 2.0, c - 0.02, z0 - b + 0.01, x1 - x0 + 2.0 * b, d + 0.06, b, a, 0.008);
    }
}
/// a leaf of slats, as in the old Dutch-Javanese windows and doors
pub fn krepyak(m: &Mesh, x: f64, y: f64, z: f64, w: f64, h: f64, a: Warna, slats: bool) {
    let f = 0.055;
    for s in [-1.0, 1.0] {
        balok(m, x + s * (w / 2.0 - f / 2.0), y, z, f, 0.035, h, a, 0.005);
    }
    for q in [0.0, h * 0.5 - f / 2.0, h - f] {
        balok(m, x, y, z + q, w - 2.0 * f, 0.033, f, a, 0.005);
    }
    if !slats {
        flat_n(m, [[x - w / 2.0, y, z], [x + w / 2.0, y, z], [x + w / 2.0, y, z + h], [x - w / 2.0, y, z + h]], tone(a, 0.7), [0.0, -1.0, 0.0]);
        return;
    }
    for [b0, b1] in [[f, h * 0.5 - f / 2.0], [h * 0.5 + f / 2.0, h - f]] {
        let n = ((b1 - b0) / 0.052).floor() as usize;
        for i in 0..n {
            let q = z + b0 + ((i as f64) + 0.5) * (b1 - b0) / (n as f64);
            lembar(m, |u, v| [x + (u - 0.5) * (w - 2.0 * f), y - 0.016 + 0.034 * v, q - 0.02 + 0.044 * v], 1, 1, a, true);
        }
    }
}
/// a window: frame, two panes behind iron bars, a small light above; or shutters that stand open
pub fn jendela(m: &Mesh, x: f64, z: f64, w: f64, h: f64, y: f64, l: usize, o: Jendela) {
    let Jendela { a, buka, teralis, .. } = o;
    let x0 = x - w / 2.0;
    let x1 = x + w / 2.0;
    let z1 = z + h;
    if l > 1 {
        return;
    }
    kusen(m, x0, x1, z, z1, y, a, 0.07, true);
    let top = z + h * 0.74;
    balok(m, x, y + 0.055, top, w, 0.12, 0.05, a, 0.006);
    balok(m, x, y + 0.055, z, 0.05, 0.12, top - z, a, 0.006);
    flat_n(m, [[x0, y + 0.075, z], [x1, y + 0.075, z], [x1, y + 0.075, z1], [x0, y + 0.075, z1]], kaca, [0.0, -1.0, 0.0]);
    poster(m, "jendela", x, y + 0.074 - 0.02 * 0.0, z + h * 0.02, w * 0.98, h * 0.7, 0.12);
    flat_n(m, [[x0, y + 0.068, z], [x0 + w * 0.3, y + 0.068, z], [x0 + w * 0.34, y + 0.068, top], [x0, y + 0.068, top]], kaca, [0.0, -1.0, 0.0]);
    if l != 0 {
        return;
    }
    for s in [-1.0, 1.0] {
        let c = x + s * w / 4.0;
        let b = w / 2.0 - 0.05;
        for q in [z + 0.02, top - 0.05] {
            balok(m, c, y + 0.05, q, b, 0.03, 0.04, a, 0.004);
        }
        for q in [c - b / 2.0 + 0.02, c + b / 2.0 - 0.02] {
            balok(m, q, y + 0.05, z + 0.02, 0.035, 0.03, top - z - 0.03, a, 0.004);
        }
    }
    if teralis {
        let c = WARNA.putih;
        for i in 1..6 {
            pipa(m, [[mix(x0, x1, (i as f64) / 6.0), y + 0.03, z], [mix(x0, x1, (i as f64) / 6.0), y + 0.03, top]], 0.006, c, 5);
        }
        for q in [0.3, 0.68] {
            pipa(m, [[x0, y + 0.03, mix(z, top, q)], [x1, y + 0.03, mix(z, top, q)]], 0.006, c, 5);
        }
    }
    if buka {
        for s in [-1.0, 1.0] {
            let q = bikin(|m| krepyak(m, w * 0.25, 0.0, 0.0, w / 2.0, top - z, a, true));
            pasang(
                m,
                &q,
                Pasang { x: if s < 0.0 { x0 } else { x1 }, y: y - 0.03, z, yaw: if s < 0.0 { -2.45 } else { -0.7 + 0.01 }, ..Default::default() },
            );
        }
    }
}
/// a door of two leaves with raised panels
pub fn pintu(m: &Mesh, x: f64, w: f64, h: f64, y: f64, l: usize, o: Pintu) {
    let Pintu { a, buka, .. } = o;
    if l > 1 {
        return;
    }
    let x0 = x - w / 2.0;
    let x1 = x + w / 2.0;
    let n = if w > 1.1 { 2 } else { 1 };
    kusen(m, x0, x1, 0.0, h, y, a, 0.08, false);
    if !(buka != 0.0) || (l != 0) {
        flat_n(m, [[x0, y + 0.09, 0.0], [x1, y + 0.09, 0.0], [x1, y + 0.09, h], [x0, y + 0.09, h]], tone(a, 0.55), [0.0, -1.0, 0.0]);
    }
    for i in 0..n {
        let b = w / (n as f64);
        let q = bikin(|m| {
            balok(m, b / 2.0, 0.0, 0.01, b - 0.012, 0.036, h - 0.02, tone(a, 0.92), 0.006);
            for [p, k] in [[0.07, 0.24], [0.36, 0.28], [0.69, 0.24]] {
                balok(m, b / 2.0, -0.02, h * p, b - 0.2, 0.02, h * k, tone(a, 1.1), 0.009);
                balok(m, b / 2.0, -0.032, h * p + 0.05, b - 0.3, 0.02, h * k - 0.1, tone(a, 1.22), 0.012);
            }
            bola(m, b - 0.07, -0.05, h * 0.47, 0.022, logam(0.62, 0.5, 0.22), 8, 1.0);
        });
        let open = if ((buka != 0.0) && !(l != 0)) && i == 0 { buka } else { 0.0 };
        pasang(
            m,
            &q,
            if i != 0 {
                Pasang { x: x1, y: y + 0.06, z: 0.0, yaw: 0.0, flip: -1.0, ..Default::default() }
            } else {
                Pasang { x: x0, y: y + 0.06, z: 0.0, yaw: open, ..Default::default() }
            },
        );
    }
}
/// rafters, laths and the boards along the eaves, then the tiles. P: eaves A B, ridge C D
pub fn atap(m: &Mesh, P: [V3; 4], l: usize, seed: usize, o: Atap) {
    let Atap { warna, usuk, lis, .. } = o;
    let warna = warna.unwrap_or(GENTENG);
    let [A, B, C, D] = P;
    genteng(m, A, B, C, D, l, seed, warna);
    let low = |p: [f64; 3]| [p[0], p[1], p[2] - 0.05];
    bidang(m, [low(B), low(A), low(D), low(C)], papan(0.2, 0.125, 0.068), if l != 0 { 3.0 } else { 0.7 }, None);
    if l > 1 {
        return;
    }
    if let Some(lis) = lis {
        let s = [B[0] - A[0], B[1] - A[1], 0.0];
        let L = hypot(&s);
        let q = bikin(|m| balok(m, L / 2.0, 0.012, -0.17, L, 0.024, 0.17, lis, 0.004));
        pasang(m, &q, Pasang { x: A[0], y: A[1], z: A[2] + 0.03, yaw: atan2(s[1], s[0]), ..Default::default() });
    }
    if !usuk || (l != 0) {
        return;
    }
    let n = 2usize.max(round(hypot(&[B[0] - A[0], B[1] - A[1]]) / 0.48) as usize);
    for i in 0..=n {
        let t = ((i as f64) + 0.02) / ((n as f64) + 0.04);
        let p = A.peta(|v, k| mix(v, B[k], t));
        // straight up the slope, not towards the ridge end
        let up = [0, 1, 2].peta(|k, _| (D[k] + C[k]) / 2.0 - (A[k] + B[k]) / 2.0);
        let q = min(0.42, 0.9);
        let e = p.peta(|v, k| v + up[k] * q * min(1.0, 1.6 * min(t, 1.0 - t) + 0.25));
        tiang(m, [p[0], p[1], p[2] - 0.095], [e[0], e[1], e[2] - 0.095], 0.045, kayu(0.21, 0.13, 0.07), 0.07, 0.0);
    }
}
pub fn limasan(m: &Mesh, W: f64, D: f64, z: f64, H: f64, r: f64, l: usize, seed: usize, o: Atap) {
    let x = W / 2.0;
    let y = D / 2.0;
    let y0 = nz(o.y, 0.0);
    let P = |a: f64, b: f64, c: f64| [a, b + y0, c];
    let R0 = P(-r, 0.0, z + H);
    let R1 = P(r, 0.0, z + H);
    let E = [P(-x, -y, z), P(x, -y, z), P(x, y, z), P(-x, y, z)];
    atap(m, [E[0], E[1], R1, R0], l, seed, o);
    atap(m, [E[2], E[3], R0, R1], l, seed + 1, o);
    atap(m, [E[1], E[2], R1, R1], l, seed + 2, o);
    atap(m, [E[3], E[0], R0, R0], l, seed + 3, o);
    let c = o.warna.map_or(BUBUNGAN, |c| [c[0] * 0.92, c[1] * 0.9, c[2] * 0.9]);
    bubungan(m, [R0[0] - 0.08, R0[1], R0[2] + 0.03], [R1[0] + 0.08, R1[1], R1[2] + 0.03], l, c, 0.12);
    for (a, b) in [(E[0], R0), (E[1], R1), (E[2], R1), (E[3], R0)] {
        bubungan(m, [a[0], a[1], a[2] + 0.05], [b[0], b[1], b[2] + 0.03], l, c, 0.1);
    }
    if l < 2 && o.ujung != false {
        for (p, s) in [(R0, -1.0), (R1, 1.0)] {
            // the turned-up ends of the ridge
            let q = bikin(|m| {
                potong(
                    m,
                    [[-0.02, 0.0], [0.24, 0.02], [0.3, 0.2], [0.36, 0.42], [0.2, 0.26], [0.08, 0.2], [-0.02, 0.16]],
                    -0.045,
                    0.045,
                    bata(0.34, 0.11, 0.055),
                    0.012,
                    bata(0.34, 0.11, 0.055),
                )
            });
            pasang(m, &q, Pasang { x: p[0], y: p[1], z: p[2] + 0.04, flip: s, ..Default::default() });
        }
    }
}
/// veranda roof: a lower strip in front of the wall
pub fn emper(m: &Mesh, x: f64, y0: f64, z0: f64, y1: f64, z1: f64, l: usize, seed: usize, o: Atap) {
    atap(m, [[-x, y0, z0], [x, y0, z0], [x, y1, z1], [-x, y1, z1]], l, seed, o);
}
pub fn pondasi(m: &Mesh, x0: f64, x1: f64, y0: f64, y1: f64, l: usize, a: Warna) {
    let t = 0.09;
    alas(m, x0, x1, y0, y1, 0.0, a, if l != 0 { 2.0 } else { 0.6 });
    for P in [
        [[x0, y0, -1.0], [x1, y0, -1.0], [x1, y0, -t], [x0, y0, -t]],
        [[x1, y0, -1.0], [x1, y1, -1.0], [x1, y1, -t], [x1, y0, -t]],
        [[x1, y1, -1.0], [x0, y1, -1.0], [x0, y1, -t], [x1, y1, -t]],
        [[x0, y1, -1.0], [x0, y0, -1.0], [x0, y0, -t], [x0, y1, -t]],
    ] {
        bidang(m, P, BATU, if l != 0 { 3.0 } else { 0.5 }, None);
    }
    for [a0, b0, a1, b1] in [[x0, y0, x1, y0], [x1, y0, x1, y1], [x1, y1, x0, y1], [x0, y1, x0, y0]] {
        let L = hypot(&[a1 - a0, b1 - b0]);
        let q = bikin(|m| balok(m, L / 2.0, 0.02, -t, L + 0.05, 0.09, t + 0.004, tone(a, 0.86), 0.01));
        pasang(m, &q, Pasang { x: a0, y: b0, yaw: atan2(b1 - b0, a1 - a0), ..Default::default() });
    }
}
pub fn badan(m: &Mesh, X: f64, y0: f64, y1: f64, h: f64, l: usize, a: Warna, foot: Tapak, holesR: &[[f64; 4]], holesL: &[[f64; 4]]) {
    // the two side walls and the back, turned out of the plain wall
    let D = y1 - y0;
    let s = if l != 0 { 2.4 } else { 0.55 };
    for (yaw, x, y, L, hole) in [(PI / 2.0, X, y0, D, holesR), (-PI / 2.0, -X, y1, D, holesL), (PI, X, y1, 2.0 * X, &[])] {
        pasang(
            m,
            &bikin(|m| dinding(m, 0.0, L, 0.0, h, 0.0, hole, a, Dinding { foot: Some(foot), step: s, ..Default::default() })),
            Pasang { x, y, yaw, ..Default::default() },
        );
    }
}
/// the wooden limasan house: carved posts, shutters, a deep veranda
pub fn limas(l: usize) -> Mesh {
    selesai(l, |m| {
        let X = 4.1;
        let y0 = -0.9;
        let y1 = 3.9;
        let h = 2.85;
        let f = Tapak { h: 0.55, a: tembok(0.16, 0.3, 0.25) };
        let cream = tembok(0.62, 0.56, 0.42);
        let hijau = kayu(0.05, 0.2, 0.13);
        pondasi(m, -4.5, 4.5, -3.55, 4.15, l, LANTAI);
        let holes = if l > 1 { vec![] } else { vec![[-0.72, 0.72, 0.0, 2.2], [-3.2, -1.7, 0.75, 2.2], [1.7, 3.2, 0.75, 2.2]] };
        dinding(m, -X, X, 0.0, h, y0, &holes, cream, Dinding { foot: Some(f), step: if l != 0 { 2.4 } else { 0.5 }, ..Default::default() });
        badan(
            m,
            X,
            y0,
            y1,
            h,
            l,
            cream,
            f,
            &if l > 1 { vec![] } else { vec![[1.4, 2.7, 0.8, 2.1]] },
            &if l > 1 { vec![] } else { vec![[2.0, 3.3, 0.8, 2.1]] },
        );
        pintu(m, 0.0, 1.44, 2.2, y0, l, Pintu { a: hijau, buka: -1.9 });
        for x in [-2.45, 2.45] {
            jendela(m, x, 0.75, 1.5, 1.45, y0, l, Jendela { a: hijau, buka: true, teralis: true });
        }
        if l < 2 {
            for [yaw, x, y, c] in [[PI / 2.0, X, y0, 2.05], [-PI / 2.0, -X, y1, 2.65]] {
                pasang(
                    m,
                    &bikin(|m| jendela(m, c, 0.8, 1.3, 1.3, 0.0, l, Jendela { a: hijau, ..Default::default() })),
                    Pasang { x, y, yaw, ..Default::default() },
                );
            }
            // the dim room seen through the open leaf
            flat_n(
                m,
                [[-0.9, y0 + 1.6, 0.01], [0.9, y0 + 1.6, 0.01], [0.9, y0 + 1.6, 2.4], [-0.9, y0 + 1.6, 2.4]],
                tembok(0.05, 0.045, 0.036),
                [0.0, -1.0, 0.0],
            );
        }
        // main roof over the house, a flatter one over the veranda
        limasan(m, 9.7, 6.3, h - 0.02, 2.25, 2.3, l, 11, Atap { y: 1.5, lis: Some(hijau), ..Default::default() });
        let zv = h + 0.12;
        emper(m, 4.75, -4.15, 2.28, -1.3, zv, l, 23, Atap { lis: Some(hijau), ..Default::default() });
        if l < 2 {
            for s in [-1.0, 1.0] {
                flat_n(
                    m,
                    if s > 0.0 {
                        [[4.72, -4.1, 2.26], [4.72, -1.3, 2.26], [4.72, -1.3, zv]]
                    } else {
                        [[-4.72, -1.3, 2.26], [-4.72, -4.1, 2.26], [-4.72, -1.3, zv]]
                    },
                    papan(0.24, 0.15, 0.08),
                    [s, 0.0, 0.0],
                );
            }
        }
        // four posts on stone feet, with the slanting braces of the carpenters
        balok(m, 0.0, -3.25, 2.24, 9.2, 0.13, 0.17, JATIL, 0.012);
        for x in [-4.2, -1.45, 1.45, 4.2] {
            if l > 1 {
                m.kotak(x - 0.07, x + 0.07, -3.32, -3.18, 0.0, 2.3, JATI);
                continue;
            }
            bubut(m, x, -3.25, 0.0, [[0.2, 0.0], [0.2, 0.05], [0.14, 0.2], [0.11, 0.24]], 4, BATU, 1.0, 1.0);
            balok(m, x, -3.25, 0.22, 0.14, 0.14, 2.03, JATI, 0.02);
            if l != 0 {
                continue;
            }
            for [q, k] in [[0.3, 1.28], [0.62, 1.2], [1.86, 1.25]] {
                balok(m, x, -3.25, q + 0.12, 0.14 * k, 0.14 * k, 0.05, tone(JATI, 1.2), 0.012);
            }
            for s in [-1.0, 1.0] {
                if (x + s * 0.5).abs() > 4.3 {
                    continue;
                }
                let q = bikin(|m| {
                    potong(
                        m,
                        [[0.06, 0.0], [0.1, -0.02], [0.3, 0.2], [0.55, 0.36], [0.55, 0.42], [0.06, 0.42]],
                        -0.03,
                        0.03,
                        tone(JATI, 1.1),
                        0.008,
                        tone(JATI, 1.1),
                    )
                });
                pasang(m, &q, Pasang { x, y: -3.25, z: 1.82, flip: s, ..Default::default() });
            }
            tiang(m, [x, -3.2, 2.3], [x, y0, 2.6], 0.09, JATI, 0.09, 0.008);
        }
        // carved fretwork below the beam
        if !(l != 0) {
            for i in 0..40 {
                let x = -4.05 + (i as f64) * 8.1 / 39.0;
                if [-4.2, -1.45, 1.45, 4.2].ada(|p, _| (p - x).abs() < 0.1) {
                    continue;
                }
                potongKecil(m, x, -3.25, 2.24, hijau);
            }
        }
        if l > 1 {
            return;
        }
        for i in 0..2 {
            balok(m, 0.0, -3.72 - (i as f64) * 0.3, -0.22 - (i as f64) * 0.2, 1.9, 0.34, 0.16, LANTAI, 0.012);
        }
        if l != 0 {
            return;
        }
        kursi(m, 2.55, -1.75, 0.0, 0.1, "hijau");
        kursi(m, 3.45, -1.8, 0.0, -0.35, "hijau");
        meja(m, 3.0, -2.3, 0.0, 0.55, 0.5, 0.62, JATIL);
        botol(m, 2.92, -2.3, 0.62, cat(0.24, 0.09, 0.02), 0.24, WARNA.kuning);
        lincak(m, -2.6, -1.75, 0.0, 1.95, 0.85, 0.0);
        for (x, y, s) in [(-4.15, -3.72, 3), (-3.5, -3.75, 4), (3.6, -3.78, 9), (4.25, -3.74, 6), (-1.15, -3.78, 5), (1.15, -3.78, 8)] {
            pot(m, x, y, -0.35, s, 1.15);
        }
        sandal(m, 0.35, -3.3, 0.0, 0.3, WARNA.biru);
        sandal(m, -0.4, -3.35, 0.0, -0.4, WARNA.hitam);
        kurungan(m, 4.7, -2.6, -0.45, true);
        lampuan(m, 0.0, -2.2, 2.55, 0.2);
        parabola(m, -3.2, 4.35, 1.9, 2.4, 0.8);
    })
}
pub fn potongKecil(m: &Mesh, x: f64, y: f64, z: f64, a: Warna) {
    potong(
        m,
        [[x - 0.085, z], [x - 0.085, z - 0.07], [x - 0.04, z - 0.1], [x, z - 0.17], [x + 0.04, z - 0.1], [x + 0.085, z - 0.07], [x + 0.085, z]],
        y - 0.012,
        y + 0.012,
        a,
        0.0,
        a,
    )
}
pub fn selesai(l: usize, f: impl Fn(&Mesh)) -> Mesh {
    let m = bikin(f);
    if l < 2 {
        gelap(&m, Gelap { rays: if l != 0 { 10 } else { 16 }, cell: if l != 0 { 0.2 } else { 0.0 }, ..Default::default() });
    }
    m
}
/// the plastered village house: gable to the side, tiles on the front wall, columns, a neon-bright coat of paint. v: another colour and another plan
pub fn rumah(l: usize, v: usize) -> Mesh {
    selesai(l, |m| {
        let C = [
            [tembok(0.36, 0.56, 0.5), tembok(0.12, 0.26, 0.24), WARNA.putih],
            [tembok(0.66, 0.44, 0.24), tembok(0.3, 0.12, 0.06), JATI],
            [tembok(0.5, 0.58, 0.66), tembok(0.08, 0.16, 0.34), WARNA.putih],
        ][v];
        let X = 3.8;
        let y0 = -1.5;
        let y1 = 4.0;
        let h = 3.0;
        let f = Tapak { h: 0.72, a: C[1] };
        pondasi(m, -4.1, 4.1, -3.5, 4.2, l, if v == 1 { LANTAI } else { cat(0.56, 0.55, 0.5) });
        let xd = if v == 1 { 1.9 } else { -1.7 };
        let xw = if v == 1 { -1.4 } else { 1.6 };
        let ww = 2.0;
        dinding(
            m,
            -X,
            X,
            0.0,
            h,
            y0,
            &if l > 1 { vec![] } else { vec![[xd - 0.5, xd + 0.5, 0.0, 2.15], [xw - ww / 2.0, xw + ww / 2.0, 0.75, 2.3]] },
            C[0],
            Dinding { foot: Some(f), step: if l != 0 { 2.4 } else { 0.5 }, ..Default::default() },
        );
        badan(
            m,
            X,
            y0,
            y1,
            h,
            l,
            C[0],
            f,
            &if l > 1 { vec![] } else { vec![[1.6, 3.0, 0.9, 2.1]] },
            &if l > 1 { vec![] } else { vec![[2.2, 3.6, 0.9, 2.1]] },
        );
        pintu(m, xd, 1.0, 2.15, y0, l, Pintu { a: if v == 2 { kayu(0.3, 0.32, 0.33) } else { JATI }, ..Default::default() });
        jendela(m, xw, 0.75, ww, 1.55, y0, l, Jendela { a: C[2], ..Default::default() });
        if l < 2 {
            for [yaw, x, y, c] in [[PI / 2.0, X, y0, 2.3], [-PI / 2.0, -X, y1, 2.9]] {
                pasang(
                    m,
                    &bikin(|m| jendela(m, c, 0.9, 1.4, 1.2, 0.0, l, Jendela { a: C[2], ..Default::default() })),
                    Pasang { x, y, yaw, ..Default::default() },
                );
            }
        }
        // gable roof, ridge along the road, with the clay lattice in the gable
        let e = 4.3;
        let top = h + 2.35;
        let ym = 0.62;
        let cl = if v == 2 { [0.13, 0.15, 0.17] } else { [0.42, 0.14, 0.066] };
        let o = Atap { lis: Some(if C[2] == JATI { JATIL } else { WARNA.putih }), warna: Some(cl), ..Default::default() };
        atap(m, [[-e, -3.95, 2.62], [e, -3.95, 2.62], [e, ym, top], [-e, ym, top]], l, 31 + v, o);
        atap(m, [[e, 4.75, 2.7], [-e, 4.75, 2.7], [-e, ym, top], [e, ym, top]], l, 41 + v, o);
        bubungan(m, [-e - 0.03, ym, top + 0.05], [e + 0.03, ym, top + 0.05], l, cl.peta(|c, _| c * 0.92), 0.13);
        for s in [-1.0, 1.0] {
            let x = s * X;
            let G = [[x, y0, h], [x, y1, h], [x, ym, top - 0.12]];
            flat_n(m, if s > 0.0 { G } else { [G[1], G[0], G[2]] }, C[0], [s, 0.0, 0.0]);
            if l < 2 {
                // boards along the slanting edge of the roof
                for [a, b] in [[[s * e, -3.95, 2.6], [s * e, ym, top - 0.02]], [[s * e, 4.75, 2.68], [s * e, ym, top - 0.02]]] {
                    tiang(m, [a[0], a[1], a[2]], [b[0], b[1], b[2]], 0.03, if C[2] == JATI { JATIL } else { WARNA.putih }, 0.2, 0.004);
                }
                for j in 0..3 {
                    for i in 0..=j {
                        balok(
                            m,
                            x + s * 0.01,
                            ym + ((i as f64) - (j as f64) / 2.0) * 0.32,
                            top - 0.9 - (j as f64) * 0.32,
                            0.06,
                            0.2,
                            0.2,
                            tone(C[1], 0.5),
                            0.02,
                        );
                    }
                }
            }
        }
        // the front of the veranda: columns with a tiled foot and a low wall between them
        balok(m, 0.0, -3.3, 2.44, 8.1, 0.2, 0.24, C[0], 0.012);
        for x in [-3.85, if v == 1 { 0.2 } else { 0.0 }, 3.85] {
            if v == 1 && l < 2 {
                balok(m, x, -3.3, 0.0, 0.42, 0.42, 0.85, bata(0.3, 0.12, 0.07), 0.015);
                balok(m, x, -3.3, 0.85, 0.5, 0.5, 0.07, WARNA.putih, 0.012);
                bubut(m, x, -3.3, 0.9, [[0.16, 0.0], [0.13, 0.12], [0.115, 1.35], [0.14, 1.45], [0.17, 1.54]], 14, WARNA.putih, 1.0, 1.0);
            } else {
                balok(m, x, -3.3, 0.0, 0.3, 0.3, 2.45, C[0], 0.014);
                if l < 2 {
                    balok(m, x, -3.3, 0.0, 0.35, 0.35, 0.85, C[1], 0.012);
                    balok(m, x, -3.3, 2.3, 0.38, 0.38, 0.09, WARNA.putih, 0.012);
                }
            }
        }
        if l > 1 {
            return;
        }
        let [w0, w1] = if v == 1 { [-3.65, 0.0] } else { [0.15, 3.65] };
        balok(m, (w0 + w1) / 2.0, -3.3, 0.0, w1 - w0, 0.12, 0.45, C[1], 0.012);
        balok(m, (w0 + w1) / 2.0, -3.3, 0.45, w1 - w0, 0.18, 0.05, WARNA.putih, 0.01);
        if !(l != 0) {
            let mut x = w0 + 0.18;
            while x < w1 - 0.1 {
                bubut(m, x, -3.3, 0.5, [[0.035, 0.0], [0.05, 0.08], [0.028, 0.2], [0.05, 0.32], [0.035, 0.38]], 8, WARNA.putih, 1.0, 1.0);
                x += 0.26;
            }
        }
        if !(l != 0) {
            balok(m, (w0 + w1) / 2.0, -3.3, 0.88, w1 - w0, 0.14, 0.06, WARNA.putih, 0.01);
        }
        for i in 0..2 {
            balok(m, xd, -3.66 - (i as f64) * 0.3, -0.22 - (i as f64) * 0.2, 1.6, 0.34, 0.16, cat(0.5, 0.49, 0.45), 0.012);
        }
        if l != 0 {
            return;
        }
        kursi(m, xw - 0.7, -2.15, 0.0, 0.2, ["biru", "merah", "hijau"][v]);
        kursi(m, xw + 0.55, -2.2, 0.0, -0.25, ["biru", "merah", "hijau"][v]);
        sandal(m, xd + 0.2, -3.2, 0.0, 0.2, WARNA.merah);
        galon(m, xd + 0.85, -1.75, 0.0);
        for i in 0..5 {
            pot(m, mix(w0, w1, ((i as f64) + 0.5) / 5.0), -3.68, -0.38, 3 + i * 2 + v, 1.05 + 0.2 * ((i as f64) % 2.0));
        }
        toren(m, X + 1.0, 3.0, -0.5, 3.1);
        jemuran(m, -X - 1.6, 1.4, -0.45, 3.0, PI / 2.0, 2 + v);
        parabola(m, 2.6, 4.6, 2.1, 2.7, 0.7);
        lampuan(m, 0.0, -2.4, 2.6, 0.16);
        // the flag that stands in front of every house in August
        pipa(m, [[-4.35, -3.9, -0.5], [-4.35, -3.9, 4.4]], [0.028, 0.016], BAMBU, 7);
        bendera(m, -4.35, -3.9, 3.62, 1.05, 0.7);
    })
}
pub fn bendera(m: &Mesh, x: f64, y: f64, z: f64, w: f64, h: f64) {
    let n = 12;
    let mut id = vec![];
    for i in 0..=n {
        for q in [0.0, 0.499, 0.501, 1.0] {
            id.push(m.add(
                [x + (i as f64) / (n as f64) * w, y, z + q * h - 0.05 * sq((i as f64) / (n as f64))],
                [0.0, -1.0, 0.0],
                [(i as f64) / (n as f64), q, 25.0, 0.0],
            ));
        }
    }
    for i in 0..n {
        for q in [0, 2] {
            m.quad(id[i * 4 + q], id[i * 4 + 4 + q], id[i * 4 + 5 + q], id[i * 4 + 1 + q]);
        }
    }
}
pub fn gedekan(m: &Mesh, f: impl Fn(f64, f64) -> V3, nu: usize, nv: usize, rep: [f64; 2]) {
    kain(m, "gedek", f, nu, nv, rep, 0.0, true)
}
/// the food stall: bamboo posts, woven walls, a counter with a glass case, sachets on strings, benches in front
pub fn warung(l: usize) -> Mesh {
    selesai(l, |m| {
        let X = 3.1;
        let y0 = -1.7;
        let y1 = 2.4;
        pondasi(m, -3.4, 3.4, -2.2, 2.7, l, tembok(0.34, 0.32, 0.28));
        // walls of woven bamboo above boards
        let back = |yaw: f64, x: f64, y: f64, W: f64| {
            pasang(
                m,
                &bikin(|m| {
                    gedekan(m, |u, v| [mix(0.0, W, u), 0.0, mix(0.75, 2.55, v)], if l != 0 { 4 } else { 12 }, if l != 0 { 2 } else { 6 }, [4.0, 2.0]);
                    let n = if l != 0 { 1 } else { round(W / 0.16) as usize };
                    for i in 0..n {
                        balok(
                            m,
                            ((i as f64) + 0.5) * W / (n as f64),
                            0.0,
                            0.0,
                            W / (n as f64) - 0.008,
                            0.024,
                            0.76,
                            tone(kayu(0.09, 0.32, 0.42), 0.85 + 0.25 * ((i as f64) * 7.0 % 5.0) / 5.0),
                            if l != 0 { 0.0 } else { 0.004 },
                        );
                    }
                    balok(m, W / 2.0, -0.02, 0.74, W, 0.05, 0.06, PINUS, 0.006);
                }),
                Pasang { x, y, yaw, ..Default::default() },
            )
        };
        back(PI, X, y1, 2.0 * X);
        back(PI / 2.0, X, y0 + 0.9, y1 - y0 - 0.9);
        back(-PI / 2.0, -X, y1, y1 - y0 - 0.9);
        for [x, y] in [[-X, y0], [0.0, y0], [X, y0], [-X, y1], [X, y1], [-X, y0 + 0.9], [X, y0 + 0.9]] {
            pipa(m, [[x, y, -0.05], [x, y, if y == y0 { 2.6 } else { 3.0 }]], 0.05, BAMBU, if l != 0 { 5 } else { 10 });
        }
        for [y, z] in [[y0, 2.6], [y1, 3.0]] {
            pipa(m, [[-X - 0.25, y, z], [X + 0.25, y, z]], 0.045, BAMBU, if l != 0 { 5 } else { 9 });
        }
        // tiled roof falling to the back, an awning of striped sheeting to the front
        atap(m, [[X + 0.55, 3.05, 2.72], [-X - 0.55, 3.05, 2.72], [-X - 0.55, 0.1, 3.75], [X + 0.55, 0.1, 3.75]], l, 61, Atap::default());
        atap(m, [[-X - 0.55, -2.35, 2.62], [X + 0.55, -2.35, 2.62], [X + 0.55, 0.1, 3.75], [-X - 0.55, 0.1, 3.75]], l, 62, Atap::default());
        bubungan(m, [-X - 0.55, 0.1, 3.8], [X + 0.55, 0.1, 3.8], l, [0.37, 0.115, 0.055], 0.1);
        for s in [-1.0, 1.0] {
            flat_n(
                m,
                if s > 0.0 { [[X, y0, 2.6], [X, y1, 2.9], [X, 0.1, 3.68]] } else { [[-X, y1, 2.9], [-X, y0, 2.6], [-X, 0.1, 3.68]] },
                papan(0.3, 0.21, 0.12),
                [s, 0.0, 0.0],
            );
        }
        let tenda = |u: f64, v: f64| {
            [mix(-X - 0.5, X + 0.5, u), mix(-4.15, -2.3, v), mix(2.12, 2.62, v) - 0.11 * sin(v * PI) - 0.035 * sin(u * PI * 4.0).abs() * (1.0 - v)]
        };
        kain(m, "terpal", tenda, if l != 0 { 6 } else { 24 }, if l != 0 { 2 } else { 8 }, [3.0, 1.0], 0.55, true);
        for x in [-X - 0.4, 0.0, X + 0.4] {
            pipa(m, [[x, -4.1, -0.5], [x, -4.1, 2.12]], 0.032, BAMBU, if l != 0 { 5 } else { 8 });
        }
        if l > 1 {
            m.kotak(-2.9, 2.9, -1.75, -1.2, 0.0, 0.95, WARNA.kuning);
            return;
        }
        // the name of the place
        balok(m, 0.0, -2.42, 2.62, 3.9, 0.04, 1.02, WARNA.putih, 0.006);
        poster(m, "warung", 0.0, -2.443, 2.65, 3.82, 0.96, 0.0);
        // counter: painted boards, a slab on top, the glass case with what there is to eat
        balok(m, -0.5, -1.55, 0.0, 5.0, 0.6, 0.86, cat(0.6, 0.36, 0.03), 0.012);
        balok(m, -0.5, -1.55, 0.86, 5.15, 0.72, 0.045, PINUS, 0.01);
        poster(m, "toko", -1.4, -1.856, 0.1, 2.1, 0.66, 0.0);
        poster(m, "degan", 1.05, -1.856, 0.1, 1.3, 0.66, 0.0);
        let zc = 0.905;
        etalase(m, -2.1, -1.6, zc, 1.35, 0.5, 0.66, l);
        if l != 0 {
            return;
        }
        for i in 0..5 {
            toples(
                m,
                -1.12 + (i as f64) * 0.2,
                -1.68,
                zc,
                [cat(0.62, 0.42, 0.14), cat(0.66, 0.6, 0.42), cat(0.5, 0.16, 0.03), cat(0.68, 0.5, 0.1), cat(0.3, 0.13, 0.05)][i],
                0.25,
                0.085,
                [WARNA.merah, WARNA.hijau, WARNA.biru][i % 3],
            );
        }
        for i in 0..7 {
            botol(
                m,
                0.1 + (i as f64) * 0.115,
                -1.72,
                zc,
                [cat(0.3, 0.02, 0.012), cat(0.03, 0.2, 0.05), cat(0.55, 0.2, 0.02), cat(0.09, 0.035, 0.015)][i % 4],
                0.27,
                [WARNA.kuning, WARNA.merah][i % 2],
            );
        }
        for i in 0..6 {
            bubut(
                m,
                0.95 + (i as f64) % 3.0 * 0.1,
                -1.55 + (if i > 2 { 0.11 } else { 0.0 }),
                zc,
                [[0.026, 0.0], [0.036, 0.11], [0.033, 0.11], [0.024, 0.01], [0.0, 0.01]],
                10,
                [cat(0.33, 0.12, 0.03), cat(0.58, 0.55, 0.5)][i % 2],
                1.0,
                1.0,
            );
        }
        // thermos, kettle, stove
        bubut(m, 1.5, -1.5, zc, [[0.075, 0.0], [0.078, 0.24], [0.05, 0.3], [0.045, 0.36], [0.0, 0.365]], 14, WARNA.merah, 1.0, 1.0);
        pisangan(m, -0.35, -1.9, 2.55, 1.15);
        pisangan(m, 2.45, -1.88, 2.55, 1.0);
        for [x, n] in [[-2.5, 5.0], [-1.4, 4.0], [0.75, 5.0], [1.65, 4.0]] {
            balok(m, x, -1.95, 2.42, n * 0.1 + 0.06, 0.02, 0.02, BAMBU, 0.0);
            poster(m, "renceng", x, -1.955, 1.72, n * 0.11, 0.7, 0.15);
        }
        // shelves with soap, noodles, coffee at the back
        for z in [1.05, 1.5, 1.95] {
            balok(m, 0.0, y1 - 0.24, z, 5.4, 0.32, 0.03, PINUS, 0.004);
            for i in 0..26 {
                balok(
                    m,
                    -2.6 + (i as f64) * 0.205,
                    y1 - 0.26,
                    z + 0.03,
                    0.15,
                    0.18,
                    0.2 + 0.1 * ((i as f64) * 7.0 % 3.0) / 3.0,
                    [WARNA.merah, WARNA.biru, WARNA.hijau, WARNA.kuning, WARNA.jingga, WARNA.putih, WARNA.hitam, WARNA.toska, WARNA.krem]
                        [(((i as f64) * 5.0 + round(z * 7.0)) as usize) % 9],
                    0.004,
                );
            }
        }
        meja(m, 0.3, -3.15, -0.42, 2.9, 0.62, 0.74, PINUS);
        bangku(m, 0.3, -3.72, -0.42, 2.7, 0.0);
        bangku(m, 0.3, -2.62, -0.42, 2.7, 0.0);
        for x in [-0.7, 0.4, 1.3] {
            toples(m, x, -3.15, 0.32, cat(0.64, 0.5, 0.3), 0.2, 0.07, WARNA.merah);
            botol(m, x + 0.19, -3.1, 0.32, cat(0.1, 0.03, 0.012), 0.2, WARNA.hijau);
        }
        melon(m, 2.75, -1.95, -0.0);
        melon(m, 3.05, -2.0, -0.0);
        galon(m, 2.45, -2.02, 0.0);
        degan(m, -2.65, -3.2, -0.42, 22, 5);
        poster(m, "bensin", 3.55, -4.12, 0.6, 0.55, 0.55, 0.0);
        balok(m, 3.55, -4.1, 0.58, 0.58, 0.02, 0.59, PINUS, 0.004);
        // petrol by the litre, in old bottles on a rack
        for z in [-0.12, 0.28] {
            balok(m, 3.55, -3.85, z, 0.8, 0.3, 0.025, PINUS, 0.004);
        }
        for s in [-1.0, 1.0] {
            balok(m, 3.55 + s * 0.38, -3.85, -0.5, 0.045, 0.28, 1.25, PINUS, 0.004);
        }
        for i in 0..8 {
            botol(m, 3.24 + (i as f64) % 4.0 * 0.2, -3.9, if i < 4 { -0.095 } else { 0.305 }, cat(0.5, 0.33, 0.03), 0.31, WARNA.hitam);
        }
        for x in [-1.9, 0.0, 1.9] {
            lampuan(m, x, -1.95, 2.6, 0.22);
        }
        ember(m, 2.9, 2.75, -0.5, WARNA.biru);
    })
}
pub fn etalase(m: &Mesh, x: f64, y: f64, z: f64, w: f64, d: f64, h: f64, l: usize) {
    let f = logam(0.6, 0.6, 0.61);
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            balok(m, x + s * (w / 2.0 - 0.012), y + t * (d / 2.0 - 0.012), z, 0.024, 0.024, h, f, 0.0);
        }
    }
    for q in [0.0, h - 0.024] {
        for t in [-1.0, 1.0] {
            balok(m, x, y + t * (d / 2.0 - 0.012), z + q, w, 0.024, 0.024, f, 0.0);
        }
    }
    for q in [0.02, h * 0.36, h * 0.68] {
        balok(m, x, y, z + q, w - 0.04, d - 0.05, 0.012, cat(0.5, 0.55, 0.56), 0.0);
    }
    flat_n(
        m,
        [[x - w / 2.0, y + d / 2.0, z], [x + w / 2.0, y + d / 2.0, z], [x + w / 2.0, y + d / 2.0, z + h], [x - w / 2.0, y + d / 2.0, z + h]],
        cat(0.5, 0.52, 0.5),
        [0.0, -1.0, 0.0],
    );
    if l != 0 {
        return;
    }
    let R = dice(77);
    for j in 0..3 {
        for i in 0..6 {
            let px = x + (((i as f64) + 0.5) / 6.0 - 0.5) * (w - 0.1);
            let pz = z + [0.032, h * 0.36 + 0.012, h * 0.68 + 0.012][j];
            bubut(m, px, y, pz, [[0.06, 0.0], [0.085, 0.022], [0.08, 0.022]], 12, WARNA.putih, 1.0, 1.0);
            let c = [cat(0.42, 0.2, 0.05), cat(0.55, 0.36, 0.1), cat(0.3, 0.08, 0.03), cat(0.12, 0.2, 0.04)][(i + j * 2) % 4];
            for _ in 0..7 {
                bola(m, px + (R.r() - 0.5) * 0.09, y + (R.r() - 0.5) * 0.09, pz + 0.03 + 0.03 * R.r(), 0.026, c, 6, 0.7);
            }
        }
    }
}
/// grilled fish by the sea: an open hall of coconut wood under a palm-leaf roof, the grill in front
pub fn ikanBakar(l: usize) -> Mesh {
    selesai(l, |m| {
        pondasi(m, -3.9, 3.9, -2.4, 3.2, l, tembok(0.4, 0.37, 0.32));
        let KELAPA = kayu(0.25, 0.17, 0.1);
        let P = [[-3.6, -2.1], [0.0, -2.1], [3.6, -2.1], [-3.6, 2.9], [0.0, 2.9], [3.6, 2.9]];
        for [x, y] in P.tiap() {
            if l > 1 {
                m.kotak(x - 0.08, x + 0.08, y - 0.08, y + 0.08, 0.0, 2.6, KELAPA);
            } else {
                pipa(m, [[x, y, 0.0], [x + 0.02, y, 1.3], [x, y, 2.62]], [0.11, 0.1, 0.095], KELAPA, if l != 0 { 7 } else { 12 });
                bubut(m, x, y, 0.0, [[0.2, 0.0], [0.19, 0.1], [0.13, 0.13]], 10, BATU, 1.0, 1.0);
            }
        }
        for y in [-2.1, 2.9] {
            balok(m, 0.0, y, 2.55, 7.9, 0.14, 0.16, JATIL, 0.012);
        }
        for x in [-3.6, 0.0, 3.6] {
            balok(m, x, 0.4, 2.7, 0.12, 5.4, 0.14, JATI, 0.012);
        }
        // thatch of plaited palm leaf: shaggy layers, the lower edge ragged
        rumbia(m, 4.5, 3.4, 0.4, 2.55, 2.1, 1.7, l);
        if l > 1 {
            m.kotak(-3.0, 0.0, -2.7, -2.3, 0.0, 0.9, BATU);
            return;
        }
        balok(m, 0.0, -2.36, 2.72, 3.9, 0.05, 1.14, WARNA.putih, 0.006);
        for x in [-1.7, 1.7] {
            balok(m, x, -2.3, 2.6, 0.05, 0.08, 1.2, KELAPA, 0.004);
        }
        poster(m, "ikan", 0.0, -2.39, 2.75, 3.82, 1.08, 0.0);
        // a low bamboo fence round the hall
        for [x0, y0, x1, y1] in [[-3.6, 2.9, 3.6, 2.9], [-3.6, 0.3, -3.6, 2.9], [3.6, 0.3, 3.6, 2.9]] {
            let n = if l != 0 { 6 } else { 24 };
            for i in 0..=n {
                pipa(
                    m,
                    [
                        [mix(x0, x1, (i as f64) / (n as f64)), mix(y0, y1, (i as f64) / (n as f64)), 0.0],
                        [mix(x0, x1, (i as f64) / (n as f64)), mix(y0, y1, (i as f64) / (n as f64)), 0.82],
                    ],
                    0.018,
                    BAMBU,
                    6,
                );
            }
            for z in [0.2, 0.74] {
                pipa(m, [[x0, y0, z], [x1, y1, z]], 0.02, BAMBU, 6);
            }
        }
        // long low tables on mats, where one sits on the floor
        for x in [-2.1, 1.6] {
            kain(m, "tikar", |u, v| [x + (u - 0.5) * 2.9, 1.35 + (v - 0.5) * 2.3, 0.015], 4, 4, [4.0, 4.0], 0.1, false);
            meja(m, x, 1.35, 0.01, 1.7, 0.62, 0.34, JATIL);
        }
        // the grill: a half drum on legs, coals, fish in wire holders
        lembar(m, |u, v| [mix(-3.0, -1.1, u), -2.75 - 0.27 * cos(v * PI), 0.78 - 0.24 * sin(v * PI)], 6, 9, cat(0.045, 0.04, 0.038), true);
        for x in [-2.85, -1.25] {
            for s in [-1.0, 1.0] {
                balok(m, x, -2.75 + s * 0.2, -0.5, 0.035, 0.035, 1.2, WARNA.hitam, 0.0);
            }
        }
        lembar(
            m,
            |u, v| [mix(-2.95, -1.15, u), mix(-2.98, -2.52, v), 0.66 + 0.018 * sin(u * 60.0) * sin(v * 21.0)],
            26,
            6,
            |u: f64, v: f64| if sin(u * 47.0) * sin(v * 19.0) > 0.3 { lampu(0.55, 0.09, 0.012) } else { cat(0.05, 0.045, 0.042) },
            false,
        );
        if l != 0 {
            return;
        }
        for i in 0..30 {
            pipa(m, [[-2.98 + (i as f64) * 0.064, -3.02, 0.79], [-2.98 + (i as f64) * 0.064, -2.48, 0.79]], 0.004, logam(0.35, 0.33, 0.31), 4);
        }
        for i in 0..7 {
            ikan(m, -2.8 + (i as f64) * 0.25, -2.75, 0.83, 0.4, PI / 2.0 + 0.1 * ((i as f64) % 3.0) - 0.1, if i % 2 != 0 { 2 } else { 1 });
        }
        // the display: crates of ice with today's catch
        meja(m, 1.6, -2.7, -0.42, 2.4, 0.7, 1.0, PINUS);
        for i in 0..3 {
            kotakikan(m, 0.85 + (i as f64) * 0.74, -2.7, 0.58, 4 + i, 0.62, 0.42);
        }
        for i in 0..4 {
            toples(m, 3.15 + (i as f64) % 2.0 * 0.2, -1.9 + (if i > 1 { 0.2 } else { 0.0 }), 0.0, cat(0.62, 0.42, 0.14), 0.3, 0.09, WARNA.merah);
        }
        degan(m, 3.2, -3.35, -0.45, 24, 9);
        poster(m, "degan", 3.2, -3.78, -0.1, 1.0, 0.5, 0.0);
        balok(m, 3.2, -3.765, -0.45, 1.02, 0.02, 0.87, PINUS, 0.004);
        for x in [-2.1, 0.0, 1.6] {
            lampuan(m, x, 0.6, 2.7, 0.5);
        }
        melon(m, -3.35, -2.5, -0.42);
        melon(m, -3.35, -2.15, 0.0);
        ember(m, -0.8, -2.75, -0.42, WARNA.hijau);
    })
}
pub fn rumbia(m: &Mesh, X: f64, Y: f64, y: f64, z: f64, H: f64, r: f64, l: usize) {
    let N = if l > 1 { 1 } else { if l != 0 { 6 } else { 13 } };
    let R = dice(5);
    let E = [[-X, y - Y, z], [X, y - Y, z], [X, y + Y, z], [-X, y + Y, z]];
    let T = [[-r, y, z + H], [r, y, z + H]];
    let sides = [[E[0], E[1], T[1], T[0]], [E[2], E[3], T[0], T[1]], [E[1], E[2], T[1], T[1]], [E[3], E[0], T[0], T[0]]];
    for [A, B, C, D] in sides.tiap() {
        bidang(m, [B, A, D, C].peta(|p, _| [p[0], p[1], p[2] - 0.12]), kayu(0.16, 0.11, 0.06), if l != 0 { 3.0 } else { 0.8 }, None);
        for k in 0..N {
            let v0 = max(-0.03, (k as f64) / (N as f64) - 0.05);
            let v1 = min(1.0, ((k as f64) + 1.0) / (N as f64) + 0.015);
            let at = |u: f64, v: f64| [0, 1, 2].peta(|i, _| mix(mix(A[i], B[i], u), mix(D[i], C[i], u), v));
            let W = hypot(&[0, 1, 2].peta(|i, _| at(1.0, v0)[i] - at(0.0, v0)[i]));
            let n = if l > 1 { 1 } else { 2usize.max(round(W / (if l != 0 { 0.5 } else { 0.075 })) as usize) };
            let c = 0.75 + 0.4 * R.r();
            let mut last: Option<[usize; 2]> = None;
            for i in 0..=n {
                let u = (i as f64) / (n as f64);
                let p = at(u, v0);
                let q = at(u, v1);
                let rag = if l > 1 { 0.0 } else { R.r() };
                let e = kayu((0.3 + 0.1 * rag) * c, (0.225 + 0.06 * rag) * c, 0.12 * c);
                let N0 = [if D[1] == A[1] { sign(A[0]) * 0.6 } else { 0.0 }, if D[1] == A[1] { 0.0 } else { sign(A[1] - y) * 0.6 }, 0.8];
                let nn = [N0[0] + (R.r() - 0.5) * 0.4, N0[1] + (R.r() - 0.5) * 0.4, N0[2]];
                let L = hypot(&nn);
                let a = m.add([p[0], p[1], p[2] + 0.075 - 0.16 * rag * (if k != 0 { 0.5 } else { 1.0 })], nn.peta(|v, _| v / L), e);
                let b = m.add([q[0], q[1], q[2] + 0.02], nn.peta(|v, _| v / L), tone(e, 0.72));
                if let Some(last) = last {
                    m.quad(last[0], a, b, last[1]);
                }
                last = Some([a, b]);
            }
        }
    }
    pipa(m, [[-r - 0.1, y, z + H + 0.05], [r + 0.1, y, z + H + 0.05]], 0.11, kayu(0.27, 0.2, 0.11), if l != 0 { 6 } else { 12 });
}
/// the night watch: a raised platform with half walls and the slit drum
pub fn ronda(l: usize) -> Mesh {
    selesai(l, |m| {
        pondasi(m, -1.7, 1.7, -1.5, 1.6, l, cat(0.46, 0.2, 0.13));
        let h = 2.35;
        let hijau = tembok(0.1, 0.36, 0.2);
        for [x, y] in [[-1.5, -1.3], [1.5, -1.3], [-1.5, 1.4], [1.5, 1.4]] {
            balok(m, x, y, 0.0, 0.16, 0.16, h, tembok(0.6, 0.58, 0.5), 0.014);
        }
        for [yaw, x, y, W] in [[PI, 1.5, 1.4, 3.0], [PI / 2.0, 1.5, -1.3, 2.7], [-PI / 2.0, -1.5, 1.4, 2.7]] {
            pasang(
                m,
                &bikin(|m| {
                    dinding(
                        m,
                        0.0,
                        W,
                        0.0,
                        if yaw == PI { h } else { 0.95 },
                        0.0,
                        &vec![],
                        tembok(0.62, 0.6, 0.5),
                        Dinding {
                            foot: Some(Tapak { h: 0.4, a: hijau }),
                            step: if l != 0 { 2.0 } else { 0.45 },
                            t: 0.1,
                            dalam: tembok(0.55, 0.52, 0.42),
                        },
                    )
                }),
                Pasang { x, y, yaw, ..Default::default() },
            );
            if yaw != PI {
                pasang(m, &bikin(|m| balok(m, W / 2.0, 0.05, 0.95, W, 0.16, 0.05, JATIL, 0.008)), Pasang { x, y, yaw, ..Default::default() });
            }
        }
        limasan(m, 4.3, 4.2, h, 1.35, 0.5, l, 81, Atap { y: 0.05, lis: Some(WARNA.hijau), ..Default::default() });
        if l > 1 {
            return;
        }
        balok(m, 0.0, -1.3, h - 0.18, 3.0, 0.1, 0.18, JATIL, 0.01);
        balok(m, 0.0, -1.6, h - 0.62, 1.5, 0.03, 0.56, WARNA.putih, 0.005);
        poster(m, "ronda", 0.0, -1.617, h - 0.6, 1.46, 0.52, 0.0);
        if l != 0 {
            return;
        }
        // bamboo floor to sit on, mat, draughts board, coffee
        lincak(m, 0.0, 0.65, 0.0, 2.7, 1.3, 0.0);
        kain(m, "tikar", |u, v| [mix(-1.1, 1.1, u), mix(0.15, 1.15, v), 0.462], 4, 3, [4.0, 2.0], 0.1, false);
        balok(m, 0.2, 0.6, 0.465, 0.36, 0.36, 0.03, JATIL, 0.004);
        for [x, y] in [[-0.25, 0.5], [0.65, 0.75], [0.6, 0.45]] {
            bubut(m, x, y, 0.465, [[0.026, 0.0], [0.034, 0.1], [0.03, 0.1], [0.022, 0.012], [0.0, 0.012]], 9, cat(0.3, 0.12, 0.04), 1.0, 1.0);
        }
        // kentongan
        pipa(m, [[1.32, -1.5, 1.9], [1.32, -1.5, 1.05]], 0.075, JATI, 12);
        balok(m, 1.32, -1.577, 1.2, 0.024, 0.012, 0.52, WARNA.hitam, 0.0);
        pipa(m, [[1.32, -1.5, 1.9], [1.32, -1.5, 2.2]], 0.006, TUA, 4);
        lampuan(m, 0.0, -0.4, h, 0.2);
        for (x, s) in [(-1.75, 3), (1.8, 5)] {
            pot(m, x, -1.85, -0.45, s, 1.2);
        }
        sandal(m, -0.4, -1.3, 0.0, 0.3, WARNA.hitam);
        pipa(m, [[-2.05, -1.7, -0.5], [-2.05, -1.7, 4.0]], [0.026, 0.015], BAMBU, 7);
        bendera(m, -2.05, -1.7, 3.28, 1.0, 0.66);
    })
}
/// the prayer house: green and white, pointed arches, a zinc dome and the loudspeakers
pub fn musholla(l: usize) -> Mesh {
    selesai(l, |m| {
        let X = 3.6;
        let y0 = -1.6;
        let y1 = 4.2;
        let h = 3.2;
        let w = tembok(0.7, 0.7, 0.64);
        let g = tembok(0.06, 0.32, 0.18);
        pondasi(m, -4.0, 4.0, -3.6, 4.5, l, cat(0.52, 0.55, 0.5));
        dinding(
            m,
            -X,
            X,
            0.0,
            h,
            y0,
            &if l > 1 { vec![] } else { vec![[-0.75, 0.75, 0.0, 2.3], [-2.95, -1.75, 0.6, 2.3], [1.75, 2.95, 0.6, 2.3]] },
            w,
            Dinding { foot: Some(Tapak { h: 0.6, a: g }), step: if l != 0 { 2.4 } else { 0.5 }, ..Default::default() },
        );
        badan(
            m,
            X,
            y0,
            y1,
            h,
            l,
            w,
            Tapak { h: 0.6, a: g },
            &if l > 1 { vec![] } else { vec![[1.2, 2.3, 0.6, 2.2], [3.5, 4.6, 0.6, 2.2]] },
            &if l > 1 { vec![] } else { vec![[1.2, 2.3, 0.6, 2.2], [3.5, 4.6, 0.6, 2.2]] },
        );
        pintu(m, 0.0, 1.5, 2.3, y0, l, Pintu { a: kayu(0.06, 0.24, 0.14), ..Default::default() });
        for x in [-2.35, 2.35] {
            jendela(m, x, 0.6, 1.2, 1.7, y0, l, Jendela { a: kayu(0.06, 0.24, 0.14), ..Default::default() });
        }
        if l < 2 {
            for [yaw, x, y] in [[PI / 2.0, X, y0], [-PI / 2.0, -X, y1]] {
                for c in [1.75, 4.05] {
                    pasang(
                        m,
                        &bikin(|m| jendela(m, c, 0.6, 1.1, 1.6, 0.0, l, Jendela { a: kayu(0.06, 0.24, 0.14), ..Default::default() })),
                        Pasang { x, y, yaw, ..Default::default() },
                    );
                }
            }
        }
        limasan(
            m,
            8.9,
            8.9,
            h,
            1.35,
            0.95,
            l,
            91,
            Atap { y: 0.4, lis: Some(WARNA.putih), warna: Some([0.13, 0.3, 0.19]), ujung: false, ..Default::default() },
        );
        // the little upper storey that carries the dome
        balok(m, 0.0, 0.4, h + 0.9, 2.3, 2.3, 0.85, w, 0.02);
        if l < 2 {
            for i in 0..4 {
                pasang(
                    m,
                    &bikin(|m| {
                        for x in [-0.7, 0.0, 0.7] {
                            potong(m, lengkungan(x, 0.2, 0.42, 0.5), -1.17, -1.14, WARNA.hijau, 0.0, WARNA.hijau);
                        }
                    }),
                    Pasang { y: 0.4, z: h + 0.98, yaw: (i as f64) * PI / 2.0, ..Default::default() },
                );
            }
        }
        balok(m, 0.0, 0.4, h + 1.75, 2.6, 2.6, 0.1, g, 0.02);
        let K = 14;
        let dome = (0..K + 1)
            .map(|i| {
                let t = (i as f64) / (K as f64);
                [1.02 * pow(cos(t * PI / 2.0), 0.72) * (1.0 + 0.13 * sin(t * PI)), 1.5 * pow(t, 0.92)]
            })
            .collect::<Vec<_>>();
        bubut(
            m,
            0.0,
            0.4,
            h + 1.85,
            larik![([1.0, 0.0]), @dome],
            if l != 0 { 14 } else { 32 },
            if l > 1 { cat(0.3, 0.42, 0.36) } else { seng(0.36, 0.55, 0.45) },
            1.0,
            1.0,
        );
        pipa(m, [[0.0, 0.4, h + 3.3], [0.0, 0.4, h + 4.1]], [0.03, 0.012], logam(0.72, 0.56, 0.2), 8);
        if l < 2 {
            for [z, r] in [[3.45, 0.09], [3.62, 0.06]] {
                bola(m, 0.0, 0.4, h + z, r, logam(0.72, 0.56, 0.2), 12, 1.0);
            }
            lembar(
                m,
                |u, v| {
                    let a = mix(-2.4, 2.4, u) - PI / 2.0;
                    let r = mix(0.15, 0.15 - 0.07 * cos((u - 0.5) * PI), v);
                    [r * cos(a), 0.4, h + 4.24 + r * sin(a) + 0.025 * v]
                },
                18,
                1,
                logam(0.72, 0.56, 0.2),
                true,
            );
        }
        // porch with pointed arches
        let arc = |x: f64, W: f64| {
            let q = lengkungan(0.0, 0.0, W - 0.32, 2.15);
            // the wall above the opening
            for s in [-1.0, 1.0] {
                let mut P = q.saring(|p, _| p[0] * s >= -1e-6 && p[1] > 0.4);
                P.sort_by(|a, b| urut(a[1] - b[1]));
                let mut i = 0;
                while i + 1 < P.len() {
                    let [a, b] = [P[i], P[i + 1]];
                    let E = s * W / 2.0;
                    let F = [[x + a[0], a[1]], [x + E, a[1]], [x + E, b[1]], [x + b[0], b[1]]];
                    for [y, k] in [[-3.42, -1.0], [-3.26, 1.0]] {
                        let Q = F.peta(|[p, z], _| [p, y, z]);
                        flat_n(m, if s * k < 0.0 { Q.to_vec() } else { Q.balik() }, w, [0.0, k, 0.0]);
                    }
                    let n = [-(b[1] - a[1]) * s, 0.0, (b[0] - a[0]) * s];
                    let L = nz(hypot(&n), 1.0);
                    let Q = vec![[x + a[0], -3.42, a[1]], [x + a[0], -3.26, a[1]], [x + b[0], -3.26, b[1]], [x + b[0], -3.42, b[1]]];
                    flat_n(m, if s < 0.0 { Q.to_vec() } else { Q.balik() }, g, n.peta(|v, _| v / L));
                    i += 1;
                }
            }
            for [y, k] in [[-3.42, -1.0], [-3.26, 1.0]] {
                let Q = vec![[x - W / 2.0, y, 2.15], [x + W / 2.0, y, 2.15], [x + W / 2.0, y, 2.62], [x - W / 2.0, y, 2.62]];
                flat_n(m, if k < 0.0 { Q.to_vec() } else { Q.balik() }, w, [0.0, k, 0.0]);
            }
        };
        if l < 2 {
            for x in [-2.45, 0.0, 2.45] {
                arc(x, 2.45);
            }
        }
        for x in [-3.68, -1.225, 1.225, 3.68] {
            balok(m, x, -3.34, 0.0, 0.32, 0.32, 2.62, w, 0.014);
            if l < 2 {
                balok(m, x, -3.34, 0.0, 0.38, 0.38, 0.6, g, 0.012);
                balok(m, x, -3.34, 1.2, 0.38, 0.38, 0.09, g, 0.012);
            }
        }
        balok(m, 0.0, -2.6, 2.6, 8.0, 2.0, 0.14, w, 0.02);
        if l > 1 {
            return;
        }
        balok(m, 0.0, -4.14, 2.98, 3.1, 0.05, 0.98, w, 0.006);
        poster(m, "musholla", 0.0, -4.168, 3.0, 3.0, 0.94, 0.0);
        for x in [-1.2, 1.2] {
            tiang(m, [x, -4.1, 3.7], [x, -3.2, 3.62], 0.04, logam(0.4, 0.4, 0.4), 0.04, 0.008);
        }
        for i in 0..2 {
            balok(m, 0.0, -3.8 - (i as f64) * 0.3, -0.22 - (i as f64) * 0.2, 2.4, 0.34, 0.16, cat(0.5, 0.52, 0.48), 0.012);
        }
        if l != 0 {
            return;
        }
        // two horns of the loudspeaker
        pipa(m, [[1.9, -0.6, h + 0.6], [1.9, -0.6, h + 2.6]], 0.03, logam(0.4, 0.4, 0.41), 8);
        for a in [-0.6, 0.9] {
            pasang(
                m,
                &bikin(|m| {
                    bubut(
                        m,
                        0.0,
                        0.0,
                        0.0,
                        [[0.05, 0.0], [0.06, 0.12], [0.1, 0.25], [0.2, 0.42], [0.21, 0.43], [0.06, 0.2], [0.0, 0.18]],
                        18,
                        cat(0.5, 0.52, 0.5),
                        1.0,
                        1.0,
                    )
                }),
                Pasang { x: 1.9, y: -0.6, z: h + 2.35, yaw: a, tilt: PI / 2.0, ..Default::default() },
            );
        }
        // the taps for washing
        balok(m, 3.0, -2.35, 0.0, 0.9, 0.35, 0.5, g, 0.012);
        for x in [-3.0, -2.4, 2.1] {
            sandal(m, x, -3.1, 0.0, x, [WARNA.biru, WARNA.hitam, WARNA.merah][(round(x).abs() % 3.0) as usize]);
        }
        // the great drum
        let q = bikin(|m| {
            bubut(m, 0.0, 0.0, -0.55, [[0.0, 0.0], [0.3, 0.0], [0.33, 0.03], [0.38, 0.55], [0.33, 1.07], [0.3, 1.1], [0.0, 1.1]], 20, JATI, 1.0, 1.0)
        });
        pasang(m, &q, Pasang { x: -2.6, y: -2.3, z: 0.95, tilt: PI / 2.0, ..Default::default() });
        for y in [-2.65, -1.95] {
            balok(m, -2.6, y, 0.0, 0.7, 0.07, 0.62, JATI, 0.01);
        }
        toren(m, X + 1.1, 3.6, -0.5, 2.9);
    })
}
/// the outline of a pointed arch, standing on z
pub fn lengkungan(x: f64, z: f64, w: f64, h: f64) -> Vec<V2> {
    let mut P = vec![[x - w / 2.0, z]];
    let r = w / 2.0;
    let k = h - r * 1.25;
    for i in 0..=8 {
        let t = (i as f64) / 8.0;
        P.push([x - r * pow(cos(t * PI / 2.0), 0.8), z + k + r * 1.25 * pow(sin(t * PI / 2.0), 0.9)]);
    }
    for i in (0..=7).rev() {
        let t = (i as f64) / 8.0;
        P.push([x + r * pow(cos(t * PI / 2.0), 0.8), z + k + r * 1.25 * pow(sin(t * PI / 2.0), 0.9)]);
    }
    P.push([x + w / 2.0, z]);
    P
}
/// the auction hall of the fishermen: open on all sides, a two-storeyed roof that lets the air out
pub fn tpi(l: usize) -> Mesh {
    selesai(l, |m| {
        pondasi(m, -5.6, 5.6, -3.7, 4.4, l, tembok(0.42, 0.42, 0.4));
        let biru = WARNA.biru;
        let p = tembok(0.62, 0.64, 0.64);
        for x in [-5.1, -1.7, 1.7, 5.1] {
            for y in [-3.2, 0.35, 3.9] {
                balok(m, x, y, 0.0, 0.28, 0.28, 3.3, p, 0.016);
                if l < 2 {
                    balok(m, x, y, 0.0, 0.33, 0.33, 0.9, tembok(0.05, 0.2, 0.42), 0.014);
                }
            }
        }
        for y in [-3.2, 3.9] {
            balok(m, 0.0, y, 3.05, 10.5, 0.24, 0.26, p, 0.014);
        }
        let o = Atap { lis: Some(biru), warna: Some([0.4, 0.135, 0.07]), ..Default::default() };
        limasan(m, 12.2, 9.2, 3.2, 1.7, 3.6, l, 101, Atap { y: 0.35, ujung: false, ..o });
        limasan(m, 8.0, 3.4, 4.95, 1.2, 2.4, l, 111, Atap { y: 0.35, ..o });
        if l < 2 {
            for s in [-1.0, 1.0] {
                for i in 0..if l != 0 { 5 } else { 15 } {
                    balok(m, -3.4 + (i as f64) * 6.8 / (if l != 0 { 4.0 } else { 14.0 }), 0.35 + s * 1.05, 4.35, 0.05, 0.04, 0.72, biru, 0.004);
                }
            }
        }
        if l > 1 {
            return;
        }
        balok(m, 0.0, -4.02, 3.02, 5.9, 0.06, 1.5, WARNA.putih, 0.008);
        poster(m, "tpi", 0.0, -4.053, 3.05, 5.8, 1.44, 0.0);
        for x in [-2.6, 2.6] {
            balok(m, x, -3.6, 3.1, 0.06, 0.85, 0.06, logam(0.4, 0.4, 0.4), 0.0);
        }
        // sorting tables of tiled concrete with the catch
        for [x, y] in [[-3.3, -0.9], [0.1, -0.9], [3.4, -0.9], [-3.3, 1.9], [3.4, 1.9]] {
            balok(m, x, y, 0.0, 1.9, 0.75, 0.68, p, 0.012);
            balok(m, x, y, 0.68, 2.2, 0.98, 0.08, cat(0.5, 0.55, 0.58), 0.012);
            if l != 0 {
                continue;
            }
            for i in 0..3 {
                kotakikan(m, x - 0.7 + (i as f64) * 0.7, y, 0.76, (round(x * 3.0 + y * 7.0 + (i as f64)) + 30.0) as usize, 0.62, 0.42);
            }
        }
        if l != 0 {
            return;
        }
        // baskets, blue barrels, nets in a heap, the big scale
        for (x, y, c) in [(-4.6, -2.2, biru), (-4.05, -2.35, biru), (4.7, 0.8, WARNA.jingga)] {
            bubut(
                m,
                x,
                y,
                0.0,
                [[0.26, 0.0], [0.29, 0.05], [0.3, 0.3], [0.285, 0.33], [0.3, 0.36], [0.3, 0.62], [0.29, 0.86], [0.25, 0.9], [0.0, 0.88]],
                20,
                c,
                1.0,
                1.0,
            );
        }
        for i in 0..5 {
            kotakikan(m, 2.0 + (i as f64) % 2.0 * 0.68, -2.5, ((i as f64) / 2.0).floor() * 0.21, 50 + i, 0.62, 0.42);
        }
        jaring(m, -1.6, -2.4, 0.0, 1.0);
        pipa(m, [[0.1, 0.35, 3.1], [0.1, 0.35, 1.9]], 0.008, WARNA.hitam, 4);
        pasang(
            m,
            &bikin(|m| {
                bubut(m, 0.0, 0.0, 0.0, [[0.0, 0.0], [0.19, 0.0], [0.2, 0.02], [0.2, 0.08], [0.17, 0.09], [0.0, 0.09]], 22, WARNA.putih, 1.0, 1.0);
            }),
            Pasang { x: 0.1, y: 0.31, z: 1.75, tilt: PI / 2.0, ..Default::default() },
        );
        bubut(m, 0.1, 0.35, 1.05, [[0.0, 0.0], [0.22, 0.02], [0.3, 0.12], [0.31, 0.12], [0.22, 0.0]], 18, logam(0.55, 0.55, 0.56), 1.0, 1.0);
        for x in [-3.4, 0.0, 3.4] {
            lampuan(m, x, -0.9, 3.2, 0.7);
        }
    })
}
pub fn jaring(m: &Mesh, x: f64, y: f64, z: f64, k: f64) {
    let R = dice(12);
    lembar(
        m,
        |u, v| {
            let a = u * PI * 2.0;
            let r = (0.95 - 0.95 * v) * k * (1.0 + 0.16 * sin(a * 3.0) + 0.08 * sin(a * 7.0 + 2.0));
            [x + r * cos(a), y + r * sin(a) * 0.75, z + 0.42 * k * pow(v, 0.6) + 0.05 * sin(a * 5.0 + v * 9.0) * (1.0 - v)]
        },
        34,
        9,
        |u: f64, v: f64| if sin(u * 90.0 + v * 30.0) > 0.0 { cat(0.03, 0.2, 0.17) } else { cat(0.02, 0.11, 0.1) },
        false,
    );
    for i in 0..16 {
        let a = R.r() * 6.28;
        let r = 0.3 + 0.55 * R.r();
        bola(
            m,
            x + r * cos(a) * k,
            y + r * sin(a) * 0.75 * k,
            z + (0.12 + 0.28 * (1.0 - r)) * k,
            0.045,
            if i % 3 != 0 { WARNA.jingga } else { WARNA.putih },
            8,
            1.0,
        );
    }
}
/// a coffee stall at the edge of the cliff: tarpaulin over bamboo, plastic chairs that look out to sea
pub fn tenda(l: usize) -> Mesh {
    selesai(l, |m| {
        let X = 2.7;
        alas(m, -3.1, 3.1, -2.6, 2.6, 0.0, tembok(0.24, 0.17, 0.11), if l != 0 { 2.0 } else { 0.6 });
        for [P] in [
            [[[-3.1, -2.6, -1.0], [3.1, -2.6, -1.0], [3.1, -2.6, 0.0], [-3.1, -2.6, 0.0]]],
            [[[3.1, 2.6, -1.0], [-3.1, 2.6, -1.0], [-3.1, 2.6, 0.0], [3.1, 2.6, 0.0]]],
            [[[3.1, -2.6, -1.0], [3.1, 2.6, -1.0], [3.1, 2.6, 0.0], [3.1, -2.6, 0.0]]],
            [[[-3.1, 2.6, -1.0], [-3.1, -2.6, -1.0], [-3.1, -2.6, 0.0], [-3.1, 2.6, 0.0]]],
        ] {
            bidang(m, P, tembok(0.24, 0.17, 0.11), 1.0, None);
        }
        for x in [-X, 0.0, X] {
            for [y, h] in [[-2.2, 2.3], [2.2, 2.65]] {
                pipa(m, [[x, y, -0.4], [x, y, h]], 0.036, BAMBU, if l != 0 { 5 } else { 9 });
            }
        }
        for [y, h] in [[-2.2, 2.3], [2.2, 2.65]] {
            pipa(m, [[-X - 0.2, y, h], [X + 0.2, y, h]], 0.032, BAMBU, if l != 0 { 5 } else { 8 });
        }
        kain(
            m,
            "terpal",
            |u, v| {
                [
                    mix(-X - 0.45, X + 0.45, u),
                    mix(-2.95, 2.6, v),
                    mix(2.46, 2.8, v) - 0.15 * sin(v * PI) * (0.6 + 0.4 * cos(u * PI * 4.0)) - 0.13 * pow(1.0 - v, 6.0),
                ]
            },
            if l != 0 { 6 } else { 28 },
            if l != 0 { 4 } else { 16 },
            [2.0, 1.0],
            0.55,
            true,
        );
        if l > 1 {
            return;
        }
        // a cart as the kitchen, the name above it
        balok(m, -1.35, -1.5, 0.28, 1.9, 0.75, 0.62, cat(0.05, 0.2, 0.1), 0.014);
        balok(m, -1.35, -1.5, 0.9, 2.05, 0.85, 0.05, PINUS, 0.01);
        for x in [-2.45, -0.25] {
            pipa(m, [[x, -2.98, -0.4], [x, -2.98, 3.3]], 0.03, BAMBU, 8);
        }
        balok(m, -1.35, -3.03, 2.36, 2.7, 0.03, 0.9, WARNA.putih, 0.005);
        poster(m, "kopi", -1.35, -3.048, 2.38, 2.65, 0.86, 0.0);
        poster(m, "bakso", -1.35, -1.89, 0.34, 1.5, 0.5, 0.0);
        if l != 0 {
            return;
        }
        for x in [-2.1, -0.6] {
            pasang(m, &roda(0.3), Pasang { x, y: -1.98, z: 0.3, ..Default::default() });
        }
        etalase(m, -1.85, -1.5, 0.95, 0.85, 0.42, 0.5, l);
        for i in 0..4 {
            toples(
                m,
                -1.2 + (i as f64) * 0.19,
                -1.62,
                0.95,
                [cat(0.62, 0.42, 0.14), cat(0.2, 0.08, 0.03), cat(0.6, 0.52, 0.3), cat(0.5, 0.14, 0.03)][i],
                0.23,
                0.075,
                [WARNA.merah, WARNA.biru][i % 2],
            );
        }
        bubut(
            m,
            -0.6,
            -1.3,
            0.95,
            [[0.1, 0.0], [0.13, 0.05], [0.11, 0.17], [0.05, 0.22], [0.02, 0.25], [0.0, 0.26]],
            14,
            logam(0.55, 0.55, 0.56),
            1.0,
            1.0,
        );
        for i in 0..5 {
            poster(m, "renceng", -2.2 + (i as f64) * 0.44, -2.1, 1.35, 0.4, 0.62, 0.15);
        }
        for (x, y, w, c) in
            [(0.6, 1.2, 0.2, "merah"), (1.35, 1.3, -0.1, "biru"), (2.1, 1.15, -0.3, "hijau"), (-0.5, 1.3, 0.1, "merah"), (-1.5, 1.25, 0.2, "biru")]
        {
            kursi(m, x, y, 0.0, PI + w, c);
        }
        meja(m, 0.95, 1.95, 0.0, 1.0, 0.55, 0.6, PINUS);
        meja(m, -1.0, 1.95, 0.0, 0.8, 0.55, 0.6, PINUS);
        for [x, y] in [[0.8, 1.9], [1.15, 2.0], [-0.95, 1.9]] {
            bubut(m, x, y, 0.6, [[0.026, 0.0], [0.035, 0.11], [0.032, 0.11], [0.022, 0.012], [0.0, 0.012]], 9, cat(0.26, 0.1, 0.03), 1.0, 1.0);
        }
        melon(m, -0.2, -1.4, 0.0);
        galon(m, 0.15, -1.55, 0.0);
        degan(m, 1.6, -1.7, 0.0, 20, 14);
        for x in [-1.5, 0.6, 2.0] {
            lampuan(m, x, 0.0, 2.25, 0.2);
        }
    })
}
/// a spoked wheel standing in the x-z plane
pub fn roda(r: f64) -> Mesh {
    bikin(|m| {
        pipa(
            m,
            (0..25).map(|i| [r * cos((i as f64) / 24.0 * 6.2832), 0.0, r * sin((i as f64) / 24.0 * 6.2832)]).collect::<Vec<_>>(),
            0.022,
            WARNA.hitam,
            7,
        );
        pipa(
            m,
            (0..25).map(|i| [(r - 0.03) * cos((i as f64) / 24.0 * 6.2832), 0.0, (r - 0.03) * sin((i as f64) / 24.0 * 6.2832)]).collect::<Vec<_>>(),
            0.011,
            logam(0.6, 0.6, 0.6),
            5,
        );
        for i in 0..14 {
            pipa(
                m,
                [[0.0, 0.0, 0.0], [(r - 0.03) * cos((i as f64) / 14.0 * 6.2832), 0.0, (r - 0.03) * sin((i as f64) / 14.0 * 6.2832)]],
                0.003,
                logam(0.6, 0.6, 0.6),
                4,
            );
        }
        pipa(m, [[0.0, -0.05, 0.0], [0.0, 0.05, 0.0]], 0.022, logam(0.5, 0.5, 0.5), 8);
    })
}
/// a gate over the side road, in the shape of a split temple
pub fn gapura(l: usize) -> Mesh {
    selesai(l, |m| {
        let merah = bata(0.3, 0.1, 0.055);
        let w = tembok(0.62, 0.6, 0.54);
        for s in [-1.0, 1.0] {
            let x = s * 6.6;
            let L = [
                [2.1, 0.5, 1.9],
                [1.8, 0.35, 1.6],
                [1.5, 1.9, 1.3],
                [1.75, 0.18, 1.5],
                [1.95, 0.16, 1.7],
                [1.55, 0.55, 1.35],
                [1.7, 0.14, 1.5],
                [1.2, 0.5, 1.05],
                [1.35, 0.13, 1.2],
                [0.85, 0.45, 0.8],
                [1.0, 0.12, 0.92],
                [0.5, 0.45, 0.5],
            ];
            let mut z = -0.6;
            for (i, [a, h, d]) in L.tiap().enumerate() {
                // the inner side is one plain cut from top to bottom
                let inn = x - s * 0.75;
                let c = inn + s * a / 2.0;
                balok(m, c, 0.0, z, a, d, h, if i % 3 == 0 || (l != 0) { merah } else { if i % 3 == 1 { tone(merah, 1.15) } else { w } }, 0.02);
                if (!(l != 0) && h > 0.4) && i > 1 {
                    for t in [-1.0, 1.0] {
                        for k in 0..3 {
                            balok(
                                m,
                                c + ((k as f64) - 1.0) * a * 0.27,
                                t * (d / 2.0 + 0.015),
                                z + h * 0.2,
                                a * 0.18,
                                0.04,
                                h * 0.6,
                                tone(merah, 0.8),
                                0.012,
                            );
                        }
                    }
                }
                z += h;
            }
            bola(m, x - s * 0.5, 0.0, z + 0.12, 0.17, w, 14, 1.4);
        }
        for z in [4.86, 6.5] {
            balok(m, 0.0, 0.0, z, if z > 6.0 { 10.7 } else { 13.2 }, 0.12, 0.1, logam(0.4, 0.41, 0.42), 0.01);
        }
        balok(m, 0.0, 0.0, 4.98, 10.6, 0.16, 1.5, WARNA.hijau, 0.015);
        poster(m, "gapura", 0.0, -0.083, 5.0, 10.4, 1.45, 0.0);
        pasang(m, &bikin(|m| poster(m, "selamat", 0.0, -0.083, 5.1, 10.4, 1.15, 0.0)), Pasang { yaw: PI, ..Default::default() });
        if l != 0 {
            return;
        }
        for s in [-1.0, 1.0] {
            pipa(m, [[s * 5.4, 0.0, 6.3], [s * 5.4, 0.0, 8.6]], [0.03, 0.018], BAMBU, 7);
            bendera(m, s * 5.4, 0.0, 7.75, 1.2, 0.8);
        }
    })
}
