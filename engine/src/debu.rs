//! What is thrown up: by the wheels, by cars, by stones where they strike, and by a car that tumbles.
use crate::chassis::xp;
use crate::fx::{BATU, DEBU, Fx, KACA, RUMPUT, SERPIH, TANAH};
use crate::game::{Lawan, Ride, View};
use crate::math::*;
use crate::rocks::Ketuk;
use crate::rusak::Pecah;
use crate::tumble::Benturan;
use crate::world::Path;

fn r(a: f64, b: f64) -> f64 {
    a + (b - a) * random()
}
/// The points of a tumbling car that leave marks on the asphalt: the ends of the bumpers and the roof, the bonnet, the front tyres.
const GORES: [usize; 8] = [4, 5, 14, 15, 6, 7, 0, 1];

#[derive(Default)]
pub struct Debu {
    pub fx: Fx,
    /// How fast the dust in front of the camera seems to move.
    pub cam_v: V3,
    wake: f64,
    uap: f64,
}
impl Debu {
    /// What stones throw up where they strike: earth on the slope, a pale puff and splinters on the road.
    fn knock(&mut self, q: &Ketuk) {
        let dust = &mut self.fx;
        let (v, k) = (q.v, q.k);
        let w = min(1.3, 0.55 + q.r * 1.6);
        let at = |e: f64, z: f64| [q.x[0] + r(-e, e), q.x[1] + r(-e, e), q.x[2] + r(0.0, z)];
        let out = |a: f64, b: f64, c: f64, up: f64| [v[0] * r(a, b) + r(-c, c), v[1] * r(a, b) + r(-c, c), max(0.0, v[2]) * r(a, b) + up];
        let times = |n: f64| 0..n.ceil() as i32;
        if q.road {
            for _ in times(4.0 * k) {
                dust.puff(
                    at(0.2, 0.08),
                    out(0.05, 0.5, 0.9, r(0.1, 0.8) * k),
                    r(0.1, 0.26) * w,
                    r(0.7, 1.6),
                    r(0.05, 0.13) * min(1.0, k + 0.3),
                    0.0,
                    r(0.4, 1.1),
                    TANAH,
                );
            }
            for _ in times(7.0 * k) {
                dust.puff(at(0.1, 0.04), out(0.3, 1.1, 1.6, r(0.6, 2.8) * k.sqrt()), r(0.006, 0.022), r(0.5, 1.2), 1.0, 0.0, 0.0, BATU);
            }
            return;
        }
        // the heavy ones raise earth that hangs over the slope for seconds, so that the fall shows from far up the road
        if dust.banyak() < 480 && (q.first || (q.r > 0.15 && (!q.roll || random() < 0.35))) {
            for _ in times(if q.first { 3.0 } else { 3.0 * min(1.0, k) }) {
                dust.puff(at(0.45, 0.35), out(0.05, 0.45, 0.9, r(0.3, 1.3)), r(0.3, 0.62), r(2.2, 4.2), r(0.26, 0.55), 0.0, r(0.9, 1.7), TANAH);
            }
        }
        for _ in times((if q.roll { 1.4 } else { 6.0 }) * min(1.0, k)) {
            dust.puff(
                at(0.25, 0.12),
                out(0.1, 0.75, 0.8, r(0.2, 1.2) * k),
                r(0.12, 0.34) * w,
                r(0.8, 2.2),
                r(0.08, 0.22) * min(1.1, k + 0.25),
                0.0,
                r(0.6, 1.5),
                TANAH,
            );
        }
        if !q.roll || random() < 0.3 {
            for _ in times(5.0 * k) {
                dust.puff(at(0.15, 0.05), out(0.3, 1.1, 1.4, r(0.6, 3.0) * k.sqrt()), r(0.007, 0.028), r(0.5, 1.3), 1.0, 0.0, 0.0, BATU);
            }
        }
    }
    /// The other rider's wheels in the dirt at the road's edge, when he has run wide: earth that hangs behind him, and grit that flies on ahead.
    fn grit(&mut self, path: &Path, q: &Lawan, spots: &[V3; 6], dt: f64) {
        let m = &q.r.m;
        let h = path.at(q.s);
        let v = [sin(h.h) * q.v, cos(h.h) * q.v, -h.g * q.v];
        let at = || {
            let w = spots[r(0.0, 4.0).floor() as usize];
            [0, 1, 2].map(|i| m[i] * w[0] + m[4 + i] * w[1] + m[8 + i] * w[2] + m[12 + i] + if i < 2 { r(-0.08, 0.08) } else { r(-0.02, 0.04) })
        };
        let go = |a: f64, b: f64, c: f64, up: f64| [v[0] * r(a, b) + r(-c, c), v[1] * r(a, b) + r(-c, c), up];
        let times = |n: f64| 0..n.floor() as i32 + (random() < n % 1.0) as i32;
        for _ in times(70.0 * q.grit * dt) {
            self.fx.puff(at(), go(0.06, 0.55, 0.6, r(0.15, 1.1)), r(0.09, 0.24), r(0.9, 2.1), r(0.1, 0.24), 0.0, r(0.7, 1.6), TANAH);
        }
        for _ in times(60.0 * q.grit * dt) {
            self.fx.puff(at(), go(0.4, 1.05, 1.3, r(0.5, 2.6)), r(0.004, 0.014), r(0.4, 1.0), 1.0, 0.0, 0.0, BATU);
        }
    }
    /// Cars drag the dust of the road along behind them, low and wide, and now and then a dry stalk. h points the way they drive.
    fn wake(&mut self, cur: &View, near: V3, dt: f64) {
        for q in &cur.cars {
            if !(q.v > 6.0) {
                continue;
            }
            let f = [sin(q.h), cos(q.h)];
            let k = min(1.0, q.v / 20.0);
            if hypot(&[q.p[0] - near[0], q.p[1] - near[1]]) > 95.0 {
                continue;
            }
            let at = |x: f64, y: f64, z: f64| [q.p[0] + f[1] * x + f[0] * y, q.p[1] - f[0] * x + f[1] * y, q.p[2] - q.g * y + z];
            let go = |a: f64, s: f64, up: f64| [f[0] * q.v * a + f[1] * s, f[1] * q.v * a - f[0] * s, -q.g * q.v * a + up];
            self.wake += dt * (26.0 * k);
            while self.wake > 1.0 {
                self.wake -= 1.0;
                let x = r(-0.95, 0.95);
                if random() < 0.1 {
                    self.fx.puff(
                        at(x * 1.5, -2.2, 0.06),
                        go(r(0.25, 0.6), r(-1.6, 1.6), r(0.6, 2.2)),
                        r(0.01, 0.024),
                        r(0.7, 1.6),
                        1.0,
                        0.0,
                        0.0,
                        RUMPUT,
                    );
                } else {
                    self.fx.puff(
                        at(x, r(-2.6, -2.1), r(0.05, 0.2)),
                        go(r(0.18, 0.52), x * r(0.3, 1.3), r(0.05, 0.45)),
                        r(0.12, 0.28),
                        r(1.1, 2.4),
                        r(0.03, 0.08) * k,
                        0.0,
                        r(0.45, 0.95),
                        SERPIH,
                    );
                }
            }
        }
    }
    /// A side window bursts: a sheet of crumbs that keeps the shape of the pane for a moment and then rains down.
    fn kaca(&mut self, q: &Pecah) {
        for _ in 0..(90.0 * q.besar) as i32 {
            let e = q.besar;
            let x = [q.x[0] + r(-e, e) * 0.7, q.x[1] + r(-e, e) * 0.7, q.x[2] + r(-0.2, 0.2)];
            let v = [q.v[0] * r(0.8, 1.05) + r(-1.6, 1.6), q.v[1] * r(0.8, 1.05) + r(-1.6, 1.6), q.v[2] + r(-0.4, 2.0)];
            self.fx.puff(x, v, r(0.004, 0.010), r(0.7, 1.6), 1.0, 0.0, 0.0, KACA);
        }
    }
    /// What a damaged car lets go of: windows that burst, and steam once its nose is pushed into the radiator.
    fn bangkai(&mut self, g: &mut Ride, dt: f64) {
        let l = g.half[1];
        let (rusak, m, v) = match g.fall.as_mut().and_then(|f| f.sim.as_mut()) {
            Some(s) => {
                let q = (s.matrix(), s.v);
                (&mut s.rusak, q.0, q.1)
            }
            None if g.rusak.ada => {
                let r = g.root();
                (&mut g.rusak, r.m, mul(r.f, g.v))
            }
            None => return,
        };
        for q in std::mem::take(&mut rusak.pecah) {
            self.kaca(&q);
        }
        let hidung = -rusak.geser([0.0, l, 0.6]).0[1];
        let banyak = sst(0.16, 0.5, hidung);
        self.uap += dt * 26.0 * banyak;
        while self.uap > 1.0 {
            self.uap -= 1.0;
            let q = xp(&m, [r(-0.35, 0.35), l - 0.35 - hidung, 0.85]);
            let up = [m[8], m[9], m[10]];
            let k = r(0.3, 1.0);
            let w = [v[0] * 0.5 + up[0] * k + r(-0.25, 0.25), v[1] * 0.5 + up[1] * k + r(-0.25, 0.25), v[2] * 0.5 + 0.4 + up[2].abs() * k];
            self.fx.puff(q, w, r(0.05, 0.11), r(1.2, 2.6), r(0.05, 0.13) * (0.4 + 0.6 * banyak), 0.0, r(0.35, 0.8), DEBU);
        }
    }
    /// A blow the tumbling car takes. m: more of everything once it goes over.
    fn blow(&mut self, q: &Benturan, m: f64) {
        let dust = &mut self.fx;
        let v = q.v;
        let k = q.k * m * min(1.0, 0.15 + hypot(&v) / 10.0);
        let out = |a: f64, b: f64, c: f64, up: f64| [v[0] * r(a, b) + r(-c, c), v[1] * r(a, b) + r(-c, c), v[2] * r(a, b) + up];
        let at = |e: f64, z: f64| [q.x[0] + r(-e, e), q.x[1] + r(-e, e), q.x[2] + r(-0.03, z)];
        let times = |n: f64| 0..n.ceil() as i32;
        // a hard blow: dust leaps out along the ground all round
        if q.k > 0.4 && dust.ring > 0.0 {
            dust.ring -= 1.0;
            let a0 = r(0.0, 6.28);
            let n = 5 + (4.0 * k).ceil() as i32;
            for i in 0..n {
                let a = a0 + (i as f64 * 6.283) / n as f64 + r(-0.3, 0.3);
                let w = r(0.9, 2.6) * (0.5 + k * 0.6);
                let x = at(0.08, 0.02);
                dust.puff(
                    x,
                    [v[0] * r(0.1, 0.42) + cos(a) * w, v[1] * r(0.1, 0.42) + sin(a) * w, v[2] * 0.2 + r(0.25, 1.15) * k],
                    r(0.07, 0.17),
                    r(0.55, 1.25),
                    r(0.13, 0.27) * min(1.1, k + 0.3),
                    0.0,
                    r(1.1, 2.4),
                    if q.soft { TANAH } else { SERPIH },
                );
            }
        }
        if !q.soft {
            for _ in 0..((7.0 * k).ceil() as i32).min(dust.room as i32) {
                dust.room -= 1.0;
                let b = r(0.0, 0.06);
                let x = at(0.24, 0.03);
                dust.puff(
                    [x[0] - v[0] * b, x[1] - v[1] * b, x[2] - v[2] * b],
                    out(0.05, 0.66, 1.5, r(0.05, 0.55) * k),
                    r(0.07, 0.2),
                    r(0.6, 1.6),
                    r(0.06, 0.15) * min(1.1, k + 0.25),
                    0.0,
                    r(0.7, 1.7),
                    SERPIH,
                );
            }
            if q.k > 0.3 {
                for _ in times(8.0 * k) {
                    dust.puff(at(0.1, 0.02), out(0.4, 1.05, 1.2, r(0.4, 2.6) * k.sqrt()), r(0.0016, 0.0045), r(0.3, 0.8), 1.0, 1.0, 0.0, DEBU);
                }
            }
            return;
        }
        // dry earth: a cloud that hangs behind, clods and small stones that fly on ahead, torn grass that flutters down
        for _ in times(8.0 * k) {
            dust.puff(
                at(0.22, 0.06),
                out(0.1, 0.75, 0.7, r(0.1, 1.0) * k),
                r(0.08, 0.24),
                r(0.6, 1.6),
                r(0.07, 0.2) * min(1.2, k + 0.15),
                0.0,
                r(0.5, 1.35),
                TANAH,
            );
        }
        if q.k > 0.3 {
            for _ in times(9.0 * k * k) {
                dust.puff(
                    at(0.12, 0.05),
                    out(0.35, 1.05, 1.7, r(0.8, 4.4) * k.sqrt()),
                    r(0.004, 0.015) * r(0.6, 1.3),
                    r(0.5, 1.1),
                    1.0,
                    0.0,
                    0.0,
                    BATU,
                );
            }
            for _ in times(7.0 * k) {
                dust.puff(at(0.16, 0.1), out(0.2, 0.9, 1.3, r(0.9, 3.6) * k.sqrt()), r(0.01, 0.03), r(0.6, 1.4), 1.0, 0.0, 0.0, RUMPUT);
            }
        }
    }
    /// Everything of one picture. spots: where the wheels are, measured from the car. mate: whether the other rider is drawn.
    pub fn smoke(&mut self, g: &mut Ride, cur: &View, spots: &[V3; 6], mate: bool, dt: f64) {
        for o in cur.mate.iter().chain(&cur.third).filter(|o| mate && o.grit > 0.0) {
            self.grit(&g.path, o, spots, dt);
        }
        let m = &cur.r.m;
        let w = spots.map(|p| [0, 1, 2].map(|i| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i]));
        let t = g.path.at(cur.r.s);
        let v = [sin(t.h) * cur.v, cos(t.h) * cur.v, -t.g * cur.v];
        self.cam_v = v;
        self.fx.step(dt, &w, v, if g.fall.is_some() { 0.0 } else { cur.depth }, if cur.depth > 0.05 { nz(cur.side, 1.0) } else { 0.0 }, cur.r.up);
        for q in g.rocks.hits.drain(..) {
            self.knock(&q);
        }
        if g.fall.is_none() {
            self.wake(cur, w[0], dt);
        }
        self.bangkai(g, dt);
        for r in g.mate.iter_mut().map(|m| &mut m.r).chain(&mut g.rivals) {
            self.bangkai(r, dt);
            if let Some(s) = r.fall.as_mut().and_then(|f| f.sim.as_mut()) {
                for q in std::mem::take(&mut s.hits) {
                    self.blow(&q, 1.0);
                }
            }
        }
        let Some(sim) = g.fall.as_mut().and_then(|f| f.sim.as_mut()) else { return };
        for (i, n) in GORES.into_iter().enumerate() {
            let q = &sim.n[n];
            let s = hypot(&[q.v[0], q.v[1]]);
            self.fx.scrape(
                i,
                q.g.map_or(q.x, |g| [q.x[0], q.x[1], g.0 + 0.006]),
                if q.on && q.g.is_some_and(|g| !g.1) && s > 1.2 { 2.0 + min(0.95, 0.3 + s * 0.035) * if i < 4 { 1.0 } else { 0.55 } } else { 0.0 },
            );
        }
        let m = if sim.go { 1.5 } else { 1.0 };
        for q in std::mem::take(&mut sim.hits) {
            self.blow(&q, m);
        }
    }
}
