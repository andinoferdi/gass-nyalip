//! Raises the whole country of one road: ground, road, hills, sea, stone, plants, poles and signs, and the light on all of it. Everything here is worked out, nothing is loaded but the picture of the sky.
#![allow(non_snake_case)]
use crate::build::glow::{Glow, soft};
use crate::build::jalur::{DRAINS, jalur, rencana};
use crate::build::jembatan::{bridges, water};
use crate::build::kit::{Dadu, Letak, Mesh, Peti, Store, dice, e9, gf, gn, half};
use crate::build::land::{Land, SEA};
use crate::build::plants::plants;
use crate::build::stone::{Batu, cliff, stack, stone};
use crate::build::things::{Tiang, props, wires};
use crate::ground::{BRIDGES, on_bridge};
use crate::math::*;
use crate::run_coast::{PARCELS, YARDS};
use crate::world::{At, Path, RHW, crown, profile, run};
use std::rc::Rc;

// ---------- what the page gets
/// A mesh laid out in rows and columns needs no list of triangles.
#[derive(Clone, Copy, Debug, Default)]
pub struct Kisi {
    pub rows: usize,
    pub cols: usize,
    pub ds: f64,
    pub flip: bool,
}
/// Where a mesh of the world lies in the store.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bentang {
    pub off: usize,
    pub n: usize,
    pub stride: usize,
    pub ioff: usize,
    pub ni: usize,
    pub grid: Option<Kisi>,
}
impl From<Letak> for Bentang {
    fn from(q: Letak) -> Self {
        Bentang { off: q.off, n: q.n, stride: q.stride, ioff: q.ioff, ni: q.ni, grid: None }
    }
}
/// Everything of one kind that stands in the world. bins: how many of them stand before every fourth metre.
#[derive(Clone, Debug, Default)]
pub struct Kawanan {
    pub off: usize,
    pub n: usize,
    pub bins: Vec<u32>,
    pub all: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Tebing {
    pub off: usize,
    pub n: usize,
    pub loff: usize,
    pub llen: usize,
    pub at: Vec<u32>,
    pub s: Vec<f64>,
    pub w: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Cahaya {
    pub ds: f64,
    pub n: usize,
    pub u: [f64; 4],
    pub h: [f64; 2],
    pub off: usize,
    pub len: usize,
}
#[derive(Clone, Debug, Default)]
pub struct Dunia {
    pub mesh: Vec<(String, Bentang)>,
    pub inst: Vec<(String, Kawanan)>,
    pub cliff: Vec<(String, Tebing)>,
    pub ns: usize,
    pub sun: V3,
    pub sunE: V3,
    pub Es: V3,
    pub sky: usize,
    pub stacks: Vec<[f64; 4]>,
    pub probes: Cahaya,
    pub shore: (usize, usize),
}
crate::bungkus! {
    Kisi { rows, cols, ds, flip }
    Bentang { off, n, stride, ioff, ni, grid }
    Kawanan { off, n, bins, all }
    Tebing { off, n, loff, llen, at, s, w }
    Cahaya { ds, n, u, h, off, len }
    Dunia { mesh, inst, cliff, ns, sun, sunE, Es, sky, stacks, probes, shore }
}
/// What was raised: the world with its bytes, and the single stones with theirs.
pub struct Hasil {
    pub W: Dunia,
    pub WB: Vec<Peti>,
    pub P: Vec<(String, Letak)>,
    pub PB: Vec<Peti>,
}

/// One thing set down in the world.
#[derive(Clone, Copy, Debug, Default)]
pub struct Titik {
    pub s: f64,
    pub u: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub k: f64,
    pub t: f64,
    pub v: f64,
    pub l: V3,
    pub r: Option<f64>,
    pub lean: Option<f64>,
    pub g: Option<f64>,
    pub turn: f64,
}
/// What may be told about a thing besides its place: its own dice, how it leans, the grade it follows.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lain {
    pub r: Option<f64>,
    pub lean: Option<f64>,
    pub g: Option<f64>,
}

// the rock faces: how wide they are, how close to the middle of the road their foot may come, how far apart they stand
const FACES: [(&str, [f64; 4]); 4] =
    [("cliffD", [6.2, 6.2, 0.68, 0.84]), ("cliffA", [5.7, 6.4, 0.7, 0.84]), ("cliffB", [9.5, 6.6, 0.86, 1.08]), ("cliffC", [13.5, 6.8, 0.8, 0.95])];
#[derive(Default)]
struct Denah {
    cliffs: [(&'static str, Vec<[f64; 4]>); 6],
    signL: Vec<[f64; 2]>,
    signR: Vec<[f64; 2]>,
    chevL: Vec<[f64; 2]>,
    chevR: Vec<[f64; 2]>,
    flag: Vec<[f64; 2]>,
    stacks: Vec<[f64; 4]>,
}
/// Poles: the first one, how far apart, metres right of the middle.
const POLES: [f64; 3] = [18.0, 41.0, 5.15];
/// What stands where along the road is worked out from the road itself: arrow boards round the outside of the sharp bends, warnings before them, rock where the slope is cut high, stacks in the surf below the cliffs.
fn layout(path: &Path, land: &Land, R: Dadu) -> Denah {
    let free = |s: f64, u: f64, m: f64| {
        !on_bridge(s)
            && !PARCELS.iter().any(|&(q, v, _)| v * u > 0.0 && (q - s).abs() < m + 5.0)
            && !YARDS.iter().any(|&[q, v, _, half]| v * u > 0.0 && (q - s).abs() < m + nz(half, 5.0))
    };
    // bends: from, to, which way
    let mut bends: Vec<[f64; 3]> = vec![];
    let mut dalam = false;
    let mut s = 0.0;
    while s < path.len {
        let k = path.at(s).k;
        if k.abs() > 1.0 / 125.0 {
            if !dalam || sign(k) != bends[bends.len() - 1][2] {
                bends.push([s, s, sign(k)]);
            }
            dalam = true;
            bends.last_mut().unwrap()[1] = s;
        } else {
            dalam = false;
        }
        s += 2.0;
    }
    let finish = run().finish;
    let mut o = Denah {
        cliffs: ["cliffA", "cliffB", "cliffC", "cliffD", "faceA", "faceB"].map(|k| (k, vec![])),
        flag: [-13.0, 1.0, 14.0].iter().flat_map(|d| [[finish + d, -5.3], [finish + d, 4.5]]).collect(),
        ..Default::default()
    };
    for [a, b, e] in bends {
        // chevL points left and stands on the right, outside a left bend
        let mut s = a - 4.0;
        while s < b + 6.0 {
            if !on_bridge(s) && free(s, -e, 4.0) {
                if e > 0.0 {
                    o.chevR.push([s, -4.75]);
                } else {
                    o.chevL.push([s, 4.8]);
                }
            }
            s += 11.0;
        }
        let s = a - 62.0;
        if s > 20.0 && free(s, -1.0, 3.0) {
            if e > 0.0 { &mut o.signR } else { &mut o.signL }.push([s, -5.0]);
        }
    }
    // rock where the ground beside the road rises steeply out of the ditch
    for e in [1.0, -1.0] {
        let mut s = 24.0;
        while s < path.len - 20.0 {
            let h = [-4.0, 0.0, 4.0].map(|d| profile(s + d, e * 9.5, None)).into_iter().fold(f64::INFINITY, min);
            if h < 3.6 || !free(s, e, 7.0) {
                s += 3.0;
                continue;
            }
            let (k, [w, lead, z0, z1]) = FACES[(R.r() * (if h > 5.6 { 4.0 } else { 2.0 })).floor() as usize];
            let z = mix(z0, z1, R.r());
            let mut put = |k: &str, q: [f64; 4]| o.cliffs.iter_mut().find(|c| c.0 == k).unwrap().1.push(q);
            put(k, [s, e * (lead + 2.0), z, lead + R.r() * 0.7]);
            if R.r() < 0.42 && profile(s, e * 19.0, None) > 9.0 {
                put(
                    if R.r() < 0.7 { "faceA" } else { "faceB" },
                    [s + 5.0 + R.r() * 6.0, e * (15.0 + R.r() * 8.0), 0.8 + R.r() * 0.8, 12.0 + R.r() * 9.0],
                );
            }
            s += w * z * (1.02 + R.r() * 1.2) + (if R.r() < 0.3 { 9.0 + R.r() * 22.0 } else { 0.0 });
        }
    }
    // needles in the surf, on the seaward side of points and cliffs
    let mut s = 1080.0;
    while s < path.len - 40.0 && o.stacks.len() < 19 {
        let p = path.at(s);
        for d in (40..620).step_by(7) {
            let d = d as f64;
            let x = p.x - cos(p.h) * d;
            let y = p.y + sin(p.h) * d;
            if land.wide(x, y) > SEA - 2.2 {
                continue;
            }
            let n = 1 + (R.r() * 2.4).floor() as usize;
            let mut a = 0.0;
            for i in 0..n {
                if o.stacks.len() >= 19 {
                    break;
                }
                let r = (15.0 + R.r() * 8.0) * pow(0.5, i as f64);
                let out = if i != 0 { 9.0 + R.r() * 14.0 } else { 16.0 + R.r() * 30.0 };
                a += if i != 0 { r + 9.0 } else { 0.0 };
                o.stacks.push([x - cos(p.h) * out + sin(p.h) * a, y + sin(p.h) * out + cos(p.h) * a, r, r * (1.25 + R.r() * 0.75)]);
            }
            break;
        }
        s += 190.0;
    }
    o
}
// how many trees, bushes and crags stand in every 30 m of road (a word) and in every strip to its sides (a letter: 0-9a-z), after what the measured country has there
const STRIP: [f64; 14] = [-200.0, -60.0, -40.0, -25.0, -15.0, -10.0, -7.0, 7.0, 10.0, 15.0, 25.0, 40.0, 60.0, 200.0];
#[rustfmt::skip]
const DENSE: [(&str, &str); 3] = [
    ("tree", "0000000001000 0000000000000 0000000010000 0000000000000 0000000001000 0000000010000 0000000000000 0000000101003 000000000000b 0002100010111 0012002110432 0011031021013 0020030011111 00100100004lt 0000000001vzc 0000000000250 0000000010000 0000000000000 0000000000000 z8d0000000000 b210010001000 0100020010750 0010030000010 0000000101029 0000000000335 0010000110001 0010000001255 000000000056s 03b00000107fj 2db110000072a 3622000000106 k641000000011 5020100000122 4200100000779 0221010000229 3400010000325 0001000000024 1142000000526 2100100000236 230100000017a 052113403668h"),
    ("shrub", "00083155af500 000552578ig00 00047647mq900 0009530c1kj00 000e5200afb00 00030103hgo00 000640146if00 0002224glld00 000a343aacd00 001f650914c00 001552559ic00 004b31267fb00 008a71026ih00 000632239eh00 0008325bbac00 000e80636ge00 000a544d7kf00 000f505c79800 0008403f9um00 0008615bct000 00082029md800 000c73579h400 000l72559m500 0007a8548dh00 0007414c4qa00 0006d7464hh00 000a4303ah900 000b30149b500 000b6504ae800 00168255da900 0056357chc400 006c30330eg00 0046504aeji00 003ha539b4800 003a125h6kg00 006d91258ik00 0045944429d00 003b6227flh00 0020232a8af00 00034628bu700 0010111024300"),
    ("crag", "00000000d9e90 00000000aite0 00000000e9720 0000000077000 0000000098410 000000007add0 000000003hi70 0000000003an0 0000000001g70 0000000011300 0000000000000 0000000000000 0000000000000 0000000000000 0000000000000 0000000000050 0000000004400 0000000064400 0000000094000 00000000c5000 0000000057b00 0000000022100 0000000018r40 0000000027wb0 0000000073ub0 0000000044840 0000000083ek0 00000000f4fe0 0000000058f80 0000000033950 00000000213c0 0000000010810 0000000000330 0000000000030 0000000000140 0000000000010 0000000000000 0000000000000 0000000000000 0000000000000 0000000000000"),
];
const UL: [f64; 21] =
    [-130.0, -90.0, -60.0, -42.0, -30.0, -21.0, -15.0, -11.0, -8.0, -6.0, -4.4, -2.0, 2.0, 4.4, 6.0, 8.0, 11.0, 15.0, 21.0, 30.0, 45.0];
/// The pictures of the surroundings that shiny things mirror, apart from the rest: they take a while and need nothing but the shape of the land. Gives back how many stretches there are, six pictures to each.
pub fn mirrors(sky: &[u8]) -> (usize, Vec<u32>) {
    let path = Rc::new(Path::new());
    let mut G = Glow::new(Rc::new(Land::new(path.clone())), sky);
    G.rasters();
    let ns = (path.len / 20.0).ceil() as usize + 1;
    (ns, G.env(&path, ns))
}

/// Corners with light on them: place, normal, four numbers, light and sun. Kept as they go to the graphics card.
struct Lit(Vec<u32>);
impl Lit {
    fn new(n: usize) -> Lit {
        Lit(vec![0; n * 12])
    }
    fn f(&mut self, i: usize, v: [f64; 10]) {
        for k in 0..10 {
            self.0[i * 12 + k] = (v[k] as f32).to_bits();
        }
    }
    fn l(&mut self, i: usize, l: V3, s: f64) {
        self.0[i * 12 + 10] = pasang2(half(l[0]), half(l[1]));
        self.0[i * 12 + 11] = pasang2(half(l[2]), half(s));
    }
}
fn pasang2(a: u16, b: u16) -> u32 {
    a as u32 | (b as u32) << 16
}
fn baris(m: &Mesh, i: usize) -> [f64; 10] {
    m.v.borrow()[i * 10..i * 10 + 10].try_into().unwrap()
}
fn put<T>(l: &mut Vec<(String, T)>, k: &str, v: T) {
    match l.iter_mut().find(|q| q.0 == k) {
        Some(q) => q.1 = v,
        None => l.push((k.to_string(), v)),
    }
}
/// How the places of one kind are thrown.
struct Tabur<'a> {
    gate: &'a dyn Fn(f64, f64, f64, f64) -> f64,
    dz: f64,
    lean: f64,
    clear: f64,
    least: f64,
}
const SELALU: &dyn Fn(f64, f64, f64, f64) -> f64 = &|_, _, _, _| 1.0;

/// The world while it is raised.
struct Bangun {
    path: Rc<Path>,
    land: Rc<Land>,
    G: Glow,
    R: Dadu,
    W: Store,
    WJ: Dunia,
    /// Looked up by the ten metres of road they lie in: hundreds of thousands of places ask.
    rows: Vec<Vec<[f64; 4]>>,
}
impl Bangun {
    /// Setting things down: a list of places becomes the store of one kind.
    fn set(&mut self, k: &str, mut list: Vec<Titik>, all: bool) {
        list.sort_by(|a, b| crate::larik::urut(a.s - b.s));
        let n = list.len();
        let mut f = Vec::with_capacity(n * 7);
        for q in &list {
            f.extend([q.x, q.y, q.z, q.k].map(|v| (v as f32).to_bits()));
            let turn = (round((((q.t / TAU) % 1.0) + 1.0) % 1.0 * 256.0) as u32) & 255;
            let r = q.r.unwrap_or_else(|| (self.R.r() * 256.0).floor()) as u32 & 255;
            let v = round(clamp(q.v, 0.0, 1.0) * 255.0) as u32;
            let lean = q.lean.unwrap_or(128.0) as u32 & 255;
            f.push(turn | r << 8 | v << 16 | lean << 24);
            f.push(pasang2(half(q.l[0]), half(q.l[1])));
            // the fourth number is the sun, or for what follows the grade of the road how steep that is, see inst() in the shaders
            f.push(pasang2(half(q.l[2]), half(q.g.map_or(q.v, |g| 1.75 + clamp(g, -0.24, 0.24)))));
        }
        let mut bins = vec![];
        if !all {
            let mut i = 0;
            for c in 0..(self.path.len / 4.0).ceil() as usize + 1 {
                while i < n && list[i].s < c as f64 * 4.0 {
                    i += 1;
                }
                bins.push(i as u32);
            }
        }
        let off = self.W.put(&f);
        put(&mut self.WJ.inst, k, Kawanan { off, n, bins, all });
    }
    fn at(&self, s: f64, u: f64) -> (f64, f64, f64, At) {
        let p = self.path.at(s);
        let x = p.x + cos(p.h) * u;
        let y = p.y - sin(p.h) * u;
        (x, y, self.land.by(s, u, x, y), p)
    }
    fn near(&self, s: f64, u: f64, k: f64, t: Option<f64>, dz: f64, o: Lain) -> Titik {
        let (x, y, z, _) = self.at(s, u);
        let t = t.unwrap_or_else(|| self.R.r() * TAU);
        Titik {
            s,
            u,
            x,
            y,
            z: z + dz,
            k,
            t,
            v: self.G.sun_at(x, y, z + 0.25 * k),
            l: self.G.at(s, u, 0.0, 0.0, 1.0),
            r: o.r,
            lean: o.lean,
            g: o.g,
            turn: 0.0,
        }
    }
    fn free(&self, s: f64, u: f64, m: f64) -> bool {
        !self.rows[(clamp(s, 0.0, self.path.len) / 10.0).floor() as usize]
            .iter()
            .any(|q| s > q[0] - m && s < q[1] + m && u > q[2] - m && u < q[3] + m)
    }
    fn lean(&self, lean: f64) -> f64 {
        if lean != 0.0 { clamp(round(128.0 + (self.R.r() - 0.5) * 2.0 * lean), 0.0, 255.0) } else { 128.0 }
    }
    fn scatter(&mut self, k: &str, n: f64, w: [f64; 16], size: V3, o: Tabur) {
        const E: [f64; 17] = [-40.0, -25.0, -15.0, -10.0, -7.0, -5.5, -4.6, -4.05, 4.05, 4.6, 5.5, 7.0, 10.0, 15.0, 25.0, 40.0, 60.0];
        // Retain the dense scanned verge while bounding far-instance cost.
        let n = round((n * self.path.len) / 1430.0) as usize;
        let mut a = 0.0;
        let sum = w.map(|v| {
            a += v;
            a
        });
        let mut out = Vec::with_capacity(n);
        let mut tries = 0;
        while out.len() < n && tries < n * 14 {
            tries += 1;
            let R = &self.R;
            let s = R.r() * (self.path.len - 1.0);
            let q = R.r() * a;
            let j = sum.iter().position(|&v| q < v).unwrap();
            let u = if j == 7 { (if R.r() < 0.5 { -1.0 } else { 1.0 }) * mix(3.62, 4.05, R.r()) } else { mix(E[j], E[j + 1], R.r()) };
            if u.abs() > self.land.batas(u, round(s * 2.0)) * 0.97 || !self.free(s, u, o.clear) {
                continue;
            }
            let p = self.path.at(s);
            let x = p.x + cos(p.h) * u;
            let y = p.y - sin(p.h) * u;
            if R.r() > (o.gate)(s, u, x, y) {
                continue;
            }
            let z = size[0] * pow(size[1] / size[0], pow(R.r(), size[2]));
            let lean = Some(self.lean(o.lean));
            out.push(self.near(s, u, z, None, o.dz * z, Lain { lean, ..Default::default() }));
        }
        self.set(k, out, false);
    }
    /// Trees, bushes and crags by the table: each strip gets its number, the places in it are thrown.
    fn strips(&mut self, name: &str, kinds: &[&str], size: V3, o: Tabur) {
        let mut L: Vec<Vec<Titik>> = vec![vec![]; kinds.len()];
        let pattern: Vec<&str> = DENSE.iter().find(|q| q.0 == name).unwrap().1.split(' ').collect();
        let len = self.path.len;
        for k in 0..(len / 30.0).ceil() as usize {
            let w = pattern[(k + 13 * (k / pattern.len())) % pattern.len()];
            for (j, c) in w.chars().enumerate() {
                let banyak = c.to_digit(36).unwrap();
                let mut n = banyak as i32;
                let mut t = 0;
                while n > 0 && t < n * 40 + 40 {
                    'lanjut: {
                        let R = &self.R;
                        let s = (k as f64 + R.r()) * 30.0;
                        let u = mix(STRIP[j], STRIP[j + 1], R.r());
                        if s > len - 1.0 || u.abs() < o.least || u.abs() > self.land.batas(u, round(s * 2.0)) * 0.97 || !self.free(s, u, o.clear) {
                            break 'lanjut;
                        }
                        let p = self.path.at(s);
                        let x = p.x + cos(p.h) * u;
                        let y = p.y - sin(p.h) * u;
                        if R.r() > (o.gate)(s, u, x, y) {
                            break 'lanjut;
                        }
                        n -= 1;
                        let z = size[0] * pow(size[1] / size[0], pow(R.r(), size[2]));
                        let i = (R.r() * L.len() as f64) as usize;
                        let lean = Some(self.lean(o.lean));
                        L[i].push(self.near(s, u, z, None, o.dz * z, Lain { lean, ..Default::default() }));
                    }
                    t += 1;
                }
            }
        }
        for (k, l) in kinds.iter().zip(L) {
            self.set(k, l, false);
        }
    }
    fn simpan(&mut self, k: &str, f: Lit, i: &[u32], grid: Option<Kisi>) {
        let n = f.0.len() / 12;
        let off = self.W.put(&f.0);
        let ioff = if grid.is_none() { self.W.put(i) } else { 0 };
        put(&mut self.WJ.mesh, k, Bentang { off, n, stride: 48, ioff, ni: i.len(), grid });
    }

