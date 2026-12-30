//! Fresh loads on the farm bike and the greengrocer’s motorbike.
use super::*;

const TALI: Warna = polos(0.59, 0.392, 0.159);
const IKAT: [f64; 2] = [0.27, 0.60];

/// Each sheaf runs from cut stalks to loose blades. The two side bundles point
/// aft. The bundle on the seat lies across them, clear of the rider's back.
struct Unting {
    asal: V3,
    panjang: f64,
    lebar: f64,
    tinggi: f64,
    melintang: bool,
}
impl Unting {
    fn at(&self, t: f64, u: f64, v: f64) -> V3 {
        let d = t * self.panjang;
        let offset = if self.melintang { [d, u, v] } else { [u, d, v] };
        add(self.asal, offset)
    }
    // The bands cinch down on both stalks and blades. Between them the
    // leaves bow out and beyond the back band the free ends fan apart.
    fn radius(t: f64) -> f64 {
        let gap = min((t - IKAT[0]).abs(), (t - IKAT[1]).abs());
        0.87 + 0.115 * sst(0., 0.16, gap) + 0.061 * sst(0.65, 0.97, t) - 0.152 * sst(0.21, 0., t)
    }
    fn ikat(&self, m: &Mesh, l: usize) {
        for t in IKAT {
            let n = if l == 0 { 24 } else { 12 };
            let loop_at = |a: f64| self.at(t, (self.lebar * Self::radius(t) + 0.009) * cos(a), (self.tinggi * Self::radius(t) + 0.009) * sin(a));
            pipa(m, (0..=n).map(|j| loop_at(TAU * j as f64 / n as f64)).collect::<Vec<_>>(), 0.011, TALI, if l == 0 { 6 } else { 3 });
            if l == 0 {
                let knot = loop_at(if self.melintang { 0.28 } else { 1.48 });
                bola(m, knot[0], knot[1], knot[2], 0.019, TALI, 7, 0.82);
                pipa(m, [knot, add(knot, [0.02, 0.046, -0.009]), add(knot, [0.045, 0.087, -0.064])], [0.009, 0.006, 0.004], TALI, 5);
            }
        }
    }
    fn isi(&self, m: &Mesh, l: usize, seed: usize) {
        let rng = dice(seed);
        let n = match l {
            0 => 165,
            1 => 40,
            _ => 18,
        };
        // Distribute blades over the cut section, not over a solid hull. The
        // outer ones follow the bundle, with a few fine older leaves among them.
        for i in 0..n {
            let outer = i % 3 == 0;
            let r = if outer { 0.95 + 0.05 * rng.r() } else { rng.r().sqrt() * 0.95 };
            let a = i as f64 * 2.399963 + 0.22 * rng.r();
            // A stalk enters the bundle at a slight angle, crossing its neighbours.
            let skew = 0.78 * (rng.r() - 0.5);
            let wander = 0.109 * (rng.r() - 0.5);
            let arch = 0.019 + 0.058 * rng.r();
            let curl = 0.127 * (rng.r() - 0.5);
            let angle = if outer { a } else { rng.r() * TAU };
            let twist = 2.01 * (rng.r() - 0.5);
            let start = -0.054 + 0.11 * rng.r();
            let end = 0.822 + 0.271 * rng.r();
            let sag = (0.065 + 0.238 * rng.r()) * (if self.melintang { 0.74 } else { 1. });
            let fan = (rng.r() - 0.5) * 0.154;
            let bow = (rng.r() - 0.5) * 0.05;
            let width = match l {
                0 => 0.008 + 0.011 * rng.r(),
                1 => 0.032,
                _ => 0.048,
            };
            let base = match (rng.r() * 12.) as usize {
                0 => daun(0.322, 0.259, 0.071),
                1..=3 => daun(0.235, 0.318, 0.046),
                4..=7 => daun(0.122, 0.239, 0.043),
                _ => daun(0.057, 0.16, 0.024),
            };
            let blade = tone(base, 0.73 + 0.56 * rng.r());
            let stalk = daun(0.44, 0.493, 0.143);
            let pos = |t: f64| {
                let loose = max(0., (t - IKAT[1]) / (end - IKAT[1]));
                let theta = a + skew * (t - 0.43) + wander * sin(TAU * t);
                let (sn, cs) = (sin(theta), cos(theta));
                let slack = sin(PI * (t - IKAT[0]) / (IKAT[1] - IKAT[0])) * sin(PI * t);
                let d = r * (Self::radius(t) + curl * slack);
                let u = self.lebar * cs * d + bow * slack + fan * sq(loose);
                let v = self.tinggi * sn * d + arch * sin(PI * loose) + wander * slack * 0.37 + curl * sst(0.26, 0., t) - sag * sq(loose);
                // Keep the inner trailing ends outside the tyre, lamp and plate.
                let u = if self.melintang { u } else { sign(self.asal[0]) * max(0.145, self.asal[0].abs() + sign(self.asal[0]) * u) - self.asal[0] };
                self.at(t, u, max(v, 0.208 - self.asal[2]))
            };
            if l == 0 && i % 3 == 0 {
                let cut = pos(start);
                let end = pos(0.186);
                let size = 0.005 + 0.005 * rng.r();
                pipa(m, [cut, end], [size, size * 0.74], tone(stalk, 0.59 + 0.54 * rng.r()), 5);
                let ring = (0..5)
                    .map(|j| {
                        let a = TAU * j as f64 / 5.;
                        add(cut, sub(self.at(0., size * cos(a), size * sin(a)), self.asal))
                    })
                    .collect::<Vec<_>>();
                flat(m, &ring, daun(0.78, 0.692, 0.335));
            }
            let steps = [
                start,
                0.147,
                IKAT[0],
                0.351,
                0.435,
                0.52,
                IKAT[1],
                mix(IKAT[1], end, 0.216),
                mix(IKAT[1], end, 0.435),
                mix(IKAT[1], end, 0.708),
                end,
            ];
            let mut prev: Option<[usize; 2]> = None;
            for (j, t) in steps.into_iter().enumerate() {
                if ((l > 0 || !outer) && matches!(j, 3 | 5 | 7)) || (l > 0 && matches!(j, 1 | 9)) {
                    continue;
                }
                let p = pos(t);
                let along = nrm(sub(pos(t + 0.002), pos(t - 0.002)));
                let a = angle + twist * (t - 0.41) + skew * sin(TAU * t);
                let across = sub(self.at(0., -sin(a), cos(a)), self.asal);
                let normal = nrm(cross(across, along));
                let w = width * (0.35 + 0.65 * sst(0., 0.25, t)) * (1. - 0.976 * sst(0.668, end, t));
                let mut c = if j == 0 {
                    stalk
                } else if j == 1 {
                    tone(blade, 1.24)
                } else {
                    blade
                };
                // Only the unbound part moves. The fractional part of the leaf
                // material carries its bend weight to the traffic vertex shader.
                c[2] += 0.375 * sq(max(0., (t - IKAT[1]) / (end - IKAT[1])));
                let pair = [-1., 1.].map(|s| m.add(add(p, mul(across, s * w)), nrm(add(normal, mul(across, 0.33 * s))), tone(c, 1. + 0.116 * s)));
                if let Some([a, b]) = prev {
                    m.tri(a, b, pair[0]);
                    m.tri(pair[0], b, pair[1]);
                }
                prev = Some(pair);
            }
        }
        if l < 2 {
            self.ikat(m, l);
        }
    }
}

