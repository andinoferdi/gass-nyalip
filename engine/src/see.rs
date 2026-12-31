//! Leaves out of a picture, or of a shadow map, what lies wholly outside it, and picks how finely each thing is drawn by how far it is from the camera. Nothing that could show is ever left out: every thing counts as a ball around its largest shape, wind and lean included.
use crate::math::*;
use crate::mutu::Mutu;

/// As many as can be copied for one picture.
pub const CAP: usize = 96000;
/// Seven words for each of them where they are kept, and one more where they are drawn: how much of it shows.
pub const KATA: usize = 7;
pub const KELUAR: usize = KATA + 1;
/// Versions of one thing, from fine to plain.
pub const VERSI: usize = 5;
/// However little a machine can take, nothing gets plainer nearer than this, in metres: one version needs room to give way to the next, or it is a jump again.
const TERDEKAT: f64 = 7.0;

/// Things that stand together, looked at as one: a ball round all of them, and from where to where they are in the list.
#[derive(Clone, Copy, Debug)]
pub struct Kelompok {
    pub ball: [f32; 4],
    pub a: u32,
    pub b: u32,
}
/// Up to which distance each version is drawn, the last one until the thing is gone. thin: how much sooner than that some of them go already, so that a field gets thinner instead of ending in a line.
#[derive(Clone, Debug, Default)]
pub struct Jarak {
    pub to: Vec<f64>,
    pub thin: f64,
}
/// Who looks at things, and how closely: from where, how many times nearer the lens brings them, and what this machine can take.
#[derive(Clone, Copy)]
pub struct Mata {
    pub c: V3,
    pub lens: f64,
    /// How many pixels one metre fills at a distance of one metre.
    pub px: f64,
    pub mutu: Mutu,
}
/// The versions a thing is seen in from some distance: one, or two while the first gives way to the second. The number says how much of it shows, and below zero that it fills what the other one leaves open.
pub fn versi(j: &Jarak, d: f64, dice: f64, m: &Mutu) -> [Option<(usize, f32)>; 2] {
    versi_jarak(&j.to, j.thin, d, dice, m)
}

/// Traffic can use static thresholds, with no distance vector allocated per frame.
pub fn versi_jarak(to: &[f64], thin: f64, d: f64, dice: f64, m: &Mutu) -> [Option<(usize, f32)>; 2] {
    let last = to.len() - 1;
    for (i, &to) in to.iter().enumerate() {
        // each thing at a distance of its own, or a ring of change would run ahead of the car
        let to = if i == last { to * m.jauh * (1.0 - thin * dice) } else { max(to * m.halus, TERDEKAT) * (0.9 + 0.2 * dice) };
        if d >= to {
            continue;
        }
        let band = max(0.24 * to, min(5.0, 0.7 * to));
        let f = (to - d) / band;
        if f >= 1.0 {
            return [Some((i, 1.0)), None];
        }
        let f = max(f, 1.0 / 512.0) as f32;
        return [Some((i, f)), (i < last).then_some((i + 1, -f))];
    }
    [None, None]
}

/// Whoever draws a run of the index list: how many, from where.
pub type Gambar<'a> = &'a mut dyn FnMut(u32, u32);

