//! What people have put beside the road: concrete poles and their wires, warning signs, arrow boards, sails at the finish.
#![allow(non_snake_case)]
use crate::build::alat::*;

pub fn PAINT(r: f64, g: f64, b: f64) -> Warna {
    [r, g, 9.0, b]
}
pub const STEEL: [f64; 4] = [1.0, 0.5, 2.0, 1.0];
/// where the wires hang on a pole: to the right, height
pub const ARMS: [[f64; 2]; 5] = [[-0.95, 8.33], [-0.38, 8.33], [0.42, 8.33], [0.98, 8.33], [0.3, 7.3]];
pub fn pole() -> Mesh {
    let m = Mesh::new();
    let n = 9;
    m.tube(
        (0..n)
            .map(|i| [0.012 * sin((i as f64) * 1.3), 0.01 * sin((i as f64) * 2.1), mix(-0.8, 8.6, (i as f64) / ((n as f64) - 1.0))])
            .collect::<Vec<_>>(),
        (0..n).map(|i| mix(0.165, 0.105, (i as f64) / ((n as f64) - 1.0))).collect::<Vec<_>>(),
        12,
        |_, _| [0.31, 0.31, 23.0, 0.28],
        true,
    );
    let arm = |x0: f64, x1: f64, z: f64| {
        m.kotak(x0, x1, -0.175, -0.085, z - 0.055, z + 0.055, [0.5, 0.4, 3.0, 1.0]);
        for s in [-1.0, 1.0] {
            let a = [s * 0.52, -0.13, z - 0.05];
            let b = [s * 0.07, -0.12, z - 0.5];
            m.tube([a, b], [0.016, 0.016], 5, |_, _| STEEL, false);
        }
    };
    arm(-1.02, 1.08, 8.18);
    arm(-0.62, 0.66, 7.18);
    for [x, z] in ARMS.tiap() {
        m.tube([[x, -0.13, z - 0.1], [x, -0.13, z - 0.045]], [0.012, 0.012], 5, |_, _| STEEL, false);
        m.tube(
            [[x, -0.13, z - 0.055], [x, -0.13, z - 0.035], [x, -0.13, z - 0.012], [x, -0.13, z + 0.002]],
            [0.035, 0.046, 0.04, 0.022],
            8,
            |_, _| PAINT(0.1, 0.13, 0.13),
            true,
        );
    }
    m.kotak(-0.13, 0.13, -0.2, -0.155, 1.55, 1.75, PAINT(0.34, 0.35, 0.34));
    m
}
pub fn post(m: &Mesh, h: f64) {
    m.kotak(-0.035, 0.035, 0.012, 0.075, -0.5, h, PAINT(0.26, 0.27, 0.27));
}
pub fn sign(s: f64) -> Mesh {
    let m = Mesh::new();
    let r = 0.57;
    let z = 2.15;
    post(&m, 2.55);
    let Q = [[-r, 0.0], [0.0, -r], [r, 0.0], [0.0, r]];
    m.face(Q.peta(|[x, y], _| [x, 0.0, z + y]), Q.peta(|[x, y], _| [x * s, y, 9.5, 0.4]), [0.0, -1.0, 0.0]);
    m.face(Q.balik().peta(|[x, y], _| [x, 0.01, z + y]), Q.peta(|_, _| PAINT(0.33, 0.34, 0.34)), [0.0, 1.0, 0.0]);
    m
}
pub fn board(s: f64) -> Mesh {
    let m = Mesh::new();
    let a = 0.31;
    let b = 0.4;
    let z = 1.22;
    post(&m, 1.55);
    let Q = [[-a, -b], [a, -b], [a, b], [-a, b]];
    m.face(Q.peta(|[x, y], _| [x, 0.0, z + y]), Q.peta(|[x, y], _| [x * s, y, 9.7, 0.4]), [0.0, -1.0, 0.0]);
    m.face(Q.balik().peta(|[x, y], _| [x, 0.01, z + y]), Q.peta(|_, _| PAINT(0.33, 0.34, 0.34)), [0.0, 1.0, 0.0]);
    m
}
/// a tall sail on a bending rod: wide in the middle, drawn in at the foot
pub fn flag() -> Mesh {
    let m = Mesh::new();
    let n = 26;
    let c = 9;
    let rod = |t: f64| [-0.02 + 0.16 * pow(max(0.0, t - 0.72) / 0.28, 2.2), 0.0, t * 4.52 + 0.02];
    m.tube(
        (0..15).map(|i| rod((i as f64) / 14.0)).collect::<Vec<_>>(),
        (0..15).map(|i| mix(0.021, 0.008, (i as f64) / 14.0)).collect::<Vec<_>>(),
        7,
        |_, _| PAINT(0.05, 0.05, 0.055),
        true,
    );
    let mut rows = vec![];
    for j in 0..=n {
        let t = (j as f64) / (n as f64);
        let z = 0.92 + t * 3.6;
        let p = rod((z - 0.02) / 4.52);
        let w = 0.77 * pow(sin(PI * min(1.0, 0.16 + t * 0.86)), 0.55) * (1.0 - 0.3 * t);
        let mut row = vec![];
        for i in 0..=c {
            let a = (i as f64) / (c as f64);
            row.push(m.add([p[0] + a * w, 0.0, z - a * a * 0.1 * (1.0 - t)], [0.0, -1.0, 0.0], [a * w / 0.78, t, 9.3, 1.0]));
        }
        rows.push(row);
    }
    for j in 0..n {
        for i in 0..c {
            m.quad(rows[j][i], rows[j][i + 1], rows[j + 1][i + 1], rows[j + 1][i]);
        }
    }
    for [a, b] in [[0.2, 0.0], [-0.2, 0.0], [0.0, 0.2], [0.0, -0.2]] {
        m.tube([[0.0, 0.0, 0.05], [a, b, -0.38]], [0.014, 0.01], 5, |_, _| PAINT(0.05, 0.05, 0.055), false);
    }
    m.kotak(-0.13, 0.13, -0.13, 0.13, -0.4, 0.03, PAINT(0.045, 0.045, 0.05));
    m
}
pub fn props(mut put: impl FnMut(&str, Mesh)) {
    put("pole", pole());
    put("signL", sign(-1.0));
    put("signR", sign(1.0));
    put("chevL", board(-1.0));
    put("chevR", board(1.0));
    put("flag", flag());
}
/// A pole on the ground: its place and which way it is turned.
#[derive(Clone, Copy, Debug)]
pub struct Tiang {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub t: f64,
}
/// five wires from pole to pole, each hanging in its own curve. a ribbon that always shows its broad side, so only its direction is stored
pub fn wires(P: &[Tiang]) -> Mesh {
    let m = Mesh::new();
    let K = 15;
    let hook = |q: Tiang, a: [f64; 2]| {
        let c = cos(q.t);
        let s = sin(q.t);
        let x = a[0];
        let y = -0.13;
        [q.x + x * c - y * s, q.y + x * s + y * c, q.z + a[1]]
    };
    let mut i = 0;
    while i + 1 < P.len() {
        for (w, a) in ARMS.tiap().enumerate() {
            let A = hook(P[i], a);
            let B = hook(P[i + 1], a);
            let L = hypot(&[B[0] - A[0], B[1] - A[1]]);
            let sag = L * (0.021 + 0.004 * (((i as f64) * 7.0 + (w as f64) * 3.0) % 5.0) / 4.0);
            let at = |t: f64| [mix(A[0], B[0], t), mix(A[1], B[1], t), mix(A[2], B[2], t) - 4.0 * sag * t * (1.0 - t)];
            let mut id = vec![];
            for k in 0..K {
                let t = (k as f64) / ((K as f64) - 1.0);
                let p = at(t);
                let q = at(min(1.0, t + 0.02));
                let r = at(max(0.0, t - 0.02));
                let d = [q[0] - r[0], q[1] - r[1], q[2] - r[2]];
                let l = hypot(&d);
                let n = d.peta(|x, _| x / l);
                id.extend([m.add(p, n, [t, 0.0, 6.4, -0.0075]), m.add(p, n, [t, 0.0, 6.4, 0.0075])]);
            }
            let mut k = 0;
            while k + 1 < K {
                m.quad(id[k * 2], id[k * 2 + 1], id[k * 2 + 3], id[k * 2 + 2]);
                k += 1;
            }
        }
        i += 1;
    }
    m
}
