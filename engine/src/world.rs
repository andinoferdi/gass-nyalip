//! The road itself: where it runs, how it falls, and the shape of the ground beside it. Shared by the game and by the world build.
use crate::math::*;
pub use crate::run_coast::{hill_at, profile, run, use_run};

/// Half width of the asphalt, metres.
pub const RHW: f64 = 3.75;

/// The same contact patch drives tyre forces, sound and the visible wake.
/// The outer strip of the road mesh is broken gravel. Beyond it, sand and
/// loose earth build up unevenly along the shoulder. Bridge decks stay hard.
#[derive(Default, Clone, Copy, Debug)]
pub struct Bahu {
    pub lepas: f64,
    pub pasir: f64,
}
pub fn bahu(s: f64, u: f64) -> Bahu {
    let d = u.abs() - RHW;
    if d <= 0.0 || crate::ground::on_bridge(s) {
        return Bahu::default();
    }
    let lepas = sst(0.0, 0.17, d);
    let depth = sst(crate::ground::EDGE - RHW, 1.25, d);
    let pasir = if depth > 0.0 { depth * (0.72 + 0.28 * noise(s * 0.13, u * 0.75)) } else { 0.0 };
    Bahu { lepas, pasir }
}
impl Bahu {
    /// Rolling resistance grows as the tyre pushes a wedge of loose soil ahead.
    pub fn seret(self, speed: f64) -> f64 {
        let v = sst(1.0, 28.0, speed.abs());
        self.lepas * mix(0.78 + 0.98 * v, 2.0 + 2.6 * v, self.pasir)
    }
    pub fn grip(self) -> f64 {
        1.0 - self.lepas * (0.29 + 0.25 * self.pasir)
    }
}

// ---------- noise
fn h2(i: i32, j: i32) -> f64 {
    let x = i.wrapping_mul(374761393).wrapping_add(j.wrapping_mul(668265263));
    let x = (x ^ ((x as u32) >> 13) as i32).wrapping_mul(1274126177);
    (x as u32 ^ (x as u32 >> 16)) as f64 / 4294967295.0
}
pub fn noise(x: f64, y: f64) -> f64 {
    let (fi, fj) = (x.floor(), y.floor());
    let (i, j) = (i32_of(fi), i32_of(fj));
    let (a, b) = (x - fi, y - fj);
    let a = a * a * (3.0 - 2.0 * a);
    let b = b * b * (3.0 - 2.0 * b);
    let (i1, j1) = (i.wrapping_add(1), j.wrapping_add(1));
    mix(mix(h2(i, j), h2(i1, j), a), mix(h2(i, j1), h2(i1, j1), a), b) * 2.0 - 1.0
}
pub fn fbm(mut x: f64, mut y: f64, o: usize) -> f64 {
    let (mut s, mut a) = (0.0, 0.5);
    for _ in 0..o {
        s += a * noise(x, y);
        x = x * 2.03 + 17.1;
        y = y * 2.03 - 9.7;
        a *= 0.5;
    }
    s
}

/// Where a road is tied to the world: at which metre of it, at which place and height, and which way it heads there.
#[derive(Clone, Copy, Debug)]
pub struct Joint {
    pub at: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub h: f64,
}
/// One place on the road: position, heading, bend and fall.
#[derive(Clone, Copy, Debug, Default)]
pub struct At {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub h: f64,
    pub k: f64,
    pub g: f64,
}
#[allow(non_snake_case)]
#[derive(Clone, Debug)]
pub struct Path {
    pub step: f64,
    pub X: Vec<f64>,
    pub Y: Vec<f64>,
    pub Z: Vec<f64>,
    pub H: Vec<f64>,
    pub K: Vec<f64>,
    pub G: Vec<f64>,
    pub n: usize,
    pub len: f64,
}
impl Path {
    /// The road of the run in use.
    pub fn new() -> Path {
        let r = run();
        Path::lay(&r.course, r.top, 0.5, r.joint)
    }
    /// Lays out segments of [length, bend, fall]. Without a joint the road starts at 0,0, `top` high, heading 0.
    #[allow(non_snake_case)]
    pub fn lay(segs: &[[f64; 3]], top: f64, step: f64, tie: Option<Joint>) -> Path {
        let (mut X, mut Y, mut Z, mut H, mut K, mut G) = (vec![], vec![], vec![], vec![], vec![], vec![]);
        let (mut x, mut y, mut z, mut h, mut k0, mut g0) = (0.0, 0.0, top, 0.0, 0.0, segs[0][2]);
        for &[len, k1, g1] in segs {
            let n = round(len / step);
            for i in 0..n as usize {
                let w = sst(0.0, 1.0, (i as f64 + 0.5) / n);
                let (k, g) = (mix(k0, k1, w), mix(g0, g1, w));
                X.push(x);
                Y.push(y);
                Z.push(z);
                H.push(h);
                K.push(k);
                G.push(g);
                h += k * step;
                x += sin(h) * step;
                y += cos(h) * step;
                z -= g * step;
            }
            k0 = k1;
            g0 = g1;
        }
        if let Some(tie) = tie {
            let i = round(tie.at / step) as usize;
            let a = tie.h - H[i];
            let (c, q) = (cos(a), sin(a));
            let (x0, y0, z0) = (X[i], Y[i], Z[i]);
            for j in 0..X.len() {
                let (dx, dy) = (X[j] - x0, Y[j] - y0);
                X[j] = tie.x + dx * c + dy * q;
                Y[j] = tie.y - dx * q + dy * c;
                Z[j] += tie.z - z0;
                H[j] += a;
            }
        }
        let n = X.len();
        Path { step, X, Y, Z, H, K, G, n, len: n as f64 * step }
    }
    pub fn at(&self, s: f64) -> At {
        let f = clamp(s / self.step, 0.0, self.n as f64 - 1.001);
        let i = f.floor() as usize;
        let t = f - i as f64;
        let l = |a: &[f64]| mix(a[i], a[i + 1], t);
        At { x: l(&self.X), y: l(&self.Y), z: l(&self.Z), h: l(&self.H), k: l(&self.K), g: l(&self.G) }
    }
}
impl Default for Path {
    fn default() -> Self {
        Path::new()
    }
}
pub fn crown(u: f64) -> f64 {
    0.035 * (1.0 - sq(u / RHW)) - if u.abs() > RHW { 0.03 } else { 0.0 }
}
/// A place in the world: metre s of the road, u metres right of its middle, dz over it.
pub fn place(path: &Path, s: f64, u: f64, dz: f64) -> V3 {
    let p = path.at(s);
    [p.x + cos(p.h) * u, p.y - sin(p.h) * u, p.z + dz]
}