pub(super) fn pakan(m: &Mesh, l: usize) {
    for s in [-1., 1.] {
        let sisi = Unting { asal: [s * 0.361, 0.241, 0.685], panjang: 0.887, lebar: 0.193, tinggi: 0.225, melintang: false };
        sisi.isi(m, l, if s < 0. { 39 } else { 41 });
        if l < 2 {
            // Sling from the grab rail, underneath each bundle, back over the saddle.
            for t in IKAT {
                let y = sisi.at(t, 0., 0.)[1];
                pipa(m, [[s * 0.116, y, 0.779], [s * 0.167, y, 0.523], [s * 0.365, y, 0.474], [s * 0.468, y, 0.524]], 0.012, KARET, 5);
            }
            pipa(
                m,
                [[s * 0.13, 0.36, 0.756], [s * 0.182, 0.425, 1.054], [s * 0.182, 0.575, 1.148], [s * 0.182, 0.736, 1.099], [s * 0.126, 0.834, 0.803]],
                0.009,
                KARET,
                6,
            );
        }
    }
    Unting { asal: [-0.465, 0.59, 0.997], panjang: 1.054, lebar: 0.211, tinggi: 0.164, melintang: true }.isi(m, l, 47);
}

/// Four bunches of mustard greens in each pannier. Pale ribs grow upwards
/// from the cut stalk, the larger outer leaves folding over the crate.
pub(super) fn sawi(m: &Mesh, side: f64, l: usize) {
    let rng = dice(if side < 0. { 59 } else { 61 });
    let leaves = [12, 6, 3][l];
    for row in 0..4 {
        let root = [side * (0.33 + 0.068 * rng.r()), 0.3 + row as f64 * 0.175, 0.919];
        let tint = 0.76 + 0.43 * rng.r();
        let phase = TAU * rng.r();
        for j in 0..leaves {
            let a = phase + j as f64 * 2.39996;
            let dir = [cos(a), sin(a), 0.];
            let across = [dir[1], -dir[0], 0.];
            let outer = 1. - j as f64 / leaves as f64;
            let reach = 0.044 + 0.15 * outer + 0.028 * rng.r();
            let up = 0.25 + 0.089 * rng.r();
            let fall = 0.064 + 0.213 * sq(outer);
            let width = (0.039 + 0.024 * rng.r()) * [1., 1.27, 1.64][l];
            let green = tone(daun(0.119, 0.30, 0.029), tint * (1.55 - 0.98 * outer));
            let mut prev: Option<[usize; 2]> = None;
            for (k, (t, w)) in [(0., 0.17), (0.34, 0.32), (0.57, 0.81), (0.78, 1.), (0.94, 0.71), (1., 0.13)].into_iter().enumerate() {
                if (l > 0 && matches!(k, 1 | 4)) || (l > 1 && k == 2) {
                    continue;
                }
                let mut mid = add(root, mul(dir, reach * (0.08 + t * t)));
                mid[2] += up * t - fall * sq(t) * t;
                let mut tangent = mul(dir, 2. * t * reach);
                tangent[2] = up - 3. * fall * sq(t);
                let n = nrm(cross(across, tangent));
                let mut color = if k == 0 { daun(0.53, 0.64, 0.17) } else { green };
                color[2] += 0.13 * sq(t);
                let pair = [-1., 1.].map(|s| {
                    let z = 0.009 * w * sin(17. * t + a + 2. * s);
                    let p = add(add(mid, mul(across, s * width * w)), mul(n, z));
                    m.add(p, nrm(add(n, mul(across, -0.45 * s))), tone(color, 1. + s * 0.08))
                });
                if let Some([a, b]) = prev {
                    m.tri(a, b, pair[0]);
                    m.tri(pair[0], b, pair[1]);
                }
                prev = Some(pair);
            }
        }
    }
}

