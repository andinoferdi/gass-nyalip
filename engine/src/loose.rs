//! Things that lie or move on the road and aren't part of the land: stones that came down, traffic cones. Their shapes, where each one is in this picture and in the last, and the balls and cones that shade the ground (rockS and rockAO in the shaders).
use crate::math::*;
use crate::rocks::V4;
use std::collections::HashMap;

pub const SHADES: usize = 12;
pub const FLOATS: usize = 20;
/// As many as are drawn at a time.
pub const MOST: usize = 48;

/// One of them: where, turned how, how large (a scale, or a radius where that is 0), which shape, whose it is, how high the ground lies if it is at rest, tint, whether it is a cone that stands.
#[derive(Clone, Debug)]
pub struct Lepas {
    pub p: V3,
    pub q: V4,
    pub r: f64,
    pub scale: f64,
    pub k: usize,
    pub o: u64,
    pub c: f64,
    pub lie: Option<f64>,
    pub up: bool,
    /// Where it is drawn, let down onto the ground.
    pub at: V3,
}
fn turn(q: V4, v: V3) -> V3 {
    let [w, x, y, z] = q;
    let a = 2.0 * (y * v[2] - z * v[1]);
    let b = 2.0 * (z * v[0] - x * v[2]);
    let c = 2.0 * (x * v[1] - y * v[0]);
    [v[0] + w * a + y * c - z * b, v[1] + w * b + z * a - x * c, v[2] + w * c + x * b - y * a]
}
/// A traffic cone 0.72 m tall: a square rubber foot and a tapered body with rounded top. 10 floats a corner as for all props: place, normal, (height 0..1, angle 0..1, 0, part).
pub fn cone() -> (Vec<f32>, Vec<u32>) {
    const N: u32 = 20;
    fn put(v: &mut Vec<f32>, p: V3, n: V3, a: V4) -> u32 {
        v.extend(p.iter().chain(&n).chain(&a).map(|&x| x as f32));
        v.len() as u32 / 10 - 1
    }
    let ring = |v: &mut Vec<f32>, r: f64, z: f64, nz: f64, part: f64| {
        let at = v.len() as u32 / 10;
        for i in 0..=N {
            let t = i as f64 / N as f64;
            let a = t * 2.0 * PI;
            let l = hypot(&[1.0, nz]);
            put(v, [r * cos(a), r * sin(a), z], [cos(a) / l, sin(a) / l, nz / l], [z / 0.72, t, 0.0, part]);
        }
        at
    };
    let band = |i: &mut Vec<u32>, a: u32, b: u32| {
        for k in 0..N {
            i.extend([a + k, a + k + 1, b + k, a + k + 1, b + k + 1, b + k]);
        }
    };
    let (mut v, mut i) = (vec![], vec![]);
    let rows = [[0.15, 0.03, 0.2], [0.138, 0.05, 0.2], [0.034, 0.7, 0.2], [0.03, 0.714, 0.9], [0.019, 0.72, 3.0]]
        .map(|[r, z, n]| ring(&mut v, r, z, n, 1.0));
    for w in rows.windows(2) {
        band(&mut i, w[0], w[1]);
    }
    let inn = ring(&mut v, 0.013, 0.7, -0.2, 1.0);
    band(&mut i, rows[4], inn);
    // the foot: a slab with its corners cut and its rim rounded off
    let (b, c) = (0.195, 0.045);
    let o = [[b - c, -b], [b, -b + c], [b, b - c], [b - c, b], [-b + c, b], [-b, b - c], [-b, -b + c], [-b + c, -b]];
    let circle = |v: &mut Vec<f32>, k: f64, z: f64, nz: f64| {
        let at = v.len() as u32 / 10;
        for [x, y] in o {
            let l = hypot(&[x, y]);
            let m = hypot(&[1.0, nz]);
            put(v, [x * k, y * k, z], [x / l / m, y / l / m, nz / m], [z / 0.72, 0.0, 0.0, 2.0]);
        }
        at
    };
    let ribs = [circle(&mut v, 1.0, 0.0, 0.0), circle(&mut v, 1.0, 0.02, 0.2), circle(&mut v, 0.965, 0.03, 2.0)];
    for w in ribs.windows(2) {
        let [a, d] = [w[0], w[1]];
        for q in 0..8 {
            let k = (q + 1) % 8;
            i.extend([a + q, a + k, d + q, a + k, d + k, d + q]);
        }
    }
    let top = circle(&mut v, 0.965, 0.03, 99.0);
    let mid = put(&mut v, [0.0, 0.0, 0.03], [0.0, 0.0, 1.0], [0.04, 0.0, 0.0, 2.0]);
    for q in 0..8 {
        i.extend([mid, top + q, top + (q + 1) % 8]);
    }
    (v, i)
}
/// A shape turned about its own middle: where that is, how far its surface is from it on average, and some of its corners, to set it down on the ground.
#[derive(Clone, Debug, Default)]
pub struct Bentuk {
    pub c: V3,
    pub r: f64,
    pub pts: Vec<V3>,
}
pub fn shape(v: &[f32]) -> Bentuk {
    let (mut lo, mut hi) = ([9.0; 3], [-9.0; 3]);
    let n = v.len() / 10;
    let at = |i: usize, j: usize| v[i * 10 + j] as f64;
    for i in 0..n {
        for j in 0..3 {
            lo[j] = min(lo[j], at(i, j));
            hi[j] = max(hi[j], at(i, j));
        }
    }
    let c = [0, 1, 2].map(|j| (lo[j] + hi[j]) / 2.0);
    let mut r = 0.0;
    let mut pts = vec![];
    let st = (n / 160).max(1);
    for i in 0..n {
        let p = [0, 1, 2].map(|j| at(i, j) - c[j]);
        r += hypot(&p);
        if i % st == 0 {
            pts.push(p);
        }
    }
    Bentuk { c, r: r / n as f64, pts }
}
/// How far the lowest corner is below the middle, turned like that.
pub fn under(s: &Bentuk, q: V4, k: f64) -> f64 {
    -s.pts.iter().fold(0.0, |m, &p| min(m, turn(q, p)[2])) * k
}
/// A shape they are drawn with, whether it sinks onto the ground, and which of those in the list have it.
#[derive(Default)]
pub struct Rupa {
    pub s: Bentuk,
    pub sit: bool,
    pub n: usize,
    pub at: usize,
}
struct Dulu {
    p: V3,
    q: V4,
    n: u64,
    sit: Option<f64>,
}
pub struct Loose {
    pub kinds: Vec<Rupa>,
    pub out: Vec<f32>,
    pub n: usize,
    last: HashMap<u64, Dulu>,
    seen: u64,
}
impl Loose {
    pub fn new(kinds: Vec<Rupa>) -> Loose {
        Loose { kinds, out: vec![0.0; FLOATS * MOST], n: 0, last: HashMap::new(), seen: 0 }
    }
    /// fresh: the picture before this one was of something else.
    pub fn pack(&mut self, all: &mut [Lepas], fresh: bool) -> &[f32] {
        self.seen += 1;
        for k in &mut self.kinds {
            k.n = 0;
        }
        let many = all.len().min(MOST);
        let mut list: Vec<&mut Lepas> = all[..many].iter_mut().collect();
        list.sort_by_key(|x| x.k);
        let mut o = 0;
        for x in list {
            let k = &mut self.kinds[x.k];
            let s = nz(x.scale, x.r / k.s.r);
            let mut p = x.p;
            let was = self.last.get(&x.o);
            let mut sit = was.and_then(|b| b.sit);
            if let Some(lie) = x.lie.filter(|_| k.sit) {
                let want = lie - 0.012 + under(&k.s, x.q, s);
                let t = match sit {
                    _ if fresh => 1.0,
                    None => 0.0,
                    Some(t) => min(1.0, t + 0.12),
                };
                sit = Some(t);
                p = [p[0], p[1], p[2] + (want - p[2]) * t];
            }
            x.at = p;
            let (bp, bq) = was.filter(|b| !fresh && b.n == self.seen - 1).map_or((p, x.q), |b| (b.p, b.q));
            if k.n == 0 {
                k.at = o / FLOATS;
            }
            k.n += 1;
            let (q, c) = (x.q, k.s.c);
            #[rustfmt::skip]
            let row = [
                p[0], p[1], p[2], s, q[0], q[1], q[2], q[3],
                bp[0], bp[1], bp[2], 0.0, bq[0], bq[1], bq[2], bq[3],
                c[0], c[1], c[2], x.c,
            ];
            for (a, v) in self.out[o..].iter_mut().zip(row) {
                *a = v as f32;
            }
            o += FLOATS;
            self.last.insert(x.o, Dulu { p, q: x.q, n: self.seen, sit });
        }
        self.n = o / FLOATS;
        if self.last.len() > 512 {
            let seen = self.seen;
            self.last.retain(|_, b| b.n + 600 > seen);
        }
        &self.out[..o]
    }
}
/// What the ground needs to know: a ball round all of them, then each one. w: its radius, or for a standing cone minus its height.
pub fn shades(list: &[Lepas], cam: V3, f: &mut [f32]) {
    let f = &mut f[..4 + SHADES * 4];
    f.fill(0.0);
    let d = |x: &Lepas| hypot(&[x.at[0] - cam[0], x.at[1] - cam[1]]);
    let mut l: Vec<&Lepas> = list.iter().filter(|x| x.r > 0.09 || x.up).collect();
    l.sort_by(|a, b| crate::larik::urut(d(a) - d(b)));
    l.truncate(SHADES);
    if l.is_empty() {
        return;
    }
    let m = [0, 1, 2].map(|j| l.iter().fold(0.0, |s, x| s + x.at[j]) / l.len() as f64);
    let r = l.iter().fold(0.0, |r, x| max(r, hypot(&sub(x.at, m)) + if x.up { 0.8 } else { x.r * 1.3 }));
    let mut put = |at: usize, v: V3, w: f64| {
        for (a, b) in f[at..at + 4].iter_mut().zip([v[0], v[1], v[2], w]) {
            *a = b as f32;
        }
    };
    put(0, m, r);
    for (i, x) in l.iter().enumerate() {
        put(4 + i * 4, x.at, if x.up { -1.0 } else { x.r });
    }
}
