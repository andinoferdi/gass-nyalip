//! What the slide leaves behind: urethane dust off the wheels, scrapings off the car's flank, and the lines the wheels draw on the road.
use crate::math::*;

/// Numbers for each speck and each mark.
pub const PS: usize = 12;
pub const MS: usize = 8;
/// As many specks as there is room for, and how much of that is kept for what hangs in the air.
pub const NP: usize = 1300;
const NMOTE: usize = 640;
pub const NM: usize = 4 * 220;

fn rnd(a: f64, b: f64) -> f64 {
    a + (b - a) * random()
}
/// Local ground plane for a pebble. Each bounce loses vertical and rolling energy.
struct Pantul {
    z: f64,
    slope: V2,
}
struct Butir {
    floor: Option<Pantul>,
    x: V3,
    v: V3,
    s: f64,
    g: f64,
    t: f64,
    l: f64,
    a: f64,
    k: f64,
    m: f64,
    e: f64,
}
/// A seed or gnat that hangs in the evening air.
struct Serangga {
    b: V3,
    r: f64,
    a: f64,
    w: f64,
    p: f64,
    g: bool,
    e: f64,
}
/// Additive streak, distinct from the two existing kinds (dust streaks and motes).
pub const PIJAR: f64 = 3.0;
/// What a puff is made of: pale dust, the same in torn shreds, dry earth, a clod or stone, a torn blade of grass, a crumb of glass.
pub const KABUT: f64 = -1.0; // a fine mist behind a tyre
pub const DEBU: f64 = 0.0;
pub const SERPIH: f64 = 0.3;
pub const TANAH: f64 = 1.0;
pub const BATU: f64 = 2.0;
pub const RUMPUT: f64 = 3.0;
pub const KACA: f64 = 4.0;
pub const TETES: f64 = 5.0; // individual drops

