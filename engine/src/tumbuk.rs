//! Cars that touch, seen from above: boxes that push each other away with their weight, turn when they are struck off their middle, and scrape along each other. Places are [right, ahead], turning is clockwise.
use crate::math::*;

/// A box on the road. im, ii: one over its mass and one over what resists turning; both 0 for what does not give way.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kotak {
    pub p: V2,
    pub h: f64,
    pub v: V2,
    pub r: f64,
    /// Half its width and length.
    pub half: V2,
    pub im: f64,
    pub ii: f64,
}
/// A touch: from the second to the first, how deep, where.
#[derive(Clone, Copy, Debug)]
pub struct Kena {
    pub n: V2,
    pub dalam: f64,
    pub di: V2,
}
/// What a touch did: how much the speed of the first and of the second changed, where, and which way.
#[derive(Clone, Copy, Debug)]
pub struct Hasil {
    pub dv: V2,
    pub di: V2,
    pub n: V2,
}
fn titik(a: V2, b: V2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
impl Kotak {
    pub fn baru(p: V2, h: f64, v: V2, r: f64, half: V2, massa: f64) -> Kotak {
        // as a box that is heavier toward its middle
        let i = massa * (sq(half[0]) + sq(half[1])) * 0.3;
        Kotak { p, h, v, r, half, im: 1.0 / massa, ii: 1.0 / i }
    }
    /// Its own right and ahead.
    fn sumbu(&self) -> [V2; 2] {
        let (s, c) = (sin(self.h), cos(self.h));
        [[c, -s], [s, c]]
    }
    fn sudut(&self) -> [V2; 4] {
        let [r, f] = self.sumbu();
        let [w, l] = self.half;
        [[-w, -l], [w, -l], [w, l], [-w, l]].map(|[x, y]| [self.p[0] + r[0] * x + f[0] * y, self.p[1] + r[1] * x + f[1] * y])
    }
    fn memuat(&self, q: V2) -> bool {
        let [r, f] = self.sumbu();
        let d = [q[0] - self.p[0], q[1] - self.p[1]];
        titik(d, r).abs() <= self.half[0] + 1e-9 && titik(d, f).abs() <= self.half[1] + 1e-9
    }
    /// A place of the world as the box sees it.
    pub fn dalam(&self, q: V2) -> V2 {
        let [r, f] = self.sumbu();
        let d = [q[0] - self.p[0], q[1] - self.p[1]];
        [titik(d, r), titik(d, f)]
    }
    /// How fast the place c away from its middle moves. Clockwise: what lies ahead goes right, what lies right goes back.
    fn di(&self, c: V2) -> V2 {
        [self.v[0] + self.r * c[1], self.v[1] - self.r * c[0]]
    }
    fn dorong(&mut self, c: V2, j: V2) {
        self.v[0] += j[0] * self.im;
        self.v[1] += j[1] * self.im;
        self.r += (c[1] * j[0] - c[0] * j[1]) * self.ii;
    }
    fn beri(&self, c: V2, n: V2) -> f64 {
        self.im + sq(c[1] * n[0] - c[0] * n[1]) * self.ii
    }
}
/// Whether two boxes touch.
pub fn sentuh(a: &Kotak, b: &Kotak) -> Option<Kena> {
    let far = hypot(&a.half) + hypot(&b.half);
    if sq(a.p[0] - b.p[0]) + sq(a.p[1] - b.p[1]) > far * far {
        return None;
    }
    let (sa, sb) = (a.sudut(), b.sudut());
    let d = [a.p[0] - b.p[0], a.p[1] - b.p[1]];
    let mut best: Option<(f64, V2)> = None;
    for n in a.sumbu().into_iter().chain(b.sumbu()) {
        let span = |l: &[V2; 4]| l.iter().fold((f64::MAX, f64::MIN), |(lo, hi), &q| (min(lo, titik(q, n)), max(hi, titik(q, n))));
        let ((a0, a1), (b0, b1)) = (span(&sa), span(&sb));
        let deep = min(a1 - b0, b1 - a0);
        if deep <= 0.0 {
            return None;
        }
        if best.is_none_or(|(d, _)| deep < d) {
            best = Some((deep, if titik(d, n) < 0.0 { [-n[0], -n[1]] } else { n }));
        }
    }
    let (dalam, n) = best?;
    // where: the middle of all corners that lie in the other one
    let (mut di, mut k) = ([0.0; 2], 0.0);
    for q in sa.into_iter().filter(|q| b.memuat(*q)).chain(sb.into_iter().filter(|q| a.memuat(*q))) {
        di = [di[0] + q[0], di[1] + q[1]];
        k += 1.0;
    }
    let di = if k > 0.0 { [di[0] / k, di[1] / k] } else { [(a.p[0] + b.p[0]) / 2.0, (a.p[1] + b.p[1]) / 2.0] };
    Some(Kena { n, dalam, di })
}
/// Pushes both apart. e: how much they spring back, mu: how much they scrape.
pub fn pukul(a: &mut Kotak, b: &mut Kotak, q: &Kena, e: f64, mu: f64) -> Option<Hasil> {
    let ca = [q.di[0] - a.p[0], q.di[1] - a.p[1]];
    let cb = [q.di[0] - b.p[0], q.di[1] - b.p[1]];
    // out of each other first, who is lighter goes further
    let k = q.dalam * 0.8 / max(a.im + b.im, 1e-9);
    for i in 0..2 {
        a.p[i] += q.n[i] * k * a.im;
        b.p[i] -= q.n[i] * k * b.im;
    }
    let (va, vb) = (a.di(ca), b.di(cb));
    let v = [va[0] - vb[0], va[1] - vb[1]];
    let vn = titik(v, q.n);
    if vn >= 0.0 {
        return None;
    }
    let j = -(1.0 + if vn < -1.5 { e } else { 0.0 }) * vn / (a.beri(ca, q.n) + b.beri(cb, q.n));
    let t = [-q.n[1], q.n[0]];
    let f = clamp(-titik(v, t) / (a.beri(ca, t) + b.beri(cb, t)), -mu * j, mu * j);
    let j2 = [q.n[0] * j + t[0] * f, q.n[1] * j + t[1] * f];
    a.dorong(ca, j2);
    b.dorong(cb, [-j2[0], -j2[1]]);
    let l = hypot(&j2);
    Some(Hasil { dv: [l * a.im, l * b.im], di: q.di, n: q.n })
}
/// The same against a trunk or a pole that stands fast.
pub fn tiang(a: &mut Kotak, c: V2, r: f64, e: f64, mu: f64) -> Option<Hasil> {
    let q = a.dalam(c);
    let near = [clamp(q[0], -a.half[0], a.half[0]), clamp(q[1], -a.half[1], a.half[1])];
    let d = [near[0] - q[0], near[1] - q[1]];
    let l = hypot(&d);
    if l >= r {
        return None;
    }
    let (n, deep) = if l > 1e-6 {
        ([d[0] / l, d[1] / l], r - l)
    } else {
        let (x, y) = (a.half[0] - q[0].abs(), a.half[1] - q[1].abs());
        if x < y { ([-nz(sign(q[0]), 1.0), 0.0], x + r) } else { ([0.0, -nz(sign(q[1]), 1.0)], y + r) }
    };
    let [rx, fw] = a.sumbu();
    let out = |p: V2| [rx[0] * p[0] + fw[0] * p[1], rx[1] * p[0] + fw[1] * p[1]];
    let (n, at) = (out(n), out(near));
    let kena = Kena { n, dalam: deep, di: [a.p[0] + at[0], a.p[1] + at[1]] };
    pukul(a, &mut Kotak { p: c, ..Kotak::default() }, &kena, e, mu)
}
/// Against a rail or a bank that runs along the road on that side (1 right, -1 left), batas metres from its middle.
pub fn pagar(a: &mut Kotak, sisi: f64, batas: f64, e: f64, mu: f64) -> Option<Hasil> {
    let mut most = 0.0;
    let (mut di, mut k) = ([0.0; 2], 0.0);
    for q in a.sudut() {
        let d = q[0] * sisi - batas;
        if d > 0.0 {
            most = max(most, d);
            di = [di[0] + q[0] * d, di[1] + q[1] * d];
            k += d;
        }
    }
    if k <= 0.0 {
        return None;
    }
    let kena = Kena { n: [-sisi, 0.0], dalam: most, di: [di[0] / k, di[1] / k] };
    pukul(a, &mut Kotak::default(), &kena, e, mu)
}