    // ---------- the asphalt
    fn jalan(&mut self) {
        const U: [f64; 9] = [-4.1, -3.75, -2.48, -1.24, 0.0, 1.24, 2.48, 3.75, 4.1];
        let ds = 0.5;
        let rows = self.path.n;
        let mut f = Lit::new(rows * 9);
        for j in 0..rows {
            let s = j as f64 * ds;
            let p = self.path.at(s);
            let (c, q) = (cos(p.h), sin(p.h));
            let v = self.G.sun_at(p.x, p.y, p.z);
            for i in 0..9 {
                let u = U[i];
                let z = p.z + crown(u) + (if u.abs() > 4.0 { -0.045 } else { 0.0 });
                let su = if u.abs() > RHW + 0.01 { 0.15 * sign(u) } else { (((0.07 * u) / RHW) * (2.0 / RHW) * RHW) / 2.0 };
                let n = [q * p.g + c * su, c * p.g - q * su, 1.0];
                let k = hypot(&n);
                f.f(j * 9 + i, [p.x + c * u, p.y - q * u, z, n[0] / k, n[1] / k, n[2] / k, s, u, q, c]);
                f.l(j * 9 + i, self.G.at(s, u, 0.0, 0.0, 1.0), v);
            }
        }
        self.simpan("road", f, &[], Some(Kisi { rows, cols: 9, ds, flip: false }));
    }
    // ---------- the ground on both sides, laid out along the road
    fn tanah(&mut self, name: &str, sg: f64, C: Vec<f64>, ds: f64) {
        let (path, land) = (self.path.clone(), self.land.clone());
        let rows = ((path.len - 1.0) / ds).floor() as usize + 1;
        let nc = C.len();
        let n = rows * nc;
        let mut X = vec![0f32; n * 3];
        let mut run = vec![0f32; n];
        let lim = |s: f64| land.batas(sg, min(path.n as f64 - 1.0, round(s / path.step)));
        for j in 0..rows {
            let s = j as f64 * ds;
            let p = path.at(s);
            let (c, q) = (cos(p.h), sin(p.h));
            let m = lim(s);
            let mut r = 0.0;
            for i in 0..nc {
                let u = sg * min(C[i], m);
                let o = (j * nc + i) * 3;
                let x = p.x + c * u;
                let y = p.y - q * u;
                X[o] = x as f32;
                X[o + 1] = y as f32;
                X[o + 2] = land.by(s, if on_bridge(s) && i < 1 { sg * 4.13 } else { u }, x, y) as f32;
                if i != 0 {
                    r += hypot(&[X[o] as f64 - X[o - 3] as f64, X[o + 1] as f64 - X[o - 2] as f64, X[o + 2] as f64 - X[o - 1] as f64]);
                }
                run[j * nc + i] = r as f32;
            }
        }
        let mut f = Lit::new(n);
        for j in 0..rows {
            let s = j as f64 * ds;
            let m = lim(s);
            for i in 0..nc {
                let k = j * nc + i;
                let ja = j.saturating_sub(1) * nc + i;
                let jb = (rows - 1).min(j + 1) * nc + i;
                let mut ia = j * nc + i.saturating_sub(1);
                let mut ib = j * nc + (nc - 1).min(i + 1);
                if C[i] >= m {
                    ib = k;
                    while ib > j * nc + 1 && C[ib - j * nc] > m {
                        ib -= 1;
                    }
                    ia = ib - 1;
                }
                let a = [0, 1, 2].map(|e| X[jb * 3 + e] as f64 - X[ja * 3 + e] as f64);
                let b = [0, 1, 2].map(|e| X[ib * 3 + e] as f64 - X[ia * 3 + e] as f64);
                let N = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
                let mut g = nz(hypot(&N), 1.0);
                if N[2] < 0.0 {
                    g = -g;
                }
                let mut N = N.map(|v| v / g);
                if N[2].is_nan() || N[2] <= 0.0 {
                    N = [0.0, 0.0, 1.0];
                }
                let u = sg * min(C[i], m);
                let p = [X[k * 3] as f64, X[k * 3 + 1] as f64, X[k * 3 + 2] as f64];
                f.f(k, [p[0], p[1], p[2], N[0], N[1], N[2], s, u, run[k] as f64, 1.0]);
                f.l(k, self.G.at(s, u, N[0], N[1], N[2]), self.G.sun_at(p[0], p[1], p[2]));
            }
        }
        self.simpan(name, f, &[], Some(Kisi { rows, cols: nc, ds, flip: sg <= 0.0 }));
    }
    // ---------- hills and mountains: one net whose meshes widen with distance
    fn gunung(&mut self, open: &[f32; 27]) {
        let (path, land) = (self.path.clone(), self.land.clone());
        let G = &self.G;
        let [x0, x1, y0, y1] = land.box_;
        let axis = |a: f64, b: f64, c: f64, lo: f64, hi: f64, rl: f64, rh: f64| {
            let mut o = std::collections::VecDeque::new();
            let mut v = a;
            while v <= b {
                o.push_back(v);
                v += c;
            }
            let mut d = c;
            let mut v = a;
            while v > lo {
                d *= rl;
                v -= d;
                o.push_front(v);
            }
            d = c;
            let mut v = o[o.len() - 1];
            while v < hi {
                d *= rh;
                v += d;
                o.push_back(v);
            }
            Vec::from(o)
        };
        let AX = axis(x0 - 110.0, x1 + 150.0, 8.0, x0 - 15000.0, x1 + 17000.0, 1.045, 1.022);
        let AY = axis(y0 - 150.0, y1 + 130.0, 8.0, y0 - 16000.0, y1 + 15000.0, 1.022, 1.03);
        let (nx, ny) = (AX.len(), AY.len());
        let n = nx * ny;
        let (mut Z, mut Ri, mut D) = (vec![0f32; n], vec![0f32; n], vec![999f32; n]);
        for j in 0..ny {
            for i in 0..nx {
                let (x, y, k) = (AX[i], AY[j], j * nx + i);
                let mut z = land.h(x, y);
                Ri[k] = land.ridge.get() as f32;
                if x > x0 - 70.0 && x < x1 + 70.0 && y > y0 - 70.0 && y < y1 + 70.0 {
                    let q = land.locate(x, y);
                    if !q.beyond && q.s > 2.0 && q.s < path.len - 4.0 {
                        let m = min(if q.u > 0.0 { 62.0 } else { 110.0 }, land.batas(q.u, q.k as f64));
                        D[k] = q.u.abs() as f32;
                        z -= 3.4 * sst(m, m * 0.72, q.u.abs()) + 4.0 * sst(9.0, 4.0, q.u.abs());
                        if q.u.abs() > m * 0.62 {
                            D[k] = 998.0;
                        }
                    }
                }
                Z[k] = z as f32;
            }
        }
        let mut pakai = vec![-1i32; n];
        let mut I: Vec<u32> = vec![];
        let mut m = 0;
        for j in 0..ny - 1 {
            for i in 0..nx - 1 {
                let a = j * nx + i;
                let (b, c, d) = (a + 1, a + nx, a + nx + 1);
                if (Z[a].max(Z[b]).max(Z[c]).max(Z[d]) as f64) < SEA - 5.0 {
                    continue;
                }
                if D[a].max(D[b]).max(D[c]).max(D[d]) < 900.0 {
                    continue;
                }
                for k in [a, b, c, d] {
                    if pakai[k] < 0 {
                        pakai[k] = m;
                        m += 1;
                    }
                }
                let e = (Z[a] as f64 - Z[d] as f64).abs() < (Z[b] as f64 - Z[c] as f64).abs();
                let q = |k: usize| pakai[k] as u32;
                I.extend(if e { [q(a), q(b), q(d), q(a), q(d), q(c)] } else { [q(a), q(b), q(c), q(b), q(d), q(c)] });
            }
        }
        let mut f = Lit::new(m as usize);
        for k in 0..n {
            if pakai[k] < 0 {
                continue;
            }
            let v = pakai[k] as usize;
            let (i, j) = (k % nx, k / nx);
            let (a, b) = (i.saturating_sub(1), (nx - 1).min(i + 1));
            let (c, d) = (j.saturating_sub(1), (ny - 1).min(j + 1));
            let Zf = |j: usize, i: usize| Z[j * nx + i] as f64;
            let sx = (Zf(j, b) - Zf(j, a)) / (AX[b] - AX[a]);
            let sy = (Zf(d, i) - Zf(c, i)) / (AY[d] - AY[c]);
            let g = hypot(&[sx, sy, 1.0]);
            let N = [-sx / g, -sy / g, 1.0 / g];
            let (x, y, z) = (AX[i], AY[j], Z[k] as f64);
            let steep = hypot(&[sx, sy]);
            let cv = (Zf(j, b) + Zf(j, a) + Zf(d, i) + Zf(c, i) - 4.0 * z) / ((AX[b] - AX[a]) * 0.5);
            let gully = clamp(0.55 - Ri[k] as f64 * 0.95 + cv * 0.9, -0.3, 0.6);
            let turn = -(N[0] * G.sun[0] + N[1] * G.sun[1]);
            let grow = clamp(0.34 + gully + turn * 0.55 + gn(x / 260.0, y / 260.0, 51) * 0.18 - sst(0.95, 1.4, steep) * 0.5, 0.0, 1.0);
            let rock =
                clamp(sst(0.62, 1.15, steep) * 0.85 + sst(3.0, 14.0, z - SEA) * sst(40.0, 14.0, z - SEA) * sst(0.35, 0.8, steep) * 0.6, 0.0, 1.0);
            f.f(v, [x, y, z, N[0], N[1], N[2], z - SEA, grow, 5.0, rock]);
            let e = soft(open, N[0], N[1], N[2]);
            let ao = clamp(1.0 - max(0.0, cv) * 1.6, 0.45, 1.0);
            f.l(v, e.map(|e| e * ao), G.sun_at(x, y, z + (if G.inside(&G.G1, x, y) { 0.0 } else { 12.0 })));
        }
        self.simpan("far", f, &I, None);
    }
    /// A mesh whose light is worked out corner by corner.
    fn terangi(&mut self, name: &str, q: &Mesh, light: impl Fn(&Self, &[f64; 10]) -> V3, sun: impl Fn(&Self, &[f64; 10]) -> f64) {
        let n = q.n();
        let mut f = Lit::new(n);
        for i in 0..n {
            let v = baris(q, i);
            f.f(i, v);
            f.l(i, light(self, &v), sun(self, &v));
        }
        self.simpan(name, f, &q.i.borrow(), None);
    }
    // ---------- the bridges, the ground below them and the water that runs through
    fn jembatan(&mut self, open: &[f32; 27]) {
        let (m, bed) = bridges(&self.path, &self.land);
        let by = |b: &Self, v: &[f64; 10]| {
            let q = b.land.locate(v[0], v[1]);
            b.G.at(q.s, clamp(q.u, -9.0, 9.0), v[3], v[4], v[5])
        };
        let deck = |b: &Self, v: &[f64; 10]| b.path.at(b.land.locate(v[0], v[1]).s).z;
        // the light was taken at the height of the ground beside the bridge. below the deck there is less of it, over the deck more
        self.terangi(
            "jembatan",
            &m,
            |b, v| {
                let e = by(b, v);
                let k = if v[2] > deck(b, v) - 0.2 {
                    1.12
                } else if v[5] < -0.4 {
                    0.34
                } else {
                    0.7
                };
                e.map(|x| x * k)
            },
            |b, v| b.G.sun_at(v[0], v[1], v[2] + (if v[2] > deck(b, v) - 0.4 { 0.6 } else { 0.0 })),
        );
        self.terangi("bed", &bed, |b, v| by(b, v).map(|x| x * 0.4), |_, _| 0.0);
        self.terangi("sungai", &water(), |_, _| soft(open, 0.0, 0.0, 1.0), |b, v| b.G.sun_at(v[0], v[1], v[2] + 0.4));
    }
    fn laut(&mut self, open: &[f32; 27], stacks: &[[f64; 4]]) {
        // rocks in the surf
        let m = Mesh::new();
        for (i, &[x, y, r, h]) in stacks.iter().enumerate() {
            stack(x, y, r, h, i as f64 + 1.0, &m);
        }
        m.smooth(1e4);
        self.terangi("stacks", &m, |_, v| soft(open, v[3], v[4], v[5]), |_, _| 1.0);
        self.WJ.stacks = stacks.to_vec();
        let m = Mesh::new();
        let (na, nr) = (48, 26);
        let O = run().middle;
        for j in 0..=nr {
            let r = if j != 0 { 18.0 * pow(42000.0 / 18.0, (j as f64 - 1.0) / (nr as f64 - 1.0)) } else { 0.0 };
            for i in 0..na {
                let a = (i as f64 / na as f64) * TAU;
                m.add([O[0] + sin(a) * r, O[1] + cos(a) * r, SEA - (r * r) / 12742000.0], [0.0, 0.0, 1.0], [0.0, 0.0, 4.0, 1.0]);
            }
        }
        for j in 0..nr {
            for i in 0..na {
                let a = j * na + i;
                let b = j * na + ((i + 1) % na);
                m.quad(a, a + na, b + na, b);
            }
        }
        let e = soft(open, 0.0, 0.0, 1.0);
        self.terangi("sea", &m, |_, _| e, |_, _| 1.0);
    }
    // ---------- cliffs first: they keep the plants off
    fn tebing(&mut self, k: &'static str, l: &[[f64; 4]], C: &(Mesh, Vec<f64>), D: &(Mesh, Vec<f64>), taken: &mut Vec<[f64; 4]>) {
        let (path, land) = (self.path.clone(), self.land.clone());
        let n = l.len();
        let mut f: Vec<u32> = Vec::with_capacity(n * 7);
        let each = C.0.n() + D.0.n();
        let mut lb: Vec<u16> = Vec::with_capacity(each * n * 4);
        let V = C.0.v.borrow();
        let wide = V.iter().step_by(10).copied().fold(f64::NEG_INFINITY, max);
        let deep = V.iter().skip(1).step_by(10).copied().fold(0.0, max);
        for &[s, u0, z, lead] in l {
            let p = path.at(s);
            let sg = sign(u0);
            let (ch, sh) = (cos(p.h), sin(p.h));
            let mut u = u0;
            for _ in 0..4 {
                let mut lo = 99.0;
                let x = p.x + ch * u;
                let y = p.y - sh * u;
                for v in (0..C.0.n()).step_by(41) {
                    let a = v * 10;
                    if V[a + 2] * z < 0.4 || V[a + 2] * z > 5.0 {
                        continue;
                    }
                    let X = x + (V[a + 1] * ch - V[a] * sh) * z * sg;
                    let Y = y - (V[a] * ch + V[a + 1] * sh) * z * sg;
                    let q = land.locate(X, Y);
                    if q.u * sg < lo {
                        lo = q.u * sg;
                    }
                }
                if lo > 90.0 {
                    break;
                }
                u += (lead - lo) * sg;
            }
            let t = atan2(-cos(p.h) * sg, -sin(p.h) * sg);
            let x = p.x + cos(p.h) * u;
            let y = p.y - sin(p.h) * u;
            let foot = min(land.h(x, y), land.h(x - cos(p.h) * z * sg, y + sin(p.h) * z * sg));
            let T = (((t / TAU) % 1.0) + 1.0) % 1.0;
            let tq = round(T * 256.0) as u32 & 255;
            let th = (tq as f64 / 255.0) * TAU;
            let (cc, qq) = (cos(th), sin(th));
            f.extend([x, y, foot - 0.15, z].map(|v| (v as f32).to_bits()));
            f.push(tq | ((self.R.r() * 256.0).floor() as u32) << 8 | 255 << 16 | 128 << 24);
            f.extend([0, 0]);
            let [a, b] = if sg > 0.0 { [u - 1.1 * z, u + deep * z * 0.62] } else { [u - deep * z * 0.62, u + 1.1 * z] };
            taken.push([s - wide * z * 0.82, s + wide * z * 0.82, a, b]);
            for (m, occ) in [C, D] {
                let V = m.v.borrow();
                for v in 0..m.n() {
                    let a = v * 10;
                    let X = x + (V[a] * cc - V[a + 1] * qq) * z;
                    let Y = y + (V[a] * qq + V[a + 1] * cc) * z;
                    let Z = foot - 0.15 + V[a + 2] * z;
                    let nx = V[a + 3] * cc - V[a + 4] * qq;
                    let ny = V[a + 3] * qq + V[a + 4] * cc;
                    let e = self.G.at(s, u - 1.5 * sg, nx, ny, V[a + 5]);
                    let w = occ[v] * (0.55 + 0.45 * sst(0.0, 2.2, V[a + 2] * z));
                    let sun = self.G.sun_at(X, Y, max(Z, land.by(s, u, X, Y) + 0.05));
                    lb.extend([half(e[0] * w), half(e[1] * w), half(e[2] * w), half(sun)]);
                }
            }
        }
        let off = self.W.put(&f);
        let loff = self.W.put(&lb);
        self.WJ.cliff.push((
            k.to_string(),
            Tebing {
                off,
                n,
                loff,
                llen: lb.len() * 2,
                at: (0..n).map(|i| (i * each * 8) as u32).collect(),
                s: l.iter().map(|q| q[0]).collect(),
                w: wide,
            },
        ));
    }
    // ---------- scrub and trees on the hills, as pictures
    fn bukit(&mut self, open: &[f32; 27]) {
        let (path, land) = (self.path.clone(), self.land.clone());
        let nama = |awal: &str| self.WJ.mesh.iter().map(|q| q.0.clone()).filter(|k| k.starts_with(awal)).collect::<Vec<_>>();
        let (ks, kt) = (nama("far_shrub"), nama("far_tree"));
        let K: Vec<String> = self.WJ.mesh.iter().map(|q| q.0.clone()).filter(|k| k.starts_with("far_tree") || k.starts_with("far_shrub")).collect();
        let mut spots: Vec<Vec<Titik>> = vec![vec![]; K.len()];
        let want = 26000;
        let (mut got, mut tries) = (0, 0);
        let R = &self.R;
        while got < want && tries < want * 6 {
            tries += 1;
            let s = R.r() * (path.len - 1.0);
            let sea = R.r() < 0.22;
            let d = if sea { mix(26.0, 230.0, R.r() * R.r()) } else { 38.0 * pow(1500.0 / 38.0, pow(R.r(), 0.85)) };
            let p = path.at(s);
            let a = p.h + (if sea { -PI / 2.0 } else { PI / 2.0 }) + (R.r() - 0.5) * 1.7;
            let x = p.x + sin(a) * d;
            let y = p.y + cos(a) * d;
            let q = land.locate(x, y);
            if !q.beyond && q.d < (if q.u > 0.0 { 34.0 } else { 22.0 }) {
                continue;
            }
            let z = land.h(x, y);
            if z < SEA + 7.0 {
                continue;
            }
            let e = 6.0;
            let sl = hypot(&[land.h(x + e, y) - z, land.h(x, y + e) - z]) / e;
            if sl > 1.15 {
                continue;
            }
            let den = gf(x / 60.0, y / 60.0, 3, 95) + 0.55 * gn(x / 210.0, y / 210.0, 97) - 0.35 * (land.ridge.get() - 0.5);
            if R.r() > sst(-0.35, 0.4, den) {
                continue;
            }
            let tree = R.r() < 0.2 * sst(-0.05, 0.5, den) * (if sl < 0.8 { 1.4 } else { 0.4 });
            let list = if tree { &kt } else { &ks };
            let kind = &list[(R.r() * list.len() as f64).floor() as usize];
            let size = if tree { mix(0.55, 1.1, R.r()) } else { mix(0.7, 3.4, pow(R.r(), 1.4)) };
            spots[K.iter().position(|k| k == kind).unwrap()].push(Titik {
                x,
                y,
                z: z - 0.15 * size,
                k: size,
                v: self.G.sun_at(x, y, z + 1.2),
                l: soft(open, 0.0, 0.0, 1.0),
                ..Default::default()
            });
            got += 1;
        }
        for (k, l) in K.iter().zip(spots) {
            self.set(k, l, true);
        }
    }
    // ---------- the light a passer-by gets, and what the road mirrors
    fn cahaya(&mut self) {
        let u = [-3.6, -1.2, 1.2, 3.6];
        let n = (self.path.len / 3.0).ceil() as usize + 1;
        const D: [V3; 6] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];
        let mut o: Vec<u32> = Vec::with_capacity(n * 2 * 4 * 6);
        for i in 0..n {
            for h in 0..2 {
                for uj in u {
                    for k in 0..6 {
                        let c = self.G.at(min(i as f64 * 3.0, self.path.len - 1.0), uj, D[k][0], D[k][1], D[k][2]);
                        let low = if h != 0 {
                            1.0
                        } else if k == 5 {
                            0.8
                        } else {
                            0.93
                        };
                        o.push(e9(c[0] * low, c[1] * low, c[2] * low));
                    }
                }
            }
        }
        self.WJ.probes = Cahaya { ds: 3.0, n, u, h: [0.22, 1.25], off: self.W.put(&o), len: o.len() * 4 };
    }
    /// How deep the water is near the shore, 8 km square round (1500,1500), two metres of the map to a hundredth.
    fn pantai(&mut self) {
        const N: usize = 1024;
        const M: usize = 321;
        let mut D = vec![1e4f32; N * N];
        let px = 8000.0 / N as f64;
        let cx = 8000.0 / (M as f64 - 1.0);
        let mut H = vec![0f32; M * M];
        for j in 0..M {
            for i in 0..M {
                H[j * M + i] = self.land.wide(i as f64 * cx - 2500.0, j as f64 * cx - 2500.0) as f32;
            }
        }
        for j in 0..N {
            for i in 0..N {
                let nf = N as f64;
                let x = ((i as f64 + 0.5) / nf) * 8000.0 - 2500.0;
                let y = ((j as f64 + 0.5) / nf) * 8000.0 - 2500.0;
                let a = ((i as f64 + 0.5) / nf) * (M as f64 - 1.0);
                let b = ((j as f64 + 0.5) / nf) * (M as f64 - 1.0);
                let (ia, ib) = (a as usize, b as usize);
                let (fa, fb) = (a - ia as f64, b - ib as f64);
                let o = ib * M + ia;
                let h = |k: usize| H[k] as f64;
                if (h(o) * (1.0 - fa) + h(o + 1) * fa) * (1.0 - fb) + (h(o + M) * (1.0 - fa) + h(o + M + 1) * fa) * fb > SEA - 0.5
                    || self.WJ.stacks.iter().any(|q| hypot(&[q[0] - x, q[1] - y]) < q[2] * 1.05)
                {
                    D[j * N + i] = 0.0;
                }
            }
        }
        let mut pass = |urutan: &[usize], L: [(i32, i32, f64); 4]| {
            for &j in urutan {
                for &i in urutan {
                    let k = j * N + i;
                    let mut d = D[k] as f64;
                    for (u, v, l) in L {
                        let (p, q) = (i as i32 + u, j as i32 + v);
                        if p < 0 || q < 0 || p >= N as i32 || q >= N as i32 {
                            continue;
                        }
                        d = min(d, D[q as usize * N + p as usize] as f64 + l);
                    }
                    D[k] = d as f32;
                }
            }
        };
        let q = std::f64::consts::SQRT_2;
        let maju: Vec<usize> = (0..N).collect();
        let mundur: Vec<usize> = (0..N).rev().collect();
        pass(&maju, [(-1, 0, 1.0), (0, -1, 1.0), (-1, -1, q), (1, -1, q)]);
        pass(&mundur, [(1, 0, 1.0), (0, 1, 1.0), (1, 1, q), (-1, 1, q)]);
        let o: Vec<u8> = D.iter().map(|&d| clamp(round(((d as f64 * px) / 200.0) * 255.0), 0.0, 255.0) as u8).collect();
        self.WJ.shore = (self.W.put(&o), N);
    }
}
/// How grass and scrub gather: drifts of every size, bare earth between.
fn drift(x: f64, y: f64) -> f64 {
    gf(x / 11.0, y / 11.0, 4, 61) * 0.8 + gf(x / 43.0, y / 43.0, 2, 67) * 0.7
}
/// Columns of ground that widen away from the road.
fn cols(n: usize, r: f64) -> Vec<f64> {
    let (mut u, mut d) = (4.07, 0.2);
    (0..n)
        .map(|_| {
            let v = u;
            u += d;
            d *= r;
            v
        })
        .collect()
}
fn tata(path: &Rc<Path>, land: &Land) -> Denah {
    layout(path, land, dice(915))
}
/// The rocks in the sea alone, as raise() sets them.
pub fn karang() -> Vec<[f64; 4]> {
    let path = Rc::new(Path::new());
    tata(&path, &Land::new(path.clone())).stacks
}
pub fn raise(sky: &[u8], mut say: impl FnMut(&str)) -> Hasil {
    let path = Rc::new(Path::new());
    say("Shaping the land");
    let land = Rc::new(Land::new(path.clone()));
    let denah = tata(&path, &land);
    let mut G = Glow::new(land.clone(), sky);
    G.rasters();
    say("Following the light");
    G.strip(&path, 5.0, &UL);
    let mut W = Store::berpeti(1 << 24);
    let mut P = Store::new(1 << 23);
    let WJ = Dunia {
        ns: (path.len / 20.0).ceil() as usize + 1,
        sun: G.sun,
        sunE: G.sunE,
        Es: crate::build::glow::ES,
        sky: W.put(sky),
        ..Default::default()
    };
    let mut PJ: Vec<(String, Letak)> = vec![];
    let mut b = Bangun { path: path.clone(), land: land.clone(), G, R: dice(4711), W, WJ, rows: vec![] };
    say("Laying the road");
    b.jalan();
    say("Laying the ground");
    b.tanah("terrR", 1.0, cols(55, 1.045), 0.6);
    b.tanah("terrL", -1.0, cols(60, 1.066), 0.6);
    say("Raising the mountains");
    let open = b.G.open();
    b.gunung(&open);
    b.jembatan(&open);
    b.laut(&open, &denah.stacks);
    // ---------- shapes that are set down many times
    say("Breaking stone");
    {
        let biasa = Batu::default();
        for (k, seed, N, size, o) in [
            ("boulA", 11, [16, 8, 4], [1.26, 0.8, 0.98], Batu { layer: 0.0, tile: 1.5, rough: 0.13, cuts: 13, ..biasa }),
            ("boulB", 23, [12, 7, 4], [1.2, 1.45, 1.42], Batu { layer: 1.0, tile: 1.6, rough: 0.15, cuts: 16, ..biasa }),
            ("rockA", 31, [8, 5, 2], [0.19, 0.27, 0.25], Batu { layer: 2.0, tile: 0.9, ..biasa }),
            ("rockB", 47, [8, 5, 2], [0.24, 0.2, 0.21], Batu { layer: 0.0, tile: 0.8, ..biasa }),
            ("stoneA", 53, [5, 3, 1], [0.11, 0.1, 0.13], Batu { layer: 3.0, tile: 0.6, ..biasa }),
            ("stoneB", 61, [5, 3, 1], [0.11, 0.08, 0.08], Batu { layer: 2.0, tile: 0.6, ..biasa }),
            ("stoneC", 71, [5, 3, 1], [0.1, 0.1, 0.1], Batu { layer: 3.0, tile: 0.6, ..biasa }),
        ] {
            for (i, n) in N.into_iter().enumerate() {
                PJ.push((crate::build::model::nama(k, i), P.mesh(&stone(seed, n, size, o))));
            }
        }
    }
    let mut occl: Vec<(&str, [(Mesh, Vec<f64>); 2])> = vec![];
    for (k, seed, w, h, d, nx, nz, ly) in [
        ("cliffA", 5, 5.7, 8.9, 4.2, 120, 84, 1.0),
        ("cliffD", 9, 6.2, 10.4, 4.6, 126, 92, 0.0),
        ("cliffB", 14, 9.5, 8.0, 5.4, 176, 84, 2.0),
        ("cliffC", 21, 13.5, 8.9, 6.4, 216, 90, 1.0),
        ("faceA", 27, 2.5, 3.6, 1.9, 60, 44, 0.0),
        ("faceB", 33, 1.7, 2.9, 1.4, 46, 40, 2.0),
    ] {
        let q = [0, 1].map(|l| cliff(seed, w, h, d, nx >> l, nz >> l, ly, 3.6));
        for l in 0..2 {
            PJ.push((crate::build::model::nama(k, l), P.mesh(&q[l].0)));
        }
        occl.push((k, q));
    }
    say("Growing the plants");
    let mut own = |k: &str, m: Mesh| {
        let q = b.W.mesh(&m);
        put(&mut b.WJ.mesh, k, q.into());
    };
    plants(&mut own);
    props(&mut own);
    say("Setting the scene");
    let plan = rencana(&path, &land);
    let mut taken = plan.taken.clone();
    for (k, l) in &denah.cliffs {
        let q = &occl.iter().find(|q| q.0 == *k).unwrap().1;
        b.tebing(k, l, &q[0], &q[1], &mut taken);
    }
    for (s, u, _) in PARCELS {
        let [a, c] = if u > 0.0 { [4.0, 15.0] } else { [-15.0, -4.0] };
        taken.push([s - 5.6, s + 5.6, a, c]);
    }
    for [s, side, w, half] in YARDS {
        let [a, c] = if side > 0.0 { [4.0, 6.0 + w] } else { [-6.0 - w, -4.0] };
        taken.push([s - half, s + half, a, c]);
    }
    taken.extend(BRIDGES.map(|[a, b]| [a - 4.0, b + 4.0, -5.6, 5.6]));
    taken.extend(DRAINS.map(|[a, b]| [a, b, 4.0, 5.14]));
    b.rows = vec![vec![]; (path.len / 10.0).ceil() as usize + 1];
    for q in taken {
        let a = max(0.0, ((q[0] - 2.0) / 10.0).floor()) as usize;
        let c = min(b.rows.len() as f64 - 1.0, ((q[1] + 2.0) / 10.0).floor());
        for i in a..(c + 1.0).max(0.0) as usize {
            b.rows[i].push(q);
        }
    }
    // the plants of the verge
    let biasa = Tabur { gate: SELALU, dz: 0.0, lean: 0.0, clear: 0.2, least: 6.0 };
    let grass = |b: f64| move |_: f64, u: f64, x: f64, y: f64| sst(b - 0.28, b + 0.3, drift(x, y) + (if u.abs() < 5.0 { -0.15 } else { 0.05 }) + 0.0);
    let w = [3.0, 22.0, 33.0, 100.0, 87.0, 51.0, 17.0, 8.0, 14.0, 53.0, 83.0, 181.0, 127.0, 128.0, 89.0, 20.0];
    b.scatter("gA", 81000.0, w, [0.29, 1.81, 1.15], Tabur { gate: &grass(-0.12), ..biasa });
    let w = [7.0, 37.0, 39.0, 111.0, 97.0, 57.0, 17.0, 2.0, 14.0, 49.0, 80.0, 142.0, 99.0, 128.0, 115.0, 25.0];
    b.scatter("gB", 52500.0, w, [0.29, 1.83, 1.1], Tabur { gate: &grass(0.0), ..biasa });
    let w = [5.0, 22.0, 23.0, 80.0, 70.0, 116.0, 78.0, 26.0, 71.0, 101.0, 82.0, 113.0, 83.0, 79.0, 51.0, 10.0];
    b.scatter("gC", 23000.0, w, [0.4, 1.78, 1.0], Tabur { gate: &grass(-0.3), ..biasa });
    let w = [5.0, 26.0, 30.0, 90.0, 83.0, 84.0, 51.0, 30.0, 60.0, 92.0, 83.0, 117.0, 73.0, 91.0, 74.0, 10.0];
    b.scatter("gD", 8600.0, w, [0.3, 1.76, 1.0], Tabur { gate: &|_, _, x, y| sst(0.05, 0.35, gf(x / 7.0 + 9.0, y / 7.0, 3, 71)), ..biasa });
    let w = [0.0, 9.0, 19.0, 48.0, 51.0, 63.0, 16.0, 0.0, 14.0, 100.0, 115.0, 180.0, 279.0, 84.0, 20.0, 0.0];
    b.scatter("gE", 5700.0, w, [0.28, 1.54, 1.0], Tabur { gate: &grass(0.05), ..biasa });
    // the slope is asked for while the world is written to: a view of its own
    let lereng = {
        let (path, land) = (path.clone(), land.clone());
        move |s: f64, u: f64| {
            let z = |u: f64| {
                let p = path.at(s);
                land.by(s, u, p.x + cos(p.h) * u, p.y - sin(p.h) * u)
            };
            let e = 0.7;
            let (a, b) = (z(u - e), z(u + e));
            (b - a).abs() / (2.0 * e)
        }
    };
    let steep = |a: f64, b: f64| {
        let lereng = &lereng;
        move |s: f64, u: f64, _: f64, _: f64| sst(a, b, lereng(s, u))
    };
    let semak = Tabur { clear: 0.0, ..biasa };
    b.strips(
        "shrub",
        &["shrub1", "shrub2", "shrub3", "shrub4", "shrub5", "shrub6"],
        [0.3, 1.35, 0.9],
        Tabur { dz: -0.05, lean: 16.0, clear: 0.6, ..semak },
    );
    b.strips(
        "tree",
        &["tree1", "tree2", "tree3", "tree4", "tree5"],
        [0.55, 1.35, 1.2],
        Tabur { gate: &|s, u, _, _| if lereng(s, u) < 1.0 { 1.0 } else { 0.2 }, dz: -0.12, lean: 12.0, clear: 1.6, least: 7.0 },
    );
    let w = [100.0, 55.0, 50.0, 9.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 30.0, 96.0, 233.0, 283.0, 110.0, 40.0];
    b.scatter("boulA", 219.0, w, [0.16, 1.6, 1.1], Tabur { dz: -0.12, gate: &steep(-0.2, 0.35), ..biasa });
    b.scatter("boulB", 202.0, w, [0.16, 1.5, 1.1], Tabur { dz: -0.14, gate: &steep(-0.2, 0.35), ..biasa });
    let w = [0.0, 30.0, 41.0, 77.0, 61.0, 60.0, 20.0, 0.0, 30.0, 107.0, 281.0, 199.0, 105.0, 40.0, 0.0, 0.0];
    for k in ["rockA", "rockB"] {
        b.scatter(k, 1180.0, w, [0.35, 1.8, 1.3], Tabur { dz: -0.05, ..biasa });
    }
    let w = [0.0, 0.0, 0.0, 9.0, 42.0, 62.0, 180.0, 110.0, 200.0, 109.0, 109.0, 60.0, 48.0, 0.0, 0.0, 0.0];
    for k in ["stoneA", "stoneB", "stoneC"] {
        b.scatter(k, 6800.0, w, [0.3, 2.4, 1.5], Tabur { dz: -0.02, clear: -0.4, ..biasa });
    }
    b.strips("crag", &["cragA", "cragB"], [0.55, 3.59, 1.1], Tabur { dz: -0.3, gate: &steep(0.1, 0.5), clear: -1.0, ..semak });
    let w = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 35.0, 170.0, 175.0, 443.0, 176.0];
    for k in ["bitA", "bitB"] {
        b.scatter(k, 1050.0, w, [0.12, 0.85, 1.1], Tabur { dz: -0.1, gate: &steep(0.15, 0.5), ..biasa });
    }
    // poles with their wires, signs, arrow boards, the sails at the finish
    let square = |b: &Bangun, s: f64, u: f64, o: Lain| b.near(s, u, 1.0, Some(-b.path.at(s).h), -0.02, o);
    let [from, every, u] = POLES;
    let pole: Vec<Titik> = (0..((path.len - from) / every).floor() as usize + 1)
        .map(|i| {
            let lean = Some(128.0 + round((b.R.r() - 0.5) * 3.0));
            square(&b, from + i as f64 * every, u, Lain { lean, ..Default::default() })
        })
        .collect();
    let kawat = b.W.mesh(&wires(&pole.iter().map(|q| Tiang { x: q.x, y: q.y, z: q.z, t: q.t }).collect::<Vec<_>>()));
    put(&mut b.WJ.mesh, "wires", kawat.into());
    put(&mut b.WJ.inst, "wires", Kawanan { off: 0, n: 1, bins: vec![], all: false });
    b.set("pole", pole, false);
    for (k, l) in [("signL", &denah.signL), ("signR", &denah.signR), ("chevL", &denah.chevL), ("chevR", &denah.chevR), ("flag", &denah.flag)] {
        let q = l.iter().map(|&[s, u]| square(&b, s, u, Lain::default())).collect();
        b.set(k, q, false);
    }
    // what people have made of the land: first all the places, then into the store
    let mut desa = vec![];
    jalur(&|s, u, k, t, dz, o| b.near(s, u, k, t, dz, o), &mut |k, l, all| desa.push((k.to_string(), l, all)), &path, &land, &plan);
    for (k, l, all) in desa {
        b.set(&k, l, all);
    }
    say("Planting the hills");
    b.bukit(&open);
    say("Catching the sky");
    b.cahaya();
    b.pantai();
    say("Done");
    Hasil { W: b.WJ, WB: b.W.selesai(), P: PJ, PB: P.selesai() }
}