pub struct Fx {
    p: Vec<Butir>,
    pub data: Vec<f32>,
    pub marks: Vec<f32>,
    pub n: usize,
    /// How many of them are not motes.
    pub n0: usize,
    mi: usize,
    pub mn: usize,
    pub dirty: bool,
    last: [Option<[f64; 4]>; 4],
    due: [f32; 8],
    lim: f64,
    /// How many puffs a fall may still raise off the asphalt. Without a limit they piled up in one place into a solid patch.
    pub room: f64,
    pub ring: f64,
    sc: Vec<Option<[f64; 4]>>,
    motes: Vec<Serangga>,
}
impl Default for Fx {
    fn default() -> Fx {
        let motes = (0..180)
            .map(|i| {
                let h = |k: f64| {
                    let x = sin(i as f64 * 127.1 + k * 311.7) * 43758.5453;
                    x - x.floor()
                };
                Serangga {
                    b: [h(1.0) * 20.0, h(2.0) * 20.0, h(3.0) * 4.4],
                    r: 0.0022 + 0.0042 * sq(h(4.0)),
                    a: 0.22 + 1.5 * pow(h(5.0), 3.0),
                    w: 0.6 + 2.6 * h(6.0),
                    p: h(7.0) * 6.28,
                    g: h(8.0) < 0.35,
                    e: h(9.0),
                }
            })
            .collect();
        Fx {
            p: vec![],
            data: vec![0.0; NP * PS],
            marks: vec![0.0; NM * MS],
            n: 0,
            n0: 0,
            mi: 0,
            mn: 0,
            dirty: false,
            last: [None; 4],
            due: [0.0; 8],
            lim: 1.4,
            room: 14.0,
            ring: 3.0,
            sc: vec![],
            motes,
        }
    }
}
impl Fx {
    pub fn clear(&mut self) {
        self.p.clear();
        self.lim = 1.4;
        self.room = 14.0;
        self.ring = 3.0;
        self.n = 0;
        self.n0 = 0;
        self.mi = 0;
        self.mn = 0;
        self.last = [None; 4];
        self.sc.clear();
        self.due = [0.0; 8];
    }
    /// How many grains and puffs are in the air.
    pub fn banyak(&self) -> usize {
        self.p.len()
    }
    pub fn puff(&mut self, p: V3, v: V3, size: f64, life: f64, a: f64, kind: f64, grow: f64, m: f64) {
        if self.p.len() < NP - NMOTE {
            self.p.push(Butir { floor: None, x: p, v, s: size, g: grow, t: 0.0, l: life, a, k: kind, m, e: random() });
        }
    }
    pub fn kerikil(&mut self, p: V3, v: V3, size: f64, slope: V2) {
        if self.p.len() < NP - NMOTE {
            self.p.push(Butir {
                floor: Some(Pantul { z: p[2] - 0.028, slope }),
                x: p,
                v,
                s: size,
                g: 0.,
                t: 0.,
                l: rnd(0.52, 0.90),
                a: 1.,
                k: 0.,
                m: BATU,
                e: random(),
            });
        }
    }
    fn mark(&mut self, l: [f64; 4], p: V3, a: f64) {
        let o = self.mi * MS;
        for (m, v) in self.marks[o..o + MS].iter_mut().zip([l[0], l[1], l[2], l[3], p[0], p[1], p[2], a]) {
            *m = v as f32;
        }
        self.mi = (self.mi + 1) % NM;
        self.mn = NM.min(self.mn + 1);
        self.dirty = true;
    }
    /// What a sliding body leaves on the asphalt: a faint smear from where a point of it was to where it is. a 0: it has left the ground.
    pub fn scrape(&mut self, i: usize, p: V3, a: f64) {
        if self.sc.len() <= i {
            self.sc.resize(i + 1, None);
        }
        if a == 0.0 {
            self.sc[i] = None;
            return;
        }
        let Some(l) = self.sc[i] else {
            self.sc[i] = Some([p[0], p[1], p[2], 0.0]);
            return;
        };
        let d = hypot(&[p[0] - l[0], p[1] - l[1]]);
        if d < 0.14 {
            return;
        }
        if d < 1.2 {
            self.mark(l, p, a);
        }
        self.sc[i] = Some([p[0], p[1], p[2], a]);
    }
    fn emit(&mut self, i: usize, rate: f64, dt: f64) -> i32 {
        self.due[i] = (self.due[i] as f64 + rate * dt) as f32;
        let n = self.due[i] as i32;
        self.due[i] = (self.due[i] as f64 - n as f64) as f32;
        n
    }
    /// pts: world positions of the four wheels, then the left and right rear again. vel: the car's velocity. d: how far into the slide, 0 to 1. side: which way it is thrown.
    pub fn step(&mut self, dt: f64, pts: &[V3; 6], vel: V3, d: f64, side: f64, up: V3, asphalt: [bool; 4]) {
        self.room = min(14.0, self.room + 26.0 * dt);
        self.ring = min(3.0, self.ring + 2.5 * dt);
        let v = hypot(&vel);
        let k = min(1.4, v / 18.0);
        let jit = |p: V3, r: f64| [p[0] + rnd(-r, r), p[1] + rnd(-r, r), p[2] + rnd(0.0, r)];
        // a while back, while the picture was still open, the wheel was there
        let back = |c: V3, t: f64, z: f64| [c[0] - vel[0] * t, c[1] - vel[1] * t, c[2] - vel[2] * t + z];
        let fling = |f: f64, w: f64, lo: f64, hi: f64| [vel[0] * f + rnd(-w, w), vel[1] * f + rnd(-w, w), vel[2] * f + rnd(lo, hi)];
        if d > 0.25 {
            for i in 0..4 {
                if !asphalt[i] {
                    self.last[i] = None;
                    continue;
                }
                let q = pts[i];
                let c = [q[0] - up[0] * 0.033, q[1] - up[1] * 0.033, q[2] - up[2] * 0.033 + 0.004];
                for _ in 0..self.emit(i, 64.0 * d * k, dt) {
                    let f = rnd(0.1, 0.55);
                    let t = random() * dt;
                    let p = jit([c[0] - vel[0] * t, c[1] - vel[1] * t, c[2] - vel[2] * t], 0.03);
                    self.puff(p, fling(f, 0.9, 0.05, 0.75), rnd(0.025, 0.075), rnd(0.4, 1.0), rnd(0.006, 0.026) * d, 0.0, rnd(0.35, 1.0), DEBU);
                }
                // A thin veil of tyre smoke stays over the asphalt.
                for _ in 0..self.emit(i, if i > 1 { 46.0 * d * k } else { 16.0 * d * k }, dt) {
                    let f = rnd(0.02, 0.22);
                    let t = random() * dt;
                    let p = jit(back(c, t, 0.02), 0.07);
                    self.puff(p, fling(f, 0.55, 0.02, 0.28), rnd(0.05, 0.12), rnd(0.8, 1.7), rnd(0.014, 0.04) * d, 0.0, rnd(0.45, 1.05), SERPIH);
                }
                let a = min(1.0, d * k);
                match self.last[i] {
                    Some(l) if hypot(&[c[0] - l[0], c[1] - l[1]]) > 0.1 => {
                        self.mark(l, c, a);
                        self.last[i] = Some([c[0], c[1], c[2], a]);
                    }
                    None => self.last[i] = Some([c[0], c[1], c[2], 0.0]),
                    _ => {}
                }
            }
        } else {
            self.last = [None; 4];
        }
        if d > 0.62 && side != 0.0 && asphalt[if side > 0. { 3 } else { 2 }] {
            let q = pts[if side > 0.0 { 5 } else { 4 }];
            if q[2] < pts[0][2] + 0.1 {
                for _ in 0..self.emit(4, 55.0 * k, dt) {
                    let f = rnd(0.15, 0.7);
                    let p = jit([q[0], q[1], pts[0][2] - 0.03], 0.03);
                    self.puff(p, fling(f, 0.4, 0.15, 0.7), rnd(0.022, 0.045), rnd(0.3, 0.7), rnd(0.01, 0.028), 0.0, rnd(0.3, 0.7), DEBU);
                }
                for _ in 0..self.emit(5, 80.0 * k, dt) {
                    let f = rnd(0.35, 0.95);
                    let p = jit([q[0], q[1], pts[0][2] - 0.028], 0.03);
                    self.puff(p, fling(f, 0.9, 0.4, 2.2), rnd(0.0016, 0.0034), rnd(0.2, 0.5), 1.0, 1.0, 0.0, DEBU);
                }
            }
        }
        self.p.retain_mut(|p| {
            p.t += dt;
            if p.t >= p.l {
                return false;
            }
            let heavy = p.k != 0.0 || p.m > 1.0;
            let dr = exp(-(if p.m == TETES {
                2.6
            } else if p.m == RUMPUT {
                3.5
            } else if heavy {
                1.2
            } else if p.m != 0.0 {
                3.2
            } else {
                5.0
            }) * dt);
            p.v[0] *= dr;
            p.v[1] *= dr;
            p.v[2] = p.v[2] * dr
                - if p.m == KABUT {
                    0.8
                } else if p.m == RUMPUT {
                    6.0
                } else if heavy {
                    9.8
                } else {
                    -0.12
                } * dt;
            for j in 0..3 {
                p.x[j] += p.v[j] * dt;
            }
            if let Some(ground) = &mut p.floor {
                let grade = p.v[0] * ground.slope[0] + p.v[1] * ground.slope[1];
                ground.z += grade * dt;
                if p.x[2] < ground.z + p.s {
                    let impact = grade - p.v[2];
                    if impact < 0.48 {
                        return false;
                    }
                    p.x[2] = ground.z + p.s;
                    p.v = [p.v[0] * 0.63, p.v[1] * 0.63, grade * 0.63 + impact * 0.36];
                }
            }
            p.s += p.g * dt;
            true
        });
    }
    /// The list for the graphics card. cv: the camera's velocity, which with sh sets how far each speck streaks while the shutter is open. fw: where it looks, th: half the picture's width at one metre.
    /// A puff that has grown to half the picture costs as much as everything else in it, and at the end of a fall forty of them lay over one another. So the whole of the dust may cover the picture five times and no more: past that the largest go first, faded out as they grow.
    pub fn pack(&mut self, cv: V3, sh: f64, cam: Option<V3>, fw: V3, t: f64, eye: Option<V3>, th: f64) -> &[f32] {
        let lim = self.lim;
        let mut o = 0;
        let mut all = 0.0;
        for p in &self.p {
            let f = p.t / p.l;
            let solid = p.k != 0.0 || p.m > 1.0;
            let mut a = p.a * min(1.0, p.t / 0.03) * if solid { 1.0 } else { (1.0 - f) * (1.0 - f) };
            if let Some(eye) = eye.filter(|_| p.k == 0.0 && p.s > 0.05) {
                let [x, y, z] = sub(p.x, eye);
                let d = max(0.05, x * fw[0] + y * fw[1] + z * fw[2]);
                let h = p.s / d / th;
                let off = hypot(&[x - fw[0] * d, y - fw[1] * d, z - fw[2] * d]) / d / th;
                let k = (lim - h) / (lim * 0.45);
                if k <= 0.0 {
                    continue;
                }
                if k < 1.0 {
                    a *= k * k * (3.0 - 2.0 * k);
                }
                if off - h < 2.04 {
                    all += min(1.0, h) * min(1.0, h / 1.78) * if off > 1.2 { 0.5 } else { 1.0 };
                }
            }
            let row = [p.x[0], p.x[1], p.x[2], p.s, (p.v[0] - cv[0]) * sh, (p.v[1] - cv[1]) * sh, (p.v[2] - cv[2]) * sh, a, p.k, p.e, f, p.m];
            for (a, b) in self.data[o..].iter_mut().zip(row) {
                *a = b as f32;
            }
            o += PS;
        }
        self.lim = if all > 4.5 { max(0.12, lim * 0.92) } else { min(1.4, lim * 1.03) };
        self.n0 = o / PS;
        if let Some(cam) = cam {
            o = self.motes(o, cv, sh, cam, fw, t);
        }
        self.n = o / PS;
        &self.data[..o]
    }
    /// Seeds and gnats stay where they are in the world and only catch the light against the sun; a box of them travels with the camera, and those that leave it come back in on the far side.
    fn motes(&mut self, mut o: usize, cv: V3, sh: f64, cam: V3, fw: V3, t: f64) -> usize {
        let b = [20.0, 20.0, 4.4];
        let c = [cam[0] + fw[0] * 7.0, cam[1] + fw[1] * 7.0, cam[2] + 0.75];
        for m in &self.motes {
            let q = [0, 1, 2].map(|j| {
                let d = m.b[j] - c[j];
                c[j] + d - b[j] * round(d / b[j])
            });
            let k = if m.g { 0.16 } else { 0.03 };
            let x = sin(t * m.w * 2.1 + m.p) * k;
            let y = cos(t * m.w * 1.7 + m.p * 2.0) * k;
            let z = sin(t * m.w * 2.9 + m.p * 3.0) * k * 0.7;
            let f = min(1.0, (b[0] / 2.0 - max((q[0] - c[0]).abs(), (q[1] - c[1]).abs())) / 2.0);
            let row =
                [q[0] + x, q[1] + y, q[2] + z, m.r, -cv[0] * sh * 0.35, -cv[1] * sh * 0.35, -cv[2] * sh * 0.35, m.a * f * 0.6, 2.0, m.e, 0.0, 0.0];
            for (a, b) in self.data[o..].iter_mut().zip(row) {
                *a = b as f32;
            }
            o += PS;
        }
        o
    }
}
