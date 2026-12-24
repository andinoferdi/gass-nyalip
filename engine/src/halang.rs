//! What the hills hide. The road winds round headlands, and most of what lies ahead of the camera stands behind one of them. From the drawn ground a map of heights is made, each cell as low as the ground gets anywhere in it. For every picture rays run out over it in all directions in view, and each keeps how steeply one has to look up to see past what it has crossed so far. A ball that stays below that in every direction it covers cannot be seen. Whatever is uncertain counts as open: nothing that could show is ever left out.
use crate::math::*;
use std::f32::consts::TAU;

/// How wide a cell is in each map, in metres, and how far past the road the map reaches. Farther out the slices are wider, and so the cells have to be.
const PETA: [[f64; 2]; 3] = [[4.0, 320.0], [12.0, 1600.0], [48.0, 8000.0]];
/// The ground is taken to be lower than it is by this much, so that what barely peeks over it stays.
const LONGGAR: f32 = 0.6;
/// So many directions all round.
const ARAH: usize = 512;
/// The first step of a ray, and each further step as a part of the way so far.
const MULAI: f64 = 6.0;
const MAJU: f64 = 0.05;
const JAUH: f64 = 9000.0;
const KOSONG: f32 = -1e9;

struct Peta {
    x0: f64,
    y0: f64,
    sel: f64,
    w: usize,
    h: usize,
    /// The lowest ground of every cell and the eight round it.
    z: Vec<f32>,
}
impl Peta {
    fn new([x0, y0, x1, y1]: [f64; 4], sel: f64) -> Peta {
        let n = |a: f64| (a / sel).ceil().max(1.0) as usize;
        let (w, h) = (n(x1 - x0), n(y1 - y0));
        Peta { x0, y0, sel, w, h, z: vec![KOSONG; w * h * 4] }
    }
    /// Every cell is felt at four places. Each keeps the highest ground over it.
    fn segitiga(&mut self, p: [V3; 3]) {
        let s = self.sel / 2.0;
        let q = p.map(|v| [(v[0] - self.x0) / s - 0.5, (v[1] - self.y0) / s - 0.5]);
        let (w, h) = (self.w as f64 * 2.0, self.h as f64 * 2.0);
        let lo = |i: usize| max(0.0, min(min(q[0][i], q[1][i]), q[2][i]).ceil());
        let hi = |i: usize, n: f64| min(n - 1.0, max(max(q[0][i], q[1][i]), q[2][i]).floor());
        let (a, b, c, d) = (lo(0), hi(0, w), lo(1), hi(1, h));
        let l = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
        if a > b || c > d || l.abs() < 1e-12 {
            return;
        }
        for y in c as usize..=d as usize {
            for x in a as usize..=b as usize {
                let (dx, dy) = (x as f64 - q[0][0], y as f64 - q[0][1]);
                let u = (dx * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * dy) / l;
                let v = ((q[1][0] - q[0][0]) * dy - dx * (q[1][1] - q[0][1])) / l;
                if u < -1e-9 || v < -1e-9 || u + v > 1.0 + 1e-9 {
                    continue;
                }
                let z = (p[0][2] + u * (p[1][2] - p[0][2]) + v * (p[2][2] - p[0][2])) as f32;
                let o = &mut self.z[y * self.w * 2 + x];
                *o = o.max(z);
            }
        }
    }
    /// Now every place knows the lowest of its cell and those round it. A cell with a hole in it hides nothing.
    fn tutup(&mut self) {
        let (w, h) = (self.w, self.h);
        let mut a = vec![KOSONG; w * h];
        for y in 0..h {
            for x in 0..w {
                let at = (y * 2) * w * 2 + x * 2;
                a[y * w + x] = [at, at + 1, at + w * 2, at + w * 2 + 1].map(|i| self.z[i]).into_iter().fold(f32::MAX, f32::min);
            }
        }
        let mut b = vec![KOSONG; w * h];
        for y in 1..h.max(2) - 1 {
            for x in 1..w.max(2) - 1 {
                b[y * w + x] =
                    (y - 1..=y + 1).flat_map(|j| (x - 1..=x + 1).map(move |i| (j, i))).map(|(j, i)| a[j * w + i]).fold(f32::MAX, f32::min) - LONGGAR;
            }
        }
        self.z = b;
    }
    fn di(&self, x: f64, y: f64) -> f32 {
        let (i, j) = (((x - self.x0) / self.sel) as i32, ((y - self.y0) / self.sel) as i32);
        // the outermost cells are empty, so whatever falls short of the map may as well land there
        if i < 0 || j < 0 || i >= self.w as i32 || j >= self.h as i32 { KOSONG } else { self.z[j as usize * self.w + i as usize] }
    }
}
pub struct Halang {
    peta: [Peta; 3],
    /// How far each step of a ray lies from the camera.
    r: Vec<f64>,
    /// What to divide by at each step for ground above the camera, and below it: from anywhere in the slice the least steep it can be.
    bagi: Vec<[f32; 2]>,
    /// Up to which step a slice is narrow enough for each map: they have looked one cell round every place.
    batas: [usize; 3],
    /// For every direction and step the steepest look that the ground up to there still stops.
    naik: Vec<f32>,
    ada: Vec<bool>,
    c: V3,
    /// Off: everything counts as open.
    pub nyala: bool,
}
impl Halang {
    /// Where the road runs: x and y from, x and y to.
    pub fn new([x0, y0, x1, y1]: [f64; 4]) -> Halang {
        let mut r = vec![MULAI];
        while r[r.len() - 1] < JAUH {
            let a = r[r.len() - 1];
            r.push(a + max(PETA[0][0] * 0.75, a * MAJU));
        }
        let lebar = |r: f64| r * TAU as f64 / ARAH as f64 / 2.0;
        let bagi = r.iter().map(|&r| [1.0 / (r + lebar(r)), 1.0 / max(r - lebar(r), 1.0)].map(|v| v as f32)).collect();
        let batas = PETA.map(|[s, _]| r.partition_point(|&r| lebar(r) < s * 0.9));
        Halang {
            bagi,
            batas,
            peta: PETA.map(|[s, m]| Peta::new([x0 - m, y0 - m, x1 + m, y1 + m], s)),
            naik: vec![0.0; ARAH * r.len()],
            ada: vec![false; ARAH],
            r,
            c: [0.0; 3],
            nyala: false,
        }
    }
    /// v: corners, so many numbers each, the place first.
    pub fn tanah(&mut self, v: &[f32], st: usize, index: &[u32]) {
        for t in index.chunks_exact(3) {
            let p = [0, 1, 2].map(|i| [0, 1, 2].map(|k| v[t[i] as usize * st + k] as f64));
            self.peta.iter_mut().for_each(|q| q.segitiga(p));
        }
    }
    pub fn siap(&mut self) {
        self.peta.iter_mut().for_each(Peta::tutup);
    }
    fn arah(x: f64, y: f64) -> f64 {
        y.atan2(x) / TAU as f64 * ARAH as f64
    }
    /// The camera stands here. fwd: where it looks, half: how wide, in radians to either side.
    pub fn lihat(&mut self, c: V3, fwd: V3, half: f64) {
        self.c = c;
        self.ada.fill(false);
        self.nyala = hypot(&[fwd[0], fwd[1]]) > 0.5;
        // from under the ground everything would be hidden
        let z = self.peta.iter().map(|q| q.di(c[0], c[1])).find(|z| *z > KOSONG * 0.5).unwrap_or(KOSONG);
        self.nyala &= (z as f64) < c[2];
        if !self.nyala {
            return;
        }
        let n = self.r.len();
        let m = Self::arah(fwd[0], fwd[1]);
        let k = (half / TAU as f64 * ARAH as f64).ceil() + 3.0;
        for i in (m - k).floor() as i64..=(m + k).ceil() as i64 {
            let i = i.rem_euclid(ARAH as i64) as usize;
            if self.ada[i] {
                continue;
            }
            self.ada[i] = true;
            // the middle of the slice that this direction stands for
            let (s, d) = ((i as f64 + 0.5) / ARAH as f64 * TAU as f64).sin_cos();
            let mut most = KOSONG;
            let row = &mut self.naik[i * n..][..n];
            for (j, ((&r, bagi), o)) in self.r.iter().zip(&self.bagi).zip(row).enumerate() {
                let (x, y) = (c[0] + d * r, c[1] + s * r);
                let mut z = KOSONG;
                for (q, to) in self.peta.iter().zip(self.batas) {
                    if j < to && z < KOSONG * 0.5 {
                        z = q.di(x, y);
                    }
                }
                if z > KOSONG * 0.5 {
                    let up = z - c[2] as f32;
                    most = most.max(up * bagi[(up <= 0.0) as usize]);
                }
                *o = most;
            }
        }
    }
    /// Nothing of this ball can be seen past the ground before it.
    pub fn tertutup(&self, x: f64, y: f64, z: f64, r: f64) -> bool {
        if !self.nyala {
            return false;
        }
        let (dx, dy) = (x - self.c[0], y - self.c[1]);
        let d = hypot(&[dx, dy]);
        let near = d - r;
        // the last step that lies before it with room to spare
        let j = self.r.partition_point(|q| *q + PETA[0][0] < near);
        if j < 3 {
            return false;
        }
        let up = z + r - self.c[2];
        let steep = (up / if up > 0.0 { near } else { d + r }) as f32;
        let m = Self::arah(dx, dy);
        let k = (r / d).min(1.0).asin() / TAU as f64 * ARAH as f64;
        let n = self.r.len();
        ((m - k).floor() as i64..=(m + k).floor() as i64).all(|i| {
            let i = i.rem_euclid(ARAH as i64) as usize;
            self.ada[i] && self.naik[i * n + j - 1] > steep
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rough country: ridges across, and hills on them.
    fn z(x: f64, y: f64) -> f64 {
        18.0 * (x * 0.021).sin() + 12.0 * (y * 0.017 + 1.0).cos() + 6.0 * (x * 0.06 + y * 0.05).sin()
    }
    fn dunia() -> Halang {
        let mut h = Halang::new([-100.0, -100.0, 100.0, 100.0]);
        let (n, st) = (161usize, 5.0);
        let v: Vec<f32> = (0..n * n)
            .flat_map(|i| {
                let (x, y) = ((i % n) as f64 * st - 400.0, (i / n) as f64 * st - 400.0);
                [x as f32, y as f32, z(x, y) as f32]
            })
            .collect();
        let mut index = vec![];
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                let a = (j * n + i) as u32;
                let w = n as u32;
                index.extend([a, a + 1, a + w + 1, a, a + w + 1, a + w]);
            }
        }
        h.tanah(&v, 3, &index);
        h.siap();
        h
    }
    /// Whether the straight line between two places runs above the ground all the way.
    fn bebas(a: V3, b: V3) -> bool {
        (1..400).all(|i| {
            let t = i as f64 / 400.0;
            let p = [0, 1, 2].map(|k| mix(a[k], b[k], t));
            p[2] > z(p[0], p[1]) + 0.35
        })
    }
    #[test]
    fn whatever_can_be_seen_is_kept_and_much_is_left_out() {
        let mut h = dunia();
        let (mut hidden, mut all) = (0, 0);
        for q in 0..24 {
            let a = q as f64 * 0.7;
            let (x, y) = (200.0 * (a * 1.3).cos(), 200.0 * (a * 0.9).sin());
            let c = [x, y, z(x, y) + 2.0 + (q % 4) as f64 * 3.0];
            h.lihat(c, [a.cos(), a.sin(), 0.0], 0.8);
            for i in 0..2500 {
                let g = |k: f64| (i as f64 * k).fract();
                let (d, b) = (30.0 + 450.0 * g(0.618), a - 0.7 + 1.4 * g(0.387));
                let (px, py) = (c[0] + d * b.cos(), c[1] + d * b.sin());
                if px.abs() > 380.0 || py.abs() > 380.0 {
                    continue;
                }
                let r = 0.5 + 6.0 * g(0.271);
                let p = [px, py, z(px, py) + r * 0.6];
                all += 1;
                if !h.tertutup(p[0], p[1], p[2], r) {
                    continue;
                }
                hidden += 1;
                // its top, its sides and its middle
                for e in [
                    [0.0, 0.0, 1.0],
                    [0.0, 0.0, 0.0],
                    [-b.sin(), b.cos(), 0.0],
                    [b.sin(), -b.cos(), 0.0],
                    [-b.cos(), -b.sin(), 0.0],
                    [-b.sin() * 0.7, b.cos() * 0.7, 0.7],
                    [b.sin() * 0.7, -b.cos() * 0.7, 0.7],
                ] {
                    let s = add(p, mul(e, r * 0.99));
                    assert!(!bebas(c, s), "dari {c:?} terlihat {s:?}, bola {p:?} {r}");
                }
            }
        }
        assert!(hidden * 5 > all, "{hidden} dari {all}");
    }
    #[test]
    fn a_hole_in_the_ground_hides_nothing() {
        let mut h = Halang::new([-10.0, -10.0, 10.0, 10.0]);
        h.siap();
        h.lihat([0.0, 0.0, 2.0], [1.0, 0.0, 0.0], 0.8);
        assert!(!h.tertutup(80.0, 0.0, -30.0, 2.0));
    }
}
