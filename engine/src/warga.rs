//! The people beside the road. Whoever sees a car come at him jumps out of its way, and walks back once it is gone.
use crate::math::*;
use crate::panggung::Benda;
use crate::see::KATA;
use crate::tepi::cari;
use crate::world::Path;

/// Who they are (build/orang.rs).
pub const NAMA: [&str; 12] = ["petani", "mbok", "bakul", "santri", "ngopi", "pembeli", "nelayan", "siswa", "siswi", "pekerja", "foto", "teman"];
/// So many seconds before it would be there they jump, and so much room they want beside it.
const WASPADA: f64 = 1.5;
const LEGA: f64 = 1.0;
/// Nobody is ever nearer to a car than this.
const RAPAT: f64 = 0.35;
const LARI: f64 = 5.0;
const JALAN: f64 = 1.1;
/// Hardly anybody runs further away than this.
pub const JAUH: f64 = 6.0;

/// Where somebody stands, at which metre of the road and how far from its middle.
#[derive(Clone, Copy, Debug)]
pub struct Warga {
    pub p: V3,
    pub s: f64,
    pub u: f64,
}
/// Somebody who is not where he belongs: how far from it, and since when he has been running.
#[derive(Clone, Copy, Debug)]
pub struct Minggir {
    pub n: usize,
    pub d: V2,
    pub t: f64,
}
impl Minggir {
    /// How far he is off the ground: one hop as he starts.
    pub fn lompat(&self) -> f64 {
        0.32 * max(0.0, sin(min(self.t / 0.42, 1.0) * PI))
    }
}
/// A car as they see it: the metre of the road, the place, how fast it goes and where to, which way it points, and half its width and length.
#[derive(Clone, Copy, Debug)]
pub struct Ancaman {
    pub s: f64,
    pub p: V2,
    pub v: V2,
    pub f: V2,
    pub half: [f64; 2],
}
impl Ancaman {
    /// r: where somebody is as seen from the middle of the car. How far he is ahead of its nose and to the right of it, the way it goes.
    fn arah(&self, r: V2) -> Option<(V2, f64, f64, f64)> {
        let v = hypot(&self.v);
        let f = [self.v[0] / v, self.v[1] / v];
        (v > 1.5).then(|| (f, v, r[0] * f[0] + r[1] * f[1] - self.half[1], r[0] * f[1] - r[1] * f[0]))
    }
    /// Whether it comes at him, seen so many seconds ahead.
    fn datang(&self, r: V2, t: f64) -> bool {
        self.arah(r).is_some_and(|(_, v, maju, sisi)| maju < v * t && maju > -2.0 * self.half[1] - 0.5 && sisi.abs() < self.half[0] + LEGA)
    }
    /// The shortest way out from under it.
    fn desak(&self, r: V2) -> Option<V2> {
        let (y, x) = (r[0] * self.f[0] + r[1] * self.f[1], r[0] * self.f[1] - r[1] * self.f[0]);
        let (dx, dy) = (self.half[0] + RAPAT - x.abs(), self.half[1] + RAPAT - y.abs());
        let (a, b) = if dx < dy { (nz(sign(x), 1.0) * dx, 0.0) } else { (0.0, nz(sign(y), 1.0) * dy) };
        (dx > 0.0 && dy > 0.0).then(|| [self.f[1] * a + self.f[0] * b, -self.f[0] * a + self.f[1] * b])
    }
}
/// l: all of them, in the order they stand along the road.
pub fn langkah(l: &[Warga], keluar: &mut Vec<Minggir>, mobil: &[Ancaman], dt: f64) {
    for m in mobil {
        let jauh = hypot(&m.v) * WASPADA + 6.0 + JAUH;
        let from = l.partition_point(|w| w.s < m.s - jauh);
        for (n, w) in l.iter().enumerate().skip(from).take_while(|(_, w)| w.s < m.s + jauh) {
            let r = [w.p[0] - m.p[0], w.p[1] - m.p[1]];
            if (m.datang(r, WASPADA) || m.desak(r).is_some()) && !keluar.iter().any(|k| k.n == n) {
                keluar.push(Minggir { n, d: [0.0; 2], t: 0.0 });
            }
        }
    }
    for k in keluar.iter_mut() {
        let w = &l[k.n];
        k.t += dt;
        let mut lari = false;
        for m in mobil {
            let r = |d: V2| [w.p[0] + d[0] - m.p[0], w.p[1] + d[1] - m.p[1]];
            if m.datang(r(k.d), WASPADA + 0.3)
                && let Some((f, _, _, sisi)) = m.arah(r(k.d))
            {
                lari = true;
                // to the side he is on already, and off the road where that is all the same
                let o = if sisi.abs() > 0.25 { sign(sisi) } else { nz(sign(w.u), 1.0) };
                k.d = [k.d[0] + f[1] * o * LARI * dt, k.d[1] - f[0] * o * LARI * dt];
            }
            // whatever the car does, he is not under it
            if let Some(d) = m.desak(r(k.d)) {
                lari = true;
                k.d = [k.d[0] + d[0], k.d[1] + d[1]];
            }
        }
        let jauh = hypot(&k.d);
        if !lari && k.t > 1.2 {
            // back at a walk, once nothing comes
            k.d = k.d.map(|x| x * (1.0 - min(jauh, JALAN * dt) / max(jauh, 1e-6)));
        }
    }
    keluar.retain(|k| k.t < 1.2 || hypot(&k.d) > 0.02);
}
/// Everybody in the pictures: where he stands in the list of his kind, and what stood there before anybody moved him.
#[derive(Default)]
pub struct Kerumunan {
    pub l: Vec<Warga>,
    /// For each of them the thing in the world and the how manieth of it.
    tempat: Vec<(usize, usize)>,
    keluar: Vec<Minggir>,
    lalu: Vec<V3>,
}
impl Kerumunan {
    pub fn baru(path: &Path, world: &[Benda]) -> Kerumunan {
        let mut dulu = 0.0;
        let mut l = vec![];
        for (w, b) in world.iter().enumerate().filter(|(_, b)| NAMA.contains(&b.name.as_str())) {
            for (i, f) in b.inst.iter().flat_map(|q| q.raw.chunks_exact(KATA)).enumerate() {
                let p = [0, 1, 2].map(|i| f32::from_bits(f[i]) as f64);
                let [s, u] = cari(path, p[0], p[1], &mut dulu);
                l.push((Warga { p, s, u }, (w, i)));
            }
        }
        l.sort_by(|a, b| a.0.s.total_cmp(&b.0.s));
        let (l, tempat) = l.into_iter().unzip();
        Kerumunan { l, tempat, ..Default::default() }
    }
    /// mobil: the metre of the road, the middle, which way it points, and half its width and length.
    pub fn frame(&mut self, world: &mut [Benda], mobil: &[(f64, V3, V3, [f64; 2])], dt: f64) {
        if self.l.is_empty() || dt <= 0.0 {
            return;
        }
        let m: Vec<Ancaman> = (mobil.iter().enumerate())
            .map(|(i, &(s, p, f, half))| {
                let v = self.lalu.get(i).map_or([0.0; 2], |q| [(p[0] - q[0]) / dt, (p[1] - q[1]) / dt]);
                // set down somewhere else, not driven there
                let v = if hypot(&v) > 90.0 { [0.0; 2] } else { v };
                let d = max(1e-6, hypot(&[f[0], f[1]]));
                Ancaman { s, p: [p[0], p[1]], v, f: [f[0] / d, f[1] / d], half }
            })
            .collect();
        self.lalu = mobil.iter().map(|m| m.1).collect();
        let lama: Vec<usize> = self.keluar.iter().map(|k| k.n).collect();
        langkah(&self.l, &mut self.keluar, &m, dt);
        for n in lama {
            self.taruh(world, n, [0.0; 3]);
        }
        for i in 0..self.keluar.len() {
            let k = self.keluar[i];
            self.taruh(world, k.n, [k.d[0], k.d[1], k.lompat()]);
        }
    }
    fn taruh(&self, world: &mut [Benda], n: usize, d: V3) {
        let (w, i) = self.tempat[n];
        let Some(q) = &mut world[w].inst else { return };
        for a in 0..3 {
            let to = (self.l[n].p[a] + d[a]) as f32;
            let r = &mut q.raw[i * KATA + a];
            q.ball[i * 4 + a] += to - f32::from_bits(*r);
            *r = to.to_bits();
        }
    }
}