pub struct See {
    pub out: Vec<u32>,
    pub n: usize,
    p: [f32; 20],
    /// What goes to each version, before it is copied: which one, and how much of it shows.
    pilihan: [Vec<(u32, f32)>; VERSI],
}
impl Default for See {
    fn default() -> See {
        See { out: vec![0; CAP * KELUAR], n: 0, p: [0.0; 20], pilihan: Default::default() }
    }
}
impl See {
    fn plane(&mut self, i: usize, v: [f64; 4]) {
        for (a, b) in self.p[i * 4..].iter_mut().zip(v) {
            *a = b as f32;
        }
    }
    // ---------- what is looked at: five planes, a point is inside where x*a + y*b + z*c + d is above zero
    pub fn camera(&mut self, c: V3, r: V3, u: V3, f: V3, fx: f64, fy: f64, h: f64) {
        // Leave a border for TAA jitter, swaying foliage and fast camera turns.
        let mut side = |i: usize, a: V3, slope: f64| {
            let k = slope * 1.06 + 2.0 / h;
            let l = 1.0 / hypot(&[1.0, k]);
            let v = [0, 1, 2].map(|j| (a[j] + f[j] * k) * l);
            self.plane(i, [v[0], v[1], v[2], -(v[0] * c[0] + v[1] * c[1] + v[2] * c[2])]);
        };
        side(1, r, 1.0 / fx);
        side(2, r.map(|x| -x), 1.0 / fx);
        side(3, u, 1.0 / fy);
        side(4, u.map(|x| -x), 1.0 / fy);
        self.plane(0, [f[0], f[1], f[2], -(f[0] * c[0] + f[1] * c[1] + f[2] * c[2])]);
    }
    pub fn light(&mut self, m: &[f64; 16]) {
        for (i, (r, s)) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0), (2, -1.0)].into_iter().enumerate() {
            let l = 1.0 / hypot(&[m[r], m[4 + r], m[8 + r]]);
            self.plane(i, [m[r] * s * l, m[4 + r] * s * l, m[8 + r] * s * l, (m[12 + r] * s + 1.0) * l]);
        }
    }
    fn planes(&self) -> [[f64; 4]; 5] {
        std::array::from_fn(|i| std::array::from_fn(|j| self.p[i * 4 + j] as f64))
    }
    pub fn ball(&self, x: f64, y: f64, z: f64, r: f64) -> bool {
        self.p.chunks_exact(4).all(|p| !(p[0] as f64 * x + p[1] as f64 * y + p[2] as f64 * z + (p[3] as f64) < -r))
    }
    fn round(&self, b: &[f32], i: usize) -> bool {
        self.ball(b[i * 4] as f64, b[i * 4 + 1] as f64, b[i * 4 + 2] as f64, b[i * 4 + 3] as f64)
    }
    // ---------- things that stand in many places
    /// Copies those that can be seen, sorted by version: from where in .out each version begins, and how many it has. from: whose picture it is. Without it all are drawn whole in the only version asked for, as a shadow map wants them. most: how much of anything shows.
    pub fn pilih(
        &mut self,
        raw: &[u32],
        b: &[f32],
        l: &[Kelompok],
        j: &Jarak,
        from: Option<&Mata>,
        most: f32,
        hidden: &dyn Fn([f64; 4]) -> bool,
    ) -> [(usize, usize); VERSI] {
        let planes = self.planes();
        let out = |x: f64, y: f64, z: f64, r: f64| planes.iter().any(|p| p[0] * x + p[1] * y + p[2] * z + p[3] < -r);
        let whole = |x: f64, y: f64, z: f64, r: f64| planes.iter().all(|p| p[0] * x + p[1] * y + p[2] * z + p[3] > r);
        let reach = j.to.last().copied().unwrap_or(0.0) * from.map_or(1.0, |m| m.mutu.jauh);
        // what covers the ground by the thousand stands less close where the machine is slow
        let rapat = from.filter(|_| j.thin > 0.4).map_or(1.0, |m| m.mutu.rapat);
        for l in &mut self.pilihan {
            l.clear();
        }
        for k in l {
            let [x, y, z, r] = k.ball.map(|v| v as f64);
            if out(x, y, z, r) {
                continue;
            }
            let near = from.map(|m| max(0.0, hypot(&[x - m.c[0], y - m.c[1], z - m.c[2]]) - r) / m.lens);
            if near.is_some_and(|d| d > reach) || hidden([x, y, z, r]) {
                continue;
            }
            let all = whole(x, y, z, r);
            for i in k.a..k.b {
                let q = i as usize;
                let [x, y, z, r] = std::array::from_fn(|a| b[q * 4 + a] as f64);
                if !all && out(x, y, z, r) {
                    continue;
                }
                let Some(m) = from else {
                    self.pilihan[0].push((i, most));
                    continue;
                };
                let d = max(0.0, hypot(&[x - m.c[0], y - m.c[1], z - m.c[2]]) - 0.5 * r) / m.lens;
                let dice = ((raw[q * KATA + 4] >> 8) & 255) as f64 / 255.0;
                if dice > rapat {
                    continue;
                }
                for (v, f) in versi(j, d, dice / rapat, &m.mutu).into_iter().flatten() {
                    self.pilihan[v].push((i, if f > 0.0 { f * most } else { f }));
                }
            }
        }
        let mut o = [(0, 0); VERSI];
        for (o, l) in o.iter_mut().zip(&self.pilihan) {
            let n = l.len().min(CAP - self.n);
            *o = (self.n, n);
            for &(i, f) in &l[..n] {
                let to = &mut self.out[self.n * KELUAR..][..KELUAR];
                to[..KATA].copy_from_slice(&raw[i as usize * KATA..][..KATA]);
                to[KATA] = f.to_bits();
                self.n += 1;
            }
        }
        o
    }
    /// One single thing, shown as far as f says. Where in .out it lies.
    pub fn satu(&mut self, raw: &[u32], f: f32) -> usize {
        let at = self.n.min(CAP - 1);
        self.out[at * KELUAR..][..KATA].copy_from_slice(&raw[..KATA]);
        self.out[at * KELUAR + KATA] = f.to_bits();
        self.n = at + 1;
        at
    }
    /// The stretches of the list with something in view.
    pub fn runs(&self, b: &[f32], n: usize, draw: Gambar) {
        const C: usize = 32;
        let mut a: Option<usize> = None;
        let mut end = 0;
        for q in (0..n).step_by(C) {
            let e = n.min(q + C);
            if !(q..e).any(|i| self.round(b, i)) {
                continue;
            }
            match a {
                None => a = Some(q),
                Some(from) if q - end > C => {
                    draw(from as u32, end as u32);
                    a = Some(q);
                }
                _ => {}
            }
            end = e;
        }
        if let Some(a) = a {
            draw(a as u32, end as u32);
        }
    }
}
/// f: seven numbers for each, x y z size, then turn, lean and light. shapes: the points of its versions, from near to far, ten numbers each. grass: whether it is, for things that bend at all.
pub fn balls<'a>(raw: &[u32], shapes: impl IntoIterator<Item = &'a [f32]>, grass: Option<bool>) -> Vec<f32> {
    let (mut r, mut lo, mut hi) = (0.0, 0.0, 0.0);
    for v in shapes {
        for v in v.chunks_exact(10) {
            r = max(r, hypot(&[v[0] as f64, v[1] as f64, 0.0]));
            lo = min(lo, v[2] as f64);
            hi = max(hi, v[2] as f64);
        }
    }
    let g = grass == Some(true);
    let w = if g { 1.36 } else { 1.0 };
    let mut o = Vec::with_capacity(raw.len() / KATA * 4);
    for f in raw.chunks_exact(KATA) {
        let [x, y, z, s] = [0, 1, 2, 3].map(|i| f32::from_bits(f[i]) as f64);
        let lean = (f[4] >> 24) as f64;
        let t = hi * s * w;
        let l = lo * s * w;
        let k = max(t, 0.0);
        let lean = (lean / 255.0 - 0.50196).abs() * k * (0.6 + 0.05 * k) * 0.95;
        let q = r * s * if g { 1.32 } else { 1.0 }
            + lean
            + k * 0.02
            + if g { k * (0.8 + 0.2 * k) + 0.05 } else { 0.02 }
            + if grass == Some(false) { s * 0.2 } else { 0.0 };
        o.extend([x as f32, y as f32, (z + (t + l) / 2.0) as f32, hypot(&[q, (t - l) / 2.0]) as f32]);
    }
    o
}
/// Bunches of things that stand next to each other in the list, each with its ball. ends: where each bunch ends.
pub fn kelompok(b: &[f32], ends: impl IntoIterator<Item = usize>) -> Vec<Kelompok> {
    let (mut a, mut o) = (0, vec![]);
    for e in ends {
        if e <= a {
            continue;
        }
        let mut k = Kotak::new();
        for q in b[a * 4..e * 4].chunks_exact(4) {
            k.add(&[q[0] - q[3], q[1] - q[3], q[2] - q[3]]);
            k.add(&[q[0] + q[3], q[1] + q[3], q[2] + q[3]]);
        }
        o.push(Kelompok { ball: k.ball(1.0001), a: a as u32, b: e as u32 });
        a = e;
    }
    o
}
/// Far things, too many to go through one by one and too small to be worth copying: put in order by compass direction as seen from the middle of the course (Run::middle), so that those in view lie side by side in the list.
pub fn round_about(raw: &[u32], [x0, y0]: [f64; 2]) -> Vec<u32> {
    let mut l: Vec<(f64, &[u32])> =
        raw.chunks_exact(KATA).map(|f| (atan2(f32::from_bits(f[1]) as f64 - y0, f32::from_bits(f[0]) as f64 - x0), f)).collect();
    l.sort_by(|a, b| crate::larik::urut(a.0 - b.0));
    l.into_iter().flat_map(|(_, f)| f.iter().copied()).collect()
}
/// A box while it grows, and the ball around it.
struct Kotak([f64; 3], [f64; 3]);
impl Kotak {
    const fn new() -> Kotak {
        Kotak([1e9; 3], [-1e9; 3])
    }
    fn add(&mut self, v: &[f32]) {
        for a in 0..3 {
            let v = v[a] as f64;
            if v < self.0[a] {
                self.0[a] = v;
            }
            if v > self.1[a] {
                self.1[a] = v;
            }
        }
    }
    fn ball(&self, k: f64) -> [f32; 4] {
        let Kotak(lo, hi) = self;
        let r = hypot(&[hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]) / 2.0;
        [
            ((lo[0] + hi[0]) / 2.0) as f32,
            ((lo[1] + hi[1]) / 2.0) as f32,
            ((lo[2] + hi[2]) / 2.0) as f32,
            (if k == 1.0 { r } else { r * k } + 0.05) as f32,
        ]
    }
}
/// Joins runs of an index list that touch, so that as few as possible are drawn.
struct Sambung {
    a: usize,
    b: usize,
    n: usize,
}
impl Sambung {
    fn add(&mut self, x: usize, y: usize, draw: Gambar) {
        if x == self.b {
            self.b = y;
            return;
        }
        self.end(draw);
        self.a = x;
        self.b = y;
    }
    fn end(&mut self, draw: Gambar) {
        if self.b > self.a {
            draw((self.b - self.a) as u32, self.a as u32);
            self.n += self.b - self.a;
        }
    }
}
// ---------- ground laid out in rows and columns: the same triangles, sorted into blocks of ROW rows and COL columns, each with a ball around it
pub const ROW: usize = 8;
const COL: f64 = 14.0;
pub struct Sheet {
    pub rows: usize,
    pub index: Vec<u32>,
    wide: usize,
    w: Vec<usize>,
    off: Vec<usize>,
    step: usize,
    b: Vec<f32>,
}
impl Sheet {
    /// v: the corners, twelve numbers each. The distant strip reuses the same vertices with a stride, including every vertex on its join with the detailed strip. Keeps the final partial row as well.
    pub fn new(rows: usize, cols: usize, flip: bool, v: &[f32], stride: usize) -> Sheet {
        let row = |j: usize| (j * stride).min(rows - 1) * cols;
        let rows = (rows - 1).div_ceil(stride);
        let nc = cols - 1;
        let nb = rows.div_ceil(ROW);
        let wide = max(1.0, round(nc as f64 / COL)) as usize;
        let ed: Vec<usize> = (0..=wide).map(|i| round((nc * i) as f64 / wide as f64) as usize).collect();
        let mut index = Vec::with_capacity(rows * nc * 6);
        let mut b = Vec::with_capacity(nb * wide * 4);
        for q in 0..nb {
            let r0 = q * ROW;
            let r1 = rows.min(r0 + ROW);
            for c in 0..wide {
                let mut k = Kotak::new();
                for j in r0..=r1 {
                    for i in ed[c]..=ed[c + 1] {
                        k.add(&v[(row(j) + i) * 12..]);
                    }
                }
                for j in r0..r1 {
                    for i in ed[c]..ed[c + 1] {
                        let a = (row(j) + i) as u32;
                        let b = a + 1;
                        let e = (row(j + 1) + i) as u32;
                        let d = e + 1;
                        index.extend(if flip { [a, d, b, a, e, d] } else { [a, b, d, a, d, e] });
                    }
                }
                b.extend(k.ball(1.0));
            }
        }
        Sheet {
            rows,
            index,
            wide,
            w: ed.windows(2).map(|w| (w[1] - w[0]) * 6).collect(),
            off: ed[..wide].iter().map(|x| x * 6).collect(),
            step: nc * 6,
            b,
        }
    }
    /// How far a point is from the nearest part of a row of blocks.
    pub fn dekat(&self, q: usize, c: V3) -> f64 {
        let l = &self.b[q * self.wide * 4..(q + 1) * self.wide * 4];
        l.chunks_exact(4).map(|b| max(0.0, hypot(&[0, 1, 2].map(|i| b[i] as f64 - c[i])) - b[3] as f64)).fold(f64::INFINITY, min)
    }
    /// The rows from r0 up to r1, as runs of the index list. How many triangles that was.
    pub fn draw(&self, see: impl Fn(f64, f64, f64, f64) -> bool, r0: usize, r1: usize, draw: Gambar) -> usize {
        let r1 = r1.min(self.rows);
        if r0 >= r1 {
            return 0;
        }
        let mut t = Sambung { a: 0, b: 0, n: 0 };
        let mut q = r0 / ROW;
        while q * ROW < r1 {
            let s = q * ROW;
            let h = self.rows.min(s + ROW) - s;
            let f = r0.saturating_sub(s);
            let e = h.min(r1 - s);
            for c in 0..self.wide {
                let b = &self.b[(q * self.wide + c) * 4..];
                if !see(b[0] as f64, b[1] as f64, b[2] as f64, b[3] as f64) {
                    continue;
                }
                let at = s * self.step + self.off[c] * h;
                t.add(at + f * self.w[c], at + e * self.w[c], draw);
            }
            q += 1;
        }
        t.end(draw);
        t.n / 3
    }
}
// ---------- a loose heap of triangles, the far hills: sorted by place into bunches
const BUNCH: usize = 1536;
pub struct Heap {
    pub index: Vec<u32>,
    n: usize,
    b: Vec<f32>,
}
impl Heap {
    pub fn new(i: &[u32], v: &[f32], st: usize, [mx, my]: [f64; 2]) -> Heap {
        let _n = i.len() / 3;
        // near ground has small triangles and far ground large ones, so places are counted on a scale that shrinks with distance
        let m = |x: f64| asinh((x - mx) / 150.0);
        let w = |y: f64| asinh((y - my) / 150.0);
        let (mut x0, mut x1, mut y0, mut y1) = (1e9, -1e9, 1e9, -1e9);
        let place: Vec<[f32; 2]> = i
            .chunks_exact(3)
            .map(|t| {
                let [a, b, c] = [t[0] as usize * st, t[1] as usize * st, t[2] as usize * st];
                let mid = |j: usize| ((v[a + j] as f64 + v[b + j] as f64 + v[c + j] as f64) / 3.0) as f32;
                let x = m(mid(0) as f64);
                let y = w(mid(1) as f64);
                x0 = min(x0, x);
                x1 = max(x1, x);
                y0 = min(y0, y);
                y1 = max(y1, y);
                [x as f32, y as f32]
            })
            .collect();
        let part = |x: u32| {
            let x = (x | (x << 8)) & 0xff00ff;
            let x = (x | (x << 4)) & 0xf0f0f0f;
            let x = (x | (x << 2)) & 0x33333333;
            (x | (x << 1)) & 0x55555555
        };
        let mut key: Vec<u64> = place
            .iter()
            .enumerate()
            .map(|(t, c)| {
                let x = 1023.min((((c[0] as f64 - x0) / (x1 - x0)) * 1024.0) as i32) as u32;
                let y = 1023.min((((c[1] as f64 - y0) / (y1 - y0)) * 1024.0) as i32) as u32;
                (part(x) | (part(y) << 1)) as u64 * 1048576 + t as u64
            })
            .collect();
        key.sort_unstable();
        let index: Vec<u32> = key.iter().flat_map(|k| i[(k % 1048576) as usize * 3..][..3].iter().copied()).collect();
        let b = index
            .chunks(BUNCH)
            .flat_map(|l| {
                let mut k = Kotak::new();
                for &i in l {
                    k.add(&v[i as usize * st..]);
                }
                k.ball(1.0001)
            })
            .collect();
        Heap { n: index.len(), index, b }
    }
    pub fn draw(&self, see: impl Fn(f64, f64, f64, f64) -> bool, draw: Gambar) -> usize {
        let mut t = Sambung { a: 0, b: 0, n: 0 };
        for q in 0..self.b.len() / 4 {
            let b = [0, 1, 2, 3].map(|i| self.b[q * 4 + i] as f64);
            if see(b[0], b[1], b[2], b[3]) {
                t.add(q * BUNCH, self.n.min((q + 1) * BUNCH), draw);
            }
        }
        t.end(draw);
        t.n / 3
    }
}
