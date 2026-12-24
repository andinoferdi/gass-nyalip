//! Whoever drives without hands on the keys: Supri, and the car in the pictures before somebody takes over. They use the same pedals and the same car as the player. A driver knows the best line through the road, looks how fast the bends ahead can be taken, and picks a way past whatever is in it.
use crate::game::{Masukan, Mobil, Ride};
use crate::kendali::G;
use crate::math::*;
use crate::rocks::{Cones, Rocks};
use crate::world::Path;
use std::cell::RefCell;
use std::rc::Rc;

/// The line through the road that bends least, a place every LANGKAH metres: how far right of the middle, and how much it still bends.
pub struct Garis {
    u: Vec<f64>,
    k: Vec<f64>,
}
const LANGKAH: f64 = 4.0;
/// How far from the middle the line may go, and where it rests on a straight: in the left lane.
const TEPI: f64 = 2.35;
const JALUR: f64 = -1.1;
impl Garis {
    fn hitung(path: &Path) -> Garis {
        let n = (path.len / LANGKAH) as usize;
        let road: Vec<f64> = (0..n).map(|i| path.at(i as f64 * LANGKAH).k).collect();
        let mut u = vec![JALUR; n];
        let hh = 1.0 / sq(LANGKAH);
        // every place in turn is moved to where the bends around it are smallest, again and again. from coarse steps to fine ones, or the long bends would never settle
        for (skip, times) in [(8usize, 500), (4, 500), (2, 400), (1, 250)] {
            let h2 = hh / sq(skip as f64);
            let w = 1.4e-6;
            for _ in 0..times {
                let c = |u: &[f64], i: usize| road[i] + (u[i + skip] - 2.0 * u[i] + u[i - skip]) * h2;
                let mut i = 2 * skip;
                while i + 2 * skip < n {
                    let g = (c(&u, i - skip) - 2.0 * c(&u, i) + c(&u, i + skip)) * h2 + w * (u[i] - JALUR);
                    u[i] = clamp(u[i] - 1.5 * g / (6.0 * h2 * h2 + w), -TEPI, TEPI);
                    i += skip;
                }
            }
            if skip > 1 {
                for i in 0..n - skip {
                    if i % skip != 0 {
                        let a = i / skip * skip;
                        u[i] = mix(u[a], u[a + skip], (i - a) as f64 / skip as f64);
                    }
                }
            }
        }
        let raw: Vec<f64> = (0..n).map(|i| if i == 0 || i + 1 == n { road[i] } else { road[i] + (u[i + 1] - 2.0 * u[i] + u[i - 1]) * hh }).collect();
        let k = (0..n)
            .map(|i| if i < 2 || i + 2 >= n { raw[i] } else { (raw[i - 2] + 2.0 * raw[i - 1] + 3.0 * raw[i] + 2.0 * raw[i + 1] + raw[i + 2]) / 9.0 })
            .collect();
        Garis { u, k }
    }
    fn at(l: &[f64], s: f64) -> f64 {
        let f = clamp(s / LANGKAH, 0.0, l.len() as f64 - 1.001);
        let i = f as usize;
        mix(l[i], l[i + 1], f - i as f64)
    }
    pub fn u(&self, s: f64) -> f64 {
        Garis::at(&self.u, s)
    }
    pub fn k(&self, s: f64) -> f64 {
        Garis::at(&self.k, s)
    }
}
/// The line of this road, worked out once.
pub fn garis(path: &Rc<Path>) -> Rc<Garis> {
    thread_local!(static L: RefCell<Option<(Rc<Path>, Rc<Garis>)>> = const { RefCell::new(None) });
    L.with(|l| {
        let mut l = l.borrow_mut();
        match &*l {
            Some((p, g)) if Rc::ptr_eq(p, path) => g.clone(),
            _ => {
                let g = Rc::new(Garis::hitung(path));
                *l = Some((path.clone(), g.clone()));
                g
            }
        }
    })
}
/// Something in the way: where, how fast it comes along the road, and how near its middle another car's middle may come, across and along.
#[derive(Clone, Copy, Debug)]
pub struct Halang {
    pub s: f64,
    pub u: f64,
    pub v: f64,
    pub w: f64,
    pub l: f64,
    /// Where across the road it is heading.
    pub ke: f64,
}
impl Halang {
    /// Where across the road it will be in t seconds.
    fn di(&self, t: f64) -> f64 {
        self.u + clamp(self.ke - self.u, -1.1 * t, 1.1 * t)
    }
}
/// What a driver sees.
pub struct Lihat<'a> {
    pub list: &'a [Mobil],
    pub rocks: &'a Rocks,
    pub cones: &'a Cones,
    pub lain: Option<Halang>,
}
/// How somebody drives: how much of the grip he dares to use in a bend, how fast he goes at most, how hard he brakes, a lane he has to keep, a place across the road he would like to be at while nothing speaks against it, and how much air he likes beside him, metres.
#[derive(Clone, Copy, Debug)]
pub struct Gaya {
    pub grip: f64,
    pub top: f64,
    pub rem: f64,
    pub jalur: Option<f64>,
    pub incar: Option<f64>,
    pub jarak: f64,
}
/// How far a driver thinks ahead, and in what steps, seconds.
const PIKIR: f64 = 6.0;
const TIK: f64 = 0.25;
/// How often he thinks it through again, seconds. In between he does what he decided.
const TEKAD: f64 = 0.05;
/// After so many seconds beside the others he is back where he likes to drive.
const BALIK: [f64; 4] = [1.5, 2.75, 4.25, 99.0];
/// One way to go on, thought through to its end: over to c, and back after a while. The less it costs, the better.
#[allow(clippy::too_many_arguments)]
fn bayangkan(r: &Ride, cars: &[Halang], g: &Gaya, best: &Garis, batas: &[f64], [lo, hi]: V2, c: Option<f64>, balik: f64) -> f64 {
    let (mut x, mut y, mut v, mut vy) = (0.0, r.u, max(r.v, 1.0), r.vu);
    let mut cost = 0.0;
    let mut t = 0.0;
    while t < PIKIR {
        t += TIK;
        let rumah = g.jalur.or(g.incar).unwrap_or_else(|| best.u(r.s + x + v * 0.45));
        let to = clamp(c.filter(|_| t < balik).unwrap_or(rumah), lo, hi);
        let gesit = min(3.0, 0.3 + 0.17 * v);
        vy += clamp(clamp((to - y) * 2.0, -gesit, gesit) - vy, -7.0 * TIK, 7.0 * TIK);
        // no faster than the bend allows, nor than whoever is in front
        let mut most = batas[((x / 10.0) as usize).min(batas.len() - 1)];
        for q in cars {
            let gap = q.s + q.v * t - r.s - x - q.l;
            if gap > -0.5 && gap < 90.0 && (y + vy * 0.4 - q.di(t)).abs() < q.w + 0.12 {
                most = min(most, (sq(max(0.0, q.v)) + 11.0 * g.rem * max(0.0, gap - 2.5)).sqrt());
            }
        }
        v = max(0.0, if most < v { max(most, v - 8.5 * TIK) } else { min(most, v + max(0.8, 4.4 - 0.085 * v) * TIK) });
        x += v * TIK;
        y += vy * TIK;
        for q in cars {
            // whoever comes up from behind and still has the room brakes
            if q.v > 0.0 && q.s < r.s - q.l - 1.5 - 0.8 * max(0.0, q.v - r.v) {
                continue;
            }
            let along = (q.s + q.v * t - r.s - x).abs() - q.l;
            let w = (v - q.v).abs();
            // between two steps nothing slips through
            if along > 0.5 * w * TIK + 0.3 {
                continue;
            }
            // the further ahead, the less sure
            let across = (y - q.di(t)).abs() - q.w - 0.06 * t;
            if across < 0.0 {
                return cost + (60.0 + 4.0 * w) * (1.25 - t / PIKIR);
            }
            cost += (1.0 + 0.06 * w) * max(0.0, 1.0 - across / g.jarak);
        }
        cost += g.incar.map_or(0.0, |i| 0.15 * TIK * min(3.0, (y - i).abs()));
        // on the other side one is only as long as it takes, unless that is where he wants to be
        cost += if y > 0.3 && g.incar.is_none_or(|i| i < 0.3) { 0.5 * TIK * min(2.0, y) } else { 0.0 };
    }
    // still over there, and somebody comes
    for q in cars.iter().filter(|q| q.v < 0.0 && (y - q.u).abs() < q.w + 0.3) {
        let lagi = (q.s + q.v * t - r.s - x - q.l) / max(1.0, v - q.v);
        cost += if lagi > 0.0 { 14.0 * max(0.0, 1.0 - lagi / 2.5) } else { 0.0 };
    }
    cost - 0.22 * x
}
/// How far right of the middle the way leads, and how fast it may be driven.
fn rencana(r: &Ride, see: &Lihat, g: &Gaya, best: &Garis, line: f64) -> [f64; 2] {
    let (s, u, v) = (r.s, r.u, r.v);
    let half = r.half[0];
    // stones and cones leave a window
    let (mut lo, mut hi) = (-2.75, 2.75);
    let mut shut = false;
    if let Some(w) = see.rocks.way(s, v).or_else(|| see.cones.way(s, v)) {
        lo = max(lo, w[0] + half + 0.3);
        hi = min(hi, w[1] - half - 0.1);
        shut = u < lo - 0.15 || u > hi + 0.15;
    }
    let cars: Vec<Halang> = see
        .list
        .iter()
        .map(|q| Halang { s: q.s, u: q.u, v: q.laju_jalan(), w: q.w, l: q.l, ke: q.menuju() })
        .chain(see.lain)
        .filter(|q| q.s - s > if q.v > v { -40.0 } else { -q.l - 1.0 } && q.s - s < 330.0)
        .collect();
    let mut c = clamp(g.jalur.or(g.incar).unwrap_or(line), lo, hi);
    if !cars.is_empty() && r.time - r.tekad.get() < TEKAD {
        c = clamp(r.mau.get(), lo, hi);
    } else if !cars.is_empty() {
        r.tekad.set(r.time);
        let hold = r.lembar.cengkeram[0] * G * g.grip * 0.86;
        let batas: Vec<f64> = (0..32)
            .map(|i| {
                let a = s + i as f64 * 10.0;
                min(g.top, (hold / max(mix(best.k(a).abs(), r.path.at(a).k.abs(), 0.7), 1e-4)).sqrt())
            })
            .collect();
        let prev = r.mau.get();
        let mut low = bayangkan(r, &cars, g, best, &batas, [lo, hi], None, 99.0) + 0.25 * (c - prev).abs();
        for i in 0..12 {
            let k = clamp(-2.75 + 0.5 * i as f64, lo, hi);
            for balik in BALIK {
                let cost = bayangkan(r, &cars, g, best, &batas, [lo, hi], Some(k), balik) + 0.3 + 0.25 * (k - prev).abs();
                if cost < low {
                    (low, c) = (cost, k);
                }
            }
        }
    }
    r.mau.set(c);
    // until it has moved over it has to stay behind what is still in front of it
    let mut most = g.top;
    let over = 0.3 + (c - u).abs() / 3.0;
    for q in &cars {
        let gap = q.s - s - q.l;
        let w = v - q.v;
        if q.s < s || gap > 130.0 || w <= 0.0 {
            continue;
        }
        let t = max(0.0, gap) / max(w, 0.1);
        let there = mix(u, c, min(1.0, t / over));
        if t < 6.0 && (there - q.di(t)).abs() < q.w + 0.12 {
            most = min(most, (sq(max(0.0, q.v)) + 13.0 * max(0.0, gap - 2.5)).sqrt());
        }
    }
    if shut {
        most = min(most, 15.0);
    }
    [c, most]
}
pub fn kemudikan(r: &Ride, see: &Lihat, g: &Gaya) -> Masukan {
    let p = &r.path;
    let best = garis(p);
    let (s, v) = (r.s, r.v);
    // thrown round: back onto the road first, ahead or astern
    if r.psi.abs() > 0.95 {
        let o = -sign(r.psi);
        let nose = r.u + 2.6 * sin(r.psi);
        let wall = nose.abs() > 4.4 && nose * sin(r.psi) > 0.0;
        return if v > 7.0 {
            Masukan { steer: o, gas: 0.0, rem: 0.7, tangan: 0.0 }
        } else if wall || (r.b.vx < -0.4 && nose.abs() > 3.2 && nose * sin(r.psi) > 0.0) {
            Masukan { steer: -o, gas: 0.0, rem: 0.6, tangan: 0.0 }
        } else {
            Masukan { steer: o, gas: 0.55, rem: 0.0, tangan: 0.0 }
        };
    }
    // stuck behind something, or against it: back a little and go round it
    if r.macet > 1.0 && r.u * r.psi > -0.5 {
        let o = if r.psi.abs() > 0.15 { sign(r.psi) } else { nz(sign(r.u - r.mau.get()), 1.0) };
        return Masukan { steer: o * 0.8, gas: 0.0, rem: 0.7, tangan: 0.0 };
    }
    let line = g.jalur.unwrap_or_else(|| best.u(s + v * 0.45));
    let [to, free] = rencana(r, see, g, &best, line);
    // ---------- how fast: every bend ahead allows so much, and until it is reached one may still brake, less where the tyres already have a bend to hold
    let full = r.lembar.cengkeram[0] * G;
    let hold = full * g.grip;
    let brake = 7.6 * g.rem;
    let n = ((v * v / (2.0 * brake) + 24.0) / 4.0) as usize;
    let mut m2 = sq(g.top);
    // away from the best line a bend is as tight as the road itself
    let off = if g.jalur.is_some() { 1.0 } else { sst(0.15, 0.8, max((r.u - best.u(s)).abs(), (to - line).abs())) };
    for i in (0..=n).rev() {
        let a = i as f64 * 4.0;
        let k = mix(best.k(s + a), p.at(s + a).k, off).abs();
        let left = max(0.06, 1.0 - sq(k * m2 / full)).sqrt();
        m2 = min(hold * mix(1.0, 0.82, off) / max(k, 1e-4), m2 + 8.0 * brake * left);
    }
    let mut most = min(free, m2.sqrt());
    // ---------- where to. on the best line he follows its bend, and a soft spring takes out what is left. elsewhere he moves over toward the lane he picked, on top of the bend of the road
    let k = p.at(s + v * 0.17).k;
    let on = if g.jalur.is_some() { 0.0 } else { 1.0 - sst(0.1, 0.7, (to - line).abs()) };
    let at = s + v * 0.1;
    let (lu, lv) = (best.u(at), (best.u(at + 4.0) - best.u(at - 4.0)) / 8.0 * v);
    let trail = clamp((lu - r.u) * 2.6 - (r.vu - lv) * 2.7, -6.0, 6.0);
    let over = clamp((to - r.u) * 4.5 - r.vu * 3.6, -6.0, 6.0);
    let bend = mix(k / max(0.5, 1.0 - k * r.u), best.k(at), on) + mix(over, trail, on) / max(v * v, 16.0);
    // carried wide in a bend: only slower does it come back, but no slower than the bend is easy at
    let wide = (to - r.u) * sign(k) - 0.4;
    if k.abs() > 0.002 && wide > 0.0 {
        most = min(most, max((0.6 * hold / k.abs()).sqrt(), v - 4.0 * min(1.5, wide)));
    }
    let lebih = most - v;
    let (gas, rem) = if lebih < -0.35 { (0.0, clamp(-lebih * 0.4, 0.0, 1.0)) } else { (clamp(0.3 + lebih * 0.6, 0.0, 1.0), 0.0) };
    let want = bend * v;
    // the harder the tyres work, the more the nose has to point into the bend
    let beban = clamp(bend * v * v / full, -1.0, 1.0);
    let delta = bend * r.lembar.poros() + (want - r.b.r) * 0.5 + r.lembar.sudut[0] * 0.06 * beban * beban.abs();
    Masukan { steer: clamp(delta / r.lembar.kunci(v), -1.0, 1.0), gas, rem, tangan: 0.0 }
}
/// Over the line: into a lane, and rolling out to where the ride ends.
pub fn pulang(r: &Ride, see: &Lihat, jalur: f64, stop: f64) -> Masukan {
    let top = min(16.0, (5.0 * max(0.0, stop - r.s)).sqrt());
    let mut m = kemudikan(r, see, &Gaya { grip: 0.5, top, rem: 0.8, jalur: Some(jalur), incar: None, jarak: 0.6 });
    if stop - r.s < 0.5 && r.b.vx > 0.4 {
        (m.gas, m.rem) = (0.0, 0.6);
    } else if stop - r.s < 0.5 {
        (m.gas, m.rem) = (0.0, 0.0);
    }
    m
}
/// A careful driver: for the pictures before anyone takes over, and for the tests.
pub fn autopilot(g: &Ride) -> Masukan {
    let see = Lihat { list: &g.traffic.list, rocks: &g.rocks, cones: &g.cones, lain: g.mate.as_ref().map(|m| m.r.halang()) };
    kemudikan(g, &see, &Gaya { grip: 0.6, top: 31.5, rem: 0.85, jalur: None, incar: None, jarak: 0.6 })
}
