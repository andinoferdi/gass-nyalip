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
}
/// What a driver sees.
pub struct Lihat<'a> {
    pub list: &'a [Mobil],
    pub rocks: &'a Rocks,
    pub cones: &'a Cones,
    pub lain: Option<Halang>,
}
/// How somebody drives: how much of the grip he dares to use in a bend, how fast he goes at most, how hard he brakes, and a lane he has to keep.
#[derive(Clone, Copy, Debug)]
pub struct Gaya {
    pub grip: f64,
    pub top: f64,
    pub rem: f64,
    pub jalur: Option<f64>,
}
/// How far right of the middle the way leads, and how fast it may be driven.
fn rencana(r: &Ride, see: &Lihat, g: &Gaya, line: f64) -> [f64; 2] {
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
    let cars = || see.list.iter().map(|q| Halang { s: q.s, u: q.u, v: q.laju_jalan(), w: q.w, l: q.l }).chain(see.lain);
    let prev = r.mau.get();
    let mut best = (f64::MAX, line);
    for i in -1..12 {
        let c = clamp(if i < 0 { line } else { -2.75 + 0.5 * i as f64 }, lo, hi);
        let mut cost = 0.4 * (c - line).abs() + 0.25 * (c - prev).abs() + 0.12 * (c - u).abs();
        for q in cars() {
            let d = q.s - s;
            let gap = d.abs() - q.l;
            let w = v - q.v;
            let near = (c - q.u).abs();
            if d < 0.0 && gap > 0.0 {
                // behind, and coming up fast on that side
                if w < -1.0 && gap / -w < 1.3 && near < q.w + 0.3 {
                    cost += 4.0;
                }
                continue;
            }
            let t = if gap <= 0.0 {
                0.0
            } else if w > 0.3 {
                gap / w
            } else {
                99.0
            };
            let far = if q.v < 0.0 { 4.6 } else { 3.2 };
            if t < far && near < q.w + 0.32 {
                cost += 40.0 * (1.3 - t / far);
            } else if t < 1.6 && near < q.w + 0.75 {
                cost += 1.0;
            }
            if t < 0.5 && (q.u - u) * (q.u - c) < 0.0 {
                cost += 60.0;
            }
        }
        if cost < best.0 {
            best = (cost, c);
        }
    }
    let c = best.1;
    r.mau.set(c);
    // until it has moved over it has to stay behind what is still in front of it
    let mut most = g.top;
    let over = 0.3 + (c - u).abs() / 3.4;
    for q in cars() {
        let gap = q.s - s - q.l;
        let w = v - q.v;
        if q.s < s || gap > 130.0 || w <= 0.0 {
            continue;
        }
        let t = max(0.0, gap) / max(w, 0.1);
        let there = mix(u, c, min(1.0, t / over));
        if t < 6.0 && (there - q.u).abs() < q.w + 0.12 {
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
    let [to, free] = rencana(r, see, g, line);
    // ---------- how fast: every bend ahead allows so much, and until it is reached one may still brake, less where the tyres already have a bend to hold
    let full = r.lembar.cengkeram[0] * G;
    let hold = full * g.grip;
    let brake = 7.6 * g.rem;
    let n = ((v * v / (2.0 * brake) + 24.0) / 4.0) as usize;
    let mut m2 = sq(g.top);
    // away from the best line a bend is as tight as the road itself
    let off = if g.jalur.is_some() { 1.0 } else { sst(0.4, 1.3, max((r.u - best.u(s)).abs(), (to - line).abs())) };
    for i in (0..=n).rev() {
        let a = i as f64 * 4.0;
        let k = mix(best.k(s + a), p.at(s + a).k, off).abs();
        let left = max(0.06, 1.0 - sq(k * m2 / full)).sqrt();
        m2 = min(hold / max(k, 1e-4), m2 + 8.0 * brake * left);
    }
    let mut most = min(free, m2.sqrt());
    // ---------- where to. on the best line he follows its bend, and a soft spring takes out what is left. elsewhere he moves over toward the lane he picked, on top of the bend of the road
    let k = p.at(s + v * 0.1).k;
    let on = if g.jalur.is_some() { 0.0 } else { 1.0 - sst(0.1, 0.7, (to - line).abs()) };
    let at = s + v * 0.1;
    let (lu, lv) = (best.u(at), (best.u(at + 4.0) - best.u(at - 4.0)) / 8.0 * v);
    let trail = clamp((lu - r.u) * 2.6 - (r.vu - lv) * 2.7, -6.0, 6.0);
    let over = clamp((to - r.u) * 2.3 - r.vu * 2.5, -6.0, 6.0);
    let bend = mix(k / max(0.5, 1.0 - k * r.u), best.k(at), on) + mix(over, trail, on) / max(v * v, 16.0);
    // carried wide in a bend: only slower does it come back
    let wide = (to - r.u) * sign(k) - 1.4;
    if k.abs() > 0.002 && wide > 0.0 {
        most = min(most, max(7.0, v - 4.0 * min(1.5, wide)));
    }
    let e = most - v;
    let (gas, rem) = if e < -0.35 { (0.0, clamp(-e * 0.4, 0.0, 1.0)) } else { (clamp(0.3 + e * 0.6, 0.0, 1.0), 0.0) };
    let want = bend * v;
    let delta = bend * r.lembar.poros() + (want - r.b.r) * 0.16;
    Masukan { steer: clamp(delta / r.lembar.kunci(v), -1.0, 1.0), gas, rem, tangan: 0.0 }
}
/// Over the line: into a lane, and rolling out to where the ride ends.
pub fn pulang(r: &Ride, see: &Lihat, jalur: f64, stop: f64) -> Masukan {
    let top = min(16.0, (5.0 * max(0.0, stop - r.s)).sqrt());
    let mut m = kemudikan(r, see, &Gaya { grip: 0.5, top, rem: 0.8, jalur: Some(jalur) });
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
    kemudikan(g, &see, &Gaya { grip: 0.6, top: 31.5, rem: 0.85, jalur: None })
}