/// Small portions tied to the timber rails. Space them by the width of
/// the bags so the knots actually reach the strings and stay off the rider.
pub(super) fn dagangan(m: &Mesh, l: usize) {
    let rng = dice(5);
    let palette = [daun(0.42, 0.054, 0.026), daun(0.69, 0.41, 0.11), daun(0.073, 0.26, 0.035), daun(0.66, 0.58, 0.41), daun(0.22, 0.079, 0.015)];
    for s in [-1., 1.] {
        for i in 0..6 {
            let (x, y) = if i < 4 { (0.50 * s, 0.344 + i as f64 * 0.14) } else { (s * (0.326 + 0.126 * (i - 4) as f64), 0.92) };
            let z = 1.238 + 0.072 * rng.r();
            let width = 0.047 + 0.014 * rng.r();
            let h = 0.167 + 0.046 * rng.r();
            let c = palette[(rng.r() * 5.) as usize];
            if l == 2 && i % 2 == 1 {
                continue;
            }
            pipa(m, [[x, y, 1.6], [x, y, z + h]], 0.0035, TALI, 3);
            if l == 0 {
                bubut(
                    m,
                    x,
                    y,
                    z,
                    [[0., 0.], [0.74 * width, 0.04 * h], [width, 0.24 * h], [0.89 * width, 0.55 * h], [0.14 * width, 0.91 * h], [0.24 * width, h]],
                    8,
                    c,
                    1.,
                    0.88,
                );
            } else {
                bubut(m, x, y, z, [[0., 0.], [width, 0.24 * h], [0.16 * width, h]], 5, c, 1., 1.);
            }
        }
    }
    // Clip the sachets to the back crossbar, leaving space for the tail lamp.
    belakang(m, "renceng", 0., 0.967, 1.265, 0.54, 0.35, 0.3);
}
