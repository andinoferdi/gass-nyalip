//! The still world, put on the graphics card: ground and road in blocks, everything that stands in it by kind, the big rocks one by one, and the bank below the road for those who fall down it.
use crate::build::kit::Letak;
use crate::build::model::{Sifat, daftar, nama};
use crate::build::raise::{Bentang, Dunia};
use crate::gpu::*;
use crate::halang::Halang;
use crate::math::*;
use crate::see::{Heap, Jarak, KATA, Kelompok, ROW, Sheet, balls, kelompok, round_about};
use crate::tapak::{berbentuk, padat, pasang, pita, tapak};
use crate::tumble::Batang;
use crate::web::Hasil;
use crate::world::{Path, crown, place, run};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use web_sys::GpuBuffer;
use web_sys::gpu_buffer_usage as BU;

pub const DISTANT_STRIDE: usize = 6;

/// Everything the workers have made. The world, the single stones, and houses, people, vehicles and plants, each with the store it lies in.
pub struct Bahan {
    pub w: Dunia,
    pub wb: Gudang,
    pub batu: HashMap<String, Letak>,
    pub pb: Gudang,
    /// The meshes in the order they came, and where each name is in that list.
    mesh: Vec<(String, Bentang, Gudang)>,
    at: HashMap<String, usize>,
    /// How the page has to treat a thing.
    sifat: HashMap<String, Sifat>,
}
impl Bahan {
    pub fn new(w: Dunia, wb: Gudang, p: Vec<(String, Letak)>, pb: Gudang, parts: Vec<(Vec<(String, Letak)>, Gudang)>) -> Bahan {
        let mut o = Bahan {
            batu: p.into_iter().collect(),
            pb,
            mesh: vec![],
            at: HashMap::new(),
            sifat: daftar().into_iter().map(|q| (q.nama, q.sifat)).collect(),
            wb: wb.clone(),
            w: Dunia::default(),
        };
        let mut w = w;
        for (k, m) in std::mem::take(&mut w.mesh) {
            o.put(k, m, &wb);
        }
        for (l, b) in parts {
            for (k, m) in l {
                o.put(k, m.into(), &b);
            }
        }
        // living rock on the steep slopes: the same scans, much larger. both kinds take the first one: the second is a block with flat sides, and at this size its picture is drawn out to fur
        for x in ["A", "B"] {
            for l in 0..3 {
                let a = o.batu[&nama("boulA", l)];
                o.batu.insert(nama(&format!("crag{x}"), l), a);
                if l > 0 {
                    let a = o.batu[&nama(&format!("boul{x}"), l)];
                    o.batu.insert(nama(&format!("bit{x}"), l - 1), a);
                }
            }
        }
        o.w = w;
        o
    }
    /// Empties the stores.
    pub fn buang(&self) {
        self.mesh.iter().map(|q| &q.2).chain([&self.wb, &self.pb]).for_each(Gudang::buang);
    }
    fn put(&mut self, k: String, m: Bentang, b: &Gudang) {
        let q = (k.clone(), m, b.clone());
        match self.at.get(&k) {
            Some(&i) => self.mesh[i] = q,
            None => {
                self.at.insert(k, self.mesh.len());
                self.mesh.push(q);
            }
        }
    }
    pub fn mesh(&self, k: &str) -> Option<(&Bentang, &Gudang)> {
        self.at.get(k).map(|&i| (&self.mesh[i].1, &self.mesh[i].2))
    }
    pub fn geo(&self, kartu: &Kartu, k: &str) -> Hasil<Geo> {
        let (m, b) = self.mesh(k).unwrap_or_else(|| panic!("no mesh {k}"));
        kartu.geo(b, m.off, m.n, 40, m.ioff, m.ni)
    }
    pub fn geo_batu(&self, kartu: &Kartu, k: &str) -> Hasil<Geo> {
        let m = self.batu.get(k).unwrap_or_else(|| panic!("no stone {k}"));
        kartu.geo(&self.pb, m.off, m.n, 40, m.ioff, m.ni)
    }
    fn pts(&self, k: &str) -> Option<Vec<f32>> {
        self.mesh(k).map(|(m, b)| b.salin_f32(m.off, m.n * 10))
    }
    pub fn pts_batu(&self, k: &str) -> Option<Vec<f32>> {
        self.batu.get(k).map(|m| self.pb.salin_f32(m.off, m.n * 10))
    }
    /// Where each module of the guardrail stands.
    pub fn rails(&self) -> Vec<V3> {
        let Some((_, q)) = self.w.inst.iter().find(|q| q.0 == "pagar") else { return vec![] };
        self.wb.salin_f32(q.off, q.n * 7).chunks_exact(7).map(|f| [0, 1, 2].map(|i| f[i] as f64)).collect()
    }
    /// What a falling body can run into beside the road: trunks, poles, boulders as upright cylinders.
    pub fn things(&self) -> Vec<Batang> {
        const STAND: [(&str, &[f64]); 18] = [
            ("tree1", &[0.34, 6.0]),
            ("tree2", &[0.34, 5.0]),
            ("tree3", &[0.4, 2.0]),
            ("tree4", &[0.22, 7.0]),
            ("tree5", &[0.4, 9.0]),
            ("fir1", &[0.24, 14.0]),
            ("fir2", &[0.27, 17.0]),
            ("pole", &[0.15, 8.0]),
            ("signL", &[0.07, 2.6, 0.55]),
            ("signR", &[0.07, 2.6, 0.55]),
            ("chevL", &[0.07, 1.5, 0.42]),
            ("chevR", &[0.07, 1.5, 0.42]),
            ("boulA", &[0.72, 0.8]),
            ("boulB", &[0.95, 1.35]),
            ("blockA", &[0.62, 0.75]),
            ("blockB", &[0.8, 1.1]),
            ("blockC", &[0.62, 0.75]),
            ("blockD", &[0.8, 1.1]),
        ];
        let mut o = vec![];
        for (k, m, b) in &self.mesh {
            let solid = self.sifat.get(k).is_some_and(|s| s.tabrak.is_some()) || padat(k);
            let Some((_, q)) = self.w.inst.iter().find(|q| q.0 == *k).filter(|_| solid && berbentuk(k)) else { continue };
            let v: Vec<f64> = b.salin_f32(m.off, m.n * 10).into_iter().map(f64::from).collect();
            let kaki = tapak(&v, &b.salin_u32(m.ioff, m.ni), pita(k));
            for f in self.wb.salin_u32(q.off, q.n * 7).chunks_exact(7) {
                let [x, y, z, k] = [0, 1, 2, 3].map(|i| f32::from_bits(f[i]) as f64);
                o.extend(pasang(&kaki, [x, y, z], k, (f[4] & 255) as f64 / 256.0 * 2.0 * PI));
            }
        }
        let built = self.mesh.iter().filter(|q| !berbentuk(&q.0)).filter_map(|(k, ..)| Some((k.as_str(), self.sifat.get(k)?.tabrak?)));
        for (k, t) in built.chain(STAND) {
            let Some((_, q)) = self.w.inst.iter().find(|q| q.0 == k) else { continue };
            let (r, h, w) = (t[0], t[1], t.get(2));
            for f in self.wb.salin_f32(q.off, q.n * 7).chunks_exact(7) {
                let [x, y, z, c] = [0, 1, 2, 3].map(|i| f[i] as f64);
                if r * c > 0.12 || w.is_some() || r < 0.12 {
                    o.push([x, y, r * c, z + h * c, w.unwrap_or(&r) * c]);
                }
            }
        }
        o
    }
    /// How far a thing is drawn.
    fn reach(&self, k: &str) -> f64 {
        if let Some(s) = self.sifat.get(k).filter(|s| s.jauh > 0.0) {
            return s.jauh;
        }
        let on = |l: &[&str]| l.iter().any(|p| k.starts_with(p));
        match () {
            _ if rumput(k) => 150.0,
            _ if on(&["shrubB"]) => 230.0,
            _ if on(&["shrub"]) => 340.0,
            _ if on(&["bush"]) => 190.0,
            _ if on(&["bit"]) => 170.0,
            _ if on(&["stone", "chip"]) => 68.0,
            _ if on(&["rock", "shard"]) => 170.0,
            _ if on(&["sign", "chev", "pole", "tree", "fir"]) => 900.0,
            _ => 650.0,
        }
    }
    /// Metres ahead at which the plainer copies take over.
    fn lod(&self, k: &str) -> Option<&'static [f64]> {
        let on = |l: &[&str]| l.iter().any(|p| k.starts_with(p));
        Some(match () {
            _ if rumput(k) => &[16.0, 50.0],
            _ if on(&["shrub"]) => &[26.0, 82.0],
            _ if on(&["tree4"]) => &[82.0, 160.0],
            _ if on(&["tree", "fir"]) => &[52.0, 160.0],
            _ if on(&["boul", "block"]) => &[24.0, 80.0],
            _ if on(&["crag"]) => &[46.0, 130.0],
            _ if on(&["bit"]) => &[26.0],
            _ if on(&["rock", "shard"]) => &[13.0, 36.0],
            _ if on(&["stone", "chip"]) => &[7.0, 17.0],
            _ => return self.sifat.get(k).map(|s| s.lod),
        })
    }
}
/// How much sooner than the last of a kind the first of them are left out.
fn tipis(k: &str) -> f64 {
    let on = |l: &[&str]| l.iter().any(|p| k.starts_with(p));
    match () {
        _ if rumput(k) || on(&["stone", "chip", "ilalang", "padi", "jagung", "singkong"]) => 0.5,
        _ if on(&["bit", "bush", "shrub", "rock", "shard"]) => 0.35,
        _ => 0.1,
    }
}
/// How far the ground drawn with every so-manieth row lies from the true one at most, for every block of it.
fn selisih(v: &[f32], rows: usize, cols: usize, stride: usize) -> Vec<f64> {
    let at = |r: usize, c: usize| -> V3 { [0, 1, 2].map(|i| v[(r * cols + c) * 12 + i] as f64) };
    let block = ROW * stride;
    (0..(rows - 1).div_ceil(block))
        .map(|b| {
            let mut most = 0.0;
            for r in b * block..((b + 1) * block).min(rows - 1) {
                let a = r - r % stride;
                let e = (a + stride).min(rows - 1);
                let t = (r - a) as f64 / (e - a) as f64;
                for c in 0..cols {
                    let (p, q, x) = (at(a, c), at(e, c), at(r, c));
                    most = max(most, hypot(&[0, 1, 2].map(|i| mix(p[i], q[i], t) - x[i])));
                }
            }
            most
        })
        .collect()
}
/// Grass goes by g and a letter.
fn rumput(k: &str) -> bool {
    matches!(k.as_bytes(), [b'g', b'A'..=b'E'])
}

pub enum Potongan {
    Sheet(Sheet),
    Heap(Heap),
}
/// Everything of one kind.
pub struct Kawan {
    pub raw: Vec<u32>,
    pub ball: Vec<f32>,
    pub ni: usize,
    /// Those that stand together along the road.
    pub grup: Vec<Kelompok>,
    /// Far things that are drawn in one version and never left out for their distance, ready on the card.
    pub buf: Option<GpuBuffer>,
}
impl Kawan {
    /// bins: how many of them stand before every fourth metre. Five of those make a group; without them it is so many in a row.
    fn baru(raw: Vec<u32>, ball: impl Fn(&[u32]) -> Vec<f32>, bins: &[u32]) -> Kawan {
        let ball = ball(&raw);
        let ni = raw.len() / KATA;
        let mut ends: Vec<usize> = bins.iter().step_by(5).map(|&b| b as usize).collect();
        if bins.is_empty() {
            ends.extend((0..ni).step_by(24));
        }
        ends.push(ni);
        let grup = kelompok(&ball, ends);
        Kawan { raw, ball, ni, grup, buf: None }
    }
}
/// One thing to draw: a stretch of ground, or all things of a kind.
pub struct Benda {
    pub name: String,
    pub geo: Geo,
    pub cut: Option<Potongan>,
    /// The same ground with fewer rows, and for every block of it how far the two lie apart at most, in metres.
    pub distant: Option<(Sheet, GpuBuffer, Vec<f64>)>,
    pub inst: Option<Kawan>,
    /// Its versions from fine to plain, and how far each is drawn.
    pub lod: Vec<Geo>,
    pub jarak: Jarak,
    pub fs: &'static str,
    pub shadow: bool,
    pub near: bool,
    pub leaf: bool,
    /// Only for whoever falls off the outer edge.
    pub lee: bool,
    pub last: bool,
    /// Its pipelines, by their place in the order: the picture, the leaves cut out first, the wide shadow map and the fine one.
    pub p: usize,
    pub pz: Option<usize>,
    pub ps: usize,
    pub pn: usize,
}
impl Benda {
    fn new(name: &str, geo: Geo, fs: &'static str) -> Benda {
        Benda {
            name: name.into(),
            geo,
            cut: None,
            distant: None,
            inst: None,
            lod: vec![],
            jarak: Jarak::default(),
            fs,
            shadow: false,
            near: false,
            leaf: false,
            lee: false,
            last: false,
            p: 0,
            pz: None,
            ps: 0,
            pn: 0,
        }
    }
}
/// The corners of a big rock lie in rows. From far away every second, fourth or eighth of them is enough: the same corners with a shorter list. How far they lie apart then, and how far off the rock is at most, both in metres.
pub fn renggang(v: &[f32], index: &[u32], tiap: usize) -> Option<(Vec<u32>, [f64; 2])> {
    let n = v.len() / 10;
    let w = index.get(2)?.checked_sub(index[1])? as usize;
    if w < 2 || n % w != 0 || index.len() != (w - 1) * (n / w - 1) * 6 {
        return None;
    }
    let steps = |n: usize| -> Vec<usize> { (0..n - 1).step_by(tiap).chain([n - 1]).collect() };
    let (x, y) = (steps(w), steps(n / w));
    let at = |j: usize, i: usize| -> V3 { [0, 1, 2].map(|k| v[(j * w + i) * 10 + k] as f64) };
    let far = |a: V3, b: V3| hypot(&sub(a, b));
    let (mut o, mut wide, mut off) = (vec![], 0.0, 0.0);
    for q in y.windows(2) {
        for p in x.windows(2) {
            let [a, b, c, d] = [[q[0], p[0]], [q[0], p[1]], [q[1], p[1]], [q[1], p[0]]].map(|[j, i]| at(j, i));
            let id = |j: usize, i: usize| (j * w + i) as u32;
            o.extend([id(q[0], p[0]), id(q[0], p[1]), id(q[1], p[1]), id(q[0], p[0]), id(q[1], p[1]), id(q[1], p[0])]);
            wide = max(wide, max(far(a, b), far(a, d)));
            for j in q[0]..=q[1] {
                for i in p[0]..=p[1] {
                    let (s, t) = ((i - p[0]) as f64 / (p[1] - p[0]) as f64, (j - q[0]) as f64 / (q[1] - q[0]) as f64);
                    let m = [0, 1, 2].map(|k| mix(mix(a[k], b[k], s), mix(d[k], c[k], s), t));
                    off = max(off, far(m, at(j, i)));
                }
            }
        }
    }
    Some((o, [wide, off]))
}
/// One of the big rocks: every copy has its own light, so each is drawn by itself. Near and far version, and the far one with fewer and fewer corners; beside each whose light it wears.
pub struct Tebing {
    pub g: Rc<Vec<(Geo, usize)>>,
    /// For each of those with fewer corners how far they lie apart, and how far off it is.
    pub kasar: Rc<Vec<[f64; 2]>>,
    /// How many bytes of light each version has.
    pub nv: [u32; 2],
    pub raw: [u32; KATA],
    pub lb: Rc<GpuBuffer>,
    pub o: [f64; 4],
    pub at: [u32; 2],
}
pub struct Panggung {
    pub world: Vec<Benda>,
    pub cliffs: Vec<Tebing>,
    pub wires: Option<Geo>,
    pub halang: Halang,
}

fn acak1(x: f64, k: f64) -> f64 {
    let v = sin(x * k) * 43758.5453;
    v - v.floor()
}
/// Soft noise over a plane out of a rough one.
fn lembut(h: impl Fn(f64, f64) -> f64, x: f64, y: f64) -> f64 {
    let soft = |t: f64| t * t * (3.0 - 2.0 * t);
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (soft(x - i), soft(y - j));
    let m = |a: f64, b: f64, t: f64| a + (b - a) * t;
    m(m(h(i, j), h(i + 1.0, j), u), m(h(i, j + 1.0), h(i + 1.0, j + 1.0), u), v)
}
/// Earth and gravel spill over the rim of the asphalt in tongues, instead of ending along a ruler-straight line. How far one reaches at a place, and how high it is.
fn tongue(s: f64, sg: f64) -> V2 {
    let n1 = |x: f64| {
        let i = x.floor();
        let f = x - i;
        mix(acak1(i, 127.1), acak1(i + 1.0, 127.1), f * f * (3.0 - 2.0 * f))
    };
    let q = sg * 37.0;
    let n = 0.62 * n1(s * 0.31 + q) + 0.38 * n1(s * 0.93 + q * 2.0);
    let t = sst(0.36, 0.78, n);
    [0.03 + 0.34 * t, 0.012 + 0.05 * t * n1(s * 1.31 + q * 3.0)]
}
/// The first points of the ground are moved for the tongues, a few centimetres high and never as far as the wheels may go.
fn spill_ground(path: &Path, v: &mut [f32], rows: usize, cols: usize, sg: f64) {
    let at = |r: usize, c: usize| (r * cols + c) * 12;
    let get = |v: &[f32], o: usize| [v[o] as f64, v[o + 1] as f64, v[o + 2] as f64];
    for r in 0..rows {
        let s = v[at(r, 0) + 6] as f64;
        let [w, lip] = tongue(s, sg);
        for (c, u, z) in [(0, 4.07 - w, -0.022), (1, 4.24 - w * 0.62, lip), (2, 4.46 - w * 0.2, lip * 0.5 - 0.035)] {
            let o = at(r, c);
            let g = place(path, s, sg * u, crown(min(u, 4.1)) + z);
            if c == 2 && g[2] < v[o + 2] as f64 {
                continue;
            }
            for i in 0..3 {
                v[o + i] = g[i] as f32;
            }
            v[o + 7] = (sg * u) as f32;
        }
        for c in (0..3).rev() {
            let (o, q) = (at(r, c), at(r, c + 1));
            v[o + 8] = (v[q + 8] as f64 - hypot(&sub(get(v, o), get(v, q)))) as f32;
        }
    } // the pebbles keep their shape
    for r in 0..rows {
        for c in 0..4 {
            let a = sub(get(v, at((r + 1).min(rows - 1), c)), get(v, at(r.saturating_sub(1), c)));
            let b = sub(get(v, at(r, c + 1)), get(v, at(r, c.saturating_sub(1))));
            let mut n = nrm(cross(a, b));
            if n[2] < 0.0 {
                n = mul(n, -1.0);
            }
            for i in 0..3 {
                v[at(r, c) + 3 + i] = n[i] as f32;
            }
        }
    }
}
/// The far trees came in even sizes and even gaps. Now there are thickets with a few big crowns, low scrub around them, and clearings.
fn mixed(raw: &mut [u32]) {
    let h = |x: f64, y: f64| {
        let v = sin(x * 127.1 + y * 311.7) * 43758.5453;
        v - v.floor()
    };
    for f in raw.chunks_exact_mut(7) {
        let [x, y, z] = [0, 1, 3].map(|i| f32::from_bits(f[i]) as f64);
        let c = 0.65 * lembut(h, x / 140.0, y / 140.0) + 0.35 * lembut(h, x / 45.0 + 9.0, y / 45.0);
        let t = clamp((c - 0.4) / 0.22, 0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        f[3] = ((z * ((0.16 + 0.84 * t) * (0.52 + 1.25 * pow(h(x * 0.73, y * 0.91), 2.4)))) as f32).to_bits();
    }
}

struct Tumpah {
    data: Vec<u32>,
    bins: Vec<u32>,
}
/// Small stones and tufts of grass lie over the rim as well: copies of those on the verge, moved in to where the asphalt breaks off. They keep their light, and their place in the list, which runs along the road.
fn spill(b: &Bahan, path: &Path) -> HashMap<&'static str, Tumpah> {
    let mut o = HashMap::new();
    for (k, keep, lo, hi, z0, z1, dirt) in [
        ("stoneA", 0.8, 3.7, 4.2, 0.3, 0.8, false),
        ("stoneB", 0.8, 3.66, 4.2, 0.3, 0.75, false),
        ("stoneC", 0.8, 3.68, 4.2, 0.3, 0.75, false),
        ("gC", 0.45, 0.05, 0.34, 0.35, 0.62, true),
        ("gE", 0.45, 0.07, 0.34, 0.35, 0.6, true),
    ] {
        let Some((_, q)) = b.w.inst.iter().find(|q| q.0 == k) else { continue };
        let raw = b.wb.salin_u32(q.off, q.n * 7);
        let h = |x: f64| acak1(x, 91.7);
        let mut data: Vec<u32> = vec![];
        let mut from = vec![];
        let mut bin = 0;
        for (i, row) in raw.chunks_exact(7).enumerate() {
            while bin + 1 < q.bins.len() && q.bins[bin + 1] as usize <= i {
                bin += 1;
            }
            data.extend(row);
            from.push(i);
            let [x, y, _, size] = [0, 1, 2, 3].map(|j| f32::from_bits(row[j]) as f64);
            let mut s = bin as f64 * 4.0 + 2.0;
            let mut u = 0.0;
            for _ in 0..2 {
                let p = path.at(s);
                let (dx, dy) = (x - p.x, y - p.y);
                s = clamp(s + dx * sin(p.h) + dy * cos(p.h), 0.0, path.len - 2.0);
                u = dx * cos(p.h) - dy * sin(p.h);
            }
            let a = f64::abs(u);
            let n = i as f64;
            if a < 4.0 || a > 5.3 || h(n + 0.3) > keep {
                continue;
            }
            let [far, up] = if dirt { tongue(s, sign(u)) } else { [0.0, 0.0] };
            if dirt && far < 0.17 {
                continue; // grass stands in earth, so only where a tongue of it lies there, and behind its tip
            }
            let w = (if dirt { 4.07 - far } else { 0.0 }) + lo + (hi - lo) * pow(h(n + 0.7), 0.7);
            let c = size * (z0 + (z1 - z0) * h(n + 0.9));
            let t = place(path, s, sign(u) * w, crown(min(w, 4.1)) - 0.006 + up * 0.6);
            data.extend([t[0], t[1], t[2], c].map(|v| (v as f32).to_bits()));
            data.extend(&row[4..]);
            from.push(i);
        }
        let n = from.len();
        let mut at = vec![n as u32; q.n + 1];
        for j in (0..n).rev() {
            at[from[j]] = j as u32;
        }
        o.insert(k, Tumpah { data, bins: q.bins.iter().map(|&i| at[i as usize]).collect() });
    }
    o
}
/// Grass, bushes and stones on the bank: which kinds, how close together, from how many metres beside the road to how many, their sizes.
struct Tanam {
    kinds: &'static [&'static str],
    step: f64,
    lo: f64,
    hi: f64,
    chance: fn(f64, f64) -> f64,
    s0: f64,
    s1: f64,
}
/// Rough noise for the bank, a place and a use of it.
fn acak3(x: f64, y: f64, z: f64) -> f64 {
    let v = sin(x * 127.1 + y * 311.7 + z * 74.7) * 43758.5453;
    v - v.floor()
}
fn thick(s: f64, a: f64) -> f64 {
    lembut(|x, y| acak3(x, y, 0.0), s * 0.16, a * 0.16)
}
const BANK: [Tanam; 4] = [
    Tanam {
        kinds: &["gA", "gB", "gA", "gB", "gD", "gE"],
        step: 0.62,
        lo: 8.2,
        hi: 48.0,
        chance: |s, a| (0.18 + 0.72 * sst(0.3, 0.62, thick(s, a))) * mix(1.0, 0.55, sst(28.0, 46.0, a)),
        s0: 0.6,
        s1: 1.35,
    },
    Tanam {
        kinds: &["shrub1", "shrub2", "shrub3", "shrub4", "shrub5", "shrub6"],
        step: 3.4,
        lo: 8.5,
        hi: 50.0,
        chance: |s, a| 0.1 + 0.55 * sst(0.35, 0.7, thick(s + 40.0, a)),
        s0: 0.6,
        s1: 1.5,
    },
    Tanam {
        kinds: &["stoneA", "stoneB", "stoneC"],
        step: 1.3,
        lo: 8.0,
        hi: 42.0,
        chance: |s, a| 0.12 + 0.5 * sst(0.5, 0.25, thick(s, a)),
        s0: 0.4,
        s1: 1.7,
    },
    Tanam { kinds: &["rockA", "rockB"], step: 4.3, lo: 9.0, hi: 46.0, chance: |_, _| 0.3, s0: 0.5, s1: 1.7 },
];

impl Panggung {
    pub fn new(kartu: &Kartu, b: &Bahan, path: &Path, skip: impl Fn(&str) -> bool) -> Hasil<Panggung> {
        let ([x0, x1], [y0, y1]) = [&path.X, &path.Y].map(|l| [l.iter().copied().fold(1e9, min), l.iter().copied().fold(-1e9, max)]).into();
        let mut o = Panggung { world: vec![], cliffs: vec![], wires: None, halang: Halang::new([x0, y0, x1, y1]) };
        let lee = o.ground(kartu, b, path)?;
        o.things(kartu, b, path, skip)?;
        if let Some((v, rows, cols, ds)) = lee {
            o.bank(kartu, b, path, &v, rows, cols, ds)?;
        }
        o.rocks(kartu, b)?;
        o.halang.siap();
        Ok(o)
    }
    /// Ground, road, walls and all that is there once. Hands back the ground on the outer side.
    fn ground(&mut self, kartu: &Kartu, b: &Bahan, path: &Path) -> Hasil<Option<(Vec<f32>, usize, usize, f64)>> {
        let mut outer = None;
        for (k, m, store) in &b.mesh {
            if m.stride != 48 {
                continue;
            }
            // ground and rock walls that run along the road
            let strip = matches!(k.as_str(), "terrL" | "terrR" | "rockL" | "rockR");
            let fs = match k.as_str() {
                "road" => "fsRoad",
                "far" | "stacks" | "bed" => "fsFar",
                "sea" => "fsSea",
                "tunnel" | "lamps" => "fsTun",
                _ if strip => "fsTerr",
                _ => "fsMisc",
            };
            let heap = matches!(k.as_str(), "far" | "stacks");
            let mut q = if m.grid.is_some() || heap {
                let mut v = store.salin_f32(m.off, m.n * 12);
                let (cut, index) = if let Some(g) = m.grid {
                    match k.as_str() {
                        "terrR" => spill_ground(path, &mut v, g.rows, g.cols, 1.0),
                        "terrL" => spill_ground(path, &mut v, g.rows, g.cols, -1.0),
                        _ => {}
                    }
                    let mut s = Sheet::new(g.rows, g.cols, g.flip, &v, 1);
                    let i = std::mem::take(&mut s.index);
                    (Potongan::Sheet(s), i)
                } else {
                    let mut h = Heap::new(&store.salin_u32(m.ioff, m.ni), &v, 12, run().middle);
                    let i = std::mem::take(&mut h.index);
                    (Potongan::Heap(h), i)
                };
                // what stands in front of the rest of the world. not the road: one can look through under a bridge
                if matches!(k.as_str(), "terrL" | "terrR" | "far") {
                    self.halang.tanah(&v, 12, &index);
                }
                let geo = Geo { vb: kartu.buf(&v, BU::VERTEX)?, ib: kartu.buf(&index, BU::INDEX)?, n: index.len() as u32 };
                let mut q = Benda::new(k, geo, fs);
                q.cut = Some(cut);
                if let Some(g) = m.grid {
                    let mut s = Sheet::new(g.rows, g.cols, g.flip, &v, DISTANT_STRIDE);
                    let i = std::mem::take(&mut s.index);
                    q.distant = Some((s, kartu.buf(&i, BU::INDEX)?, selisih(&v, g.rows, g.cols, DISTANT_STRIDE)));
                    if k == "terrL" {
                        outer = Some((v, g.rows, g.cols, g.ds));
                    }
                }
                q
            } else {
                Benda::new(k, kartu.geo(store, m.off, m.n, 48, m.ioff, m.ni)?, fs)
            };
            q.near = k == "jembatan";
            q.shadow = strip || q.near;
            self.world.push(q);
        }
        Ok(outer)
    }
    fn things(&mut self, kartu: &Kartu, b: &Bahan, path: &Path, skip: impl Fn(&str) -> bool) -> Hasil<()> {
        let spill = spill(b, path);
        for (k, q) in &b.w.inst {
            let k = k.as_str();
            if k == "wires" {
                self.wires = Some(b.geo(kartu, k)?);
                continue;
            }
            let own = b.mesh(k).is_some();
            let sifat = b.sifat.get(k).filter(|_| own);
            let over = spill.get(k);
            let raw = match over {
                Some(s) => s.data.clone(),
                None => {
                    let mut raw = b.wb.salin_u32(q.off, q.n * 7);
                    if q.all {
                        if sifat.is_none() {
                            mixed(&mut raw);
                        }
                        raw = round_about(&raw, run().middle);
                    }
                    raw
                }
            };
            let has = |l: &[&str]| l.iter().any(|p| k.contains(p));
            let begins = |l: &[&str]| l.iter().any(|p| k.starts_with(p));
            let st = b.lod(k);
            let shape = |k: &str| if own { b.pts(k) } else { b.pts_batu(k) };
            let shapes: Vec<Vec<f32>> = (0..if st.is_some() { 3 } else { 1 }).filter_map(|l| shape(&nama(k, l))).collect();
            let grass = if rumput(k) {
                Some(true)
            } else if k == "flag" {
                Some(false)
            } else {
                None
            };
            let leaf = begins(&["tree", "fir", "shrub"]);
            let geo = |k: &str| if own { b.geo(kartu, k) } else { b.geo_batu(kartu, k) };
            let fs = if own {
                if leaf {
                    "fsTree"
                } else if begins(&["far_"]) {
                    "fsFarT"
                } else if rumput(k) {
                    "fsLeaf"
                } else if begins(&["block", "shard", "chip"]) {
                    "fsRock"
                } else {
                    "fsMisc"
                }
            } else if round(shapes[0][9] as f64) == 6.0 {
                "fsProp"
            } else {
                "fsRock"
            };
            let mut o = Benda::new(k, geo(k)?, fs);
            o.shadow = !(rumput(k) || has(&["stone", "chip", "wires"]) || begins(&["far_"]));
            o.near = !(has(&["tree", "fir", "boul", "block", "crag", "pole", "car", "wires"]) || begins(&["far_"]));
            o.leaf = leaf;
            o.lod.push(o.geo.clone());
            if let Some(st) = st.filter(|_| own || b.batu.contains_key(&nama(k, 1))) {
                for i in 0..st.len() {
                    o.jarak.to.push(st[i]);
                    o.lod.push(geo(&nama(k, i + 1))?);
                }
            }
            o.jarak.to.push(b.reach(k));
            o.jarak.thin = tipis(k);
            let bins = over.map_or(&q.bins, |s| &s.bins);
            let mut i = Kawan::baru(raw, |raw| balls(raw, shapes.iter().map(|v| &v[..]), grass), if q.all { &[] } else { bins });
            if crate::warga::NAMA.contains(&k) {
                // they jump out of the way
                i.grup.iter_mut().for_each(|g| g.ball[3] += crate::warga::JAUH as f32);
            }
            if q.all && o.lod.len() == 1 {
                let ready: Vec<u32> = i.raw.chunks_exact(KATA).flat_map(|r| r.iter().copied().chain([1f32.to_bits()])).collect();
                i.buf = Some(kartu.buf(&ready, BU::VERTEX)?);
            }
            o.inst = Some(i);
            if !skip(k) {
                self.world.push(o);
            }
        }
        Ok(())
    }
    /// The bank below the road, which only somebody who falls off its outer edge sees from close by: grass, bushes and stones as beside the road, and earth where the land was left away. Drawn in such a fall and at no other time, but for the bushes: across a bend they stand out from the slope.
    fn bank(&mut self, kartu: &Kartu, b: &Bahan, path: &Path, v: &[f32], rows: usize, cols: usize, ds: f64) -> Hasil<()> {
        let at = |o: usize| v[o] as f64;
        // the corner of the ground before so many metres beside the road, and how far on to the next one
        let z = |r: usize, a: f64| {
            let mut c = 0;
            while c + 2 < cols && at((r * cols + c + 1) * 12 + 7).abs() < a {
                c += 1;
            }
            let o = (r * cols + c) * 12;
            let (u0, u1) = (at(o + 7).abs(), at(o + 19).abs());
            (o, clamp((a - u0) / max(1e-3, u1 - u0), 0.0, 1.0))
        };
        let cell = |x: f64, y: f64| (x / 2.2).floor() as i64 * 4096 + (y / 2.2).floor() as i64;
        let mut full = HashSet::new();
        for w in self.world.iter().filter(|w| rumput(&w.name) && w.name != "gE") {
            for f in w.inst.iter().flat_map(|q| q.raw.chunks_exact(7)) {
                full.insert(cell(f32::from_bits(f[0]) as f64, f32::from_bits(f[1]) as f64));
            }
        }
        for t in &BANK {
            let mut kinds: Vec<(&str, Vec<([f64; 7], usize)>)> = vec![];
            for q in t.kinds {
                if !kinds.iter().any(|k| k.0 == *q) {
                    kinds.push((q, vec![]));
                }
            }
            let mut s = t.step / 2.0;
            while s < rows as f64 * ds - 1.0 {
                let mut a = t.lo;
                while a < t.hi {
                    let h = {
                        let (i, j) = (round(s / t.step), round(a / t.step));
                        move |z: f64| acak3(i, j, z)
                    };
                    let S = s + (h(1.0) - 0.5) * t.step;
                    let A = a + (h(2.0) - 0.5) * t.step;
                    let r = clamp(round(S / ds), 0.0, rows as f64 - 1.0) as usize;
                    a += t.step;
                    if h(3.0) > (t.chance)(S, A) {
                        continue;
                    }
                    let (o, f) = z(r, A);
                    let x = mix(at(o), at(o + 12), f);
                    let y = mix(at(o + 1), at(o + 13), f);
                    if f == 1.0 || full.contains(&cell(x, y)) {
                        continue;
                    }
                    let kind = t.kinds[(h(4.0) * t.kinds.len() as f64).floor() as usize];
                    let row = [S, x, y, mix(at(o + 2), at(o + 14), f) - 0.02, mix(t.s0, t.s1, pow(h(5.0), 1.4)), h(6.0), h(7.0)];
                    if let Some(k) = kinds.iter_mut().find(|k| k.0 == kind) {
                        k.1.push((row, if f > 0.5 { o + 12 } else { o }));
                    }
                }
                s += t.step;
            }
            for (q, mut l) in kinds {
                let Some(w) = self.world.iter().find(|w| w.name == q) else { continue };
                if l.is_empty() {
                    continue;
                }
                l.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
                let mut raw = Vec::with_capacity(l.len() * 7);
                for (p, o) in &l {
                    raw.extend(p[1..5].iter().map(|&x| (x as f32).to_bits()));
                    raw.push((p[5] * 255.0) as u32 | ((p[6] * 255.0) as u32) << 8 | 255 << 16 | 128 << 24);
                    raw.extend([v[o + 10].to_bits(), v[o + 11].to_bits()]);
                }
                let own = b.mesh(q).is_some();
                let shapes: Vec<Vec<f32>> = (0..3).filter_map(|e| if own { b.pts(&nama(q, e)) } else { b.pts_batu(&nama(q, e)) }).collect();
                let bins: Vec<u32> = (1..=(path.len / 4.0) as usize + 1).map(|b| l.partition_point(|p| p.0[0] < b as f64 * 4.0) as u32).collect();
                let mut o = Benda::new(&format!("lee_{q}"), w.geo.clone(), w.fs);
                (o.lod, o.jarak, o.leaf, o.lee) = (w.lod.clone(), w.jarak.clone(), w.leaf, true);
                o.inst = Some(Kawan::baru(raw, |raw| balls(raw, shapes.iter().map(|v| &v[..]), rumput(q).then_some(true)), &bins));
                self.world.push(o);
            }
        }
        let mut e: Vec<f32> = Vec::with_capacity(rows * 24);
        for r in 0..rows {
            let o = (r * cols + cols - 1) * 12;
            let p = path.at(min(r as f64 * ds, path.len - 2.0));
            e.extend(&v[o..o + 12]);
            e.extend(&v[o..o + 12]);
            let q = (r * 2 + 1) * 12;
            for (i, d) in [(0, -cos(p.h) * 90.0), (1, sin(p.h) * 90.0), (2, -105.0), (7, -90.0), (8, -138.0)] {
                e[q + i] = (e[q + i] as f64 + d) as f32;
            }
        }
        let mut cut = Sheet::new(rows, 2, true, &e, 1);
        let i = std::mem::take(&mut cut.index);
        let geo = Geo { vb: kartu.buf(&e, BU::VERTEX)?, ib: kartu.buf(&i, BU::INDEX)?, n: i.len() as u32 };
        let mut o = Benda::new("lee_terrL", geo, "fsTerr");
        o.cut = Some(Potongan::Sheet(cut));
        self.world.push(o);
        Ok(())
    }
    fn rocks(&mut self, kartu: &Kartu, b: &Bahan) -> Hasil<()> {
        for (k, q) in &b.w.cliff {
            let far = nama(k, 1);
            let nv = [k, &far].map(|n| b.batu[n].n as u32 * 8);
            let shapes = [k, &far].map(|n| b.pts_batu(n).unwrap_or_default());
            let mut g = vec![(b.geo_batu(kartu, k)?, 0), (b.geo_batu(kartu, &far)?, 1)];
            let mut kasar = vec![];
            let m = &b.batu[&far];
            let index = b.pb.salin_u32(m.ioff, m.ni);
            for tiap in [2, 4, 8] {
                let Some((i, k)) = renggang(&shapes[1], &index, tiap) else { break };
                g.push((Geo { vb: g[1].0.vb.clone(), ib: kartu.buf(&i, BU::INDEX)?, n: i.len() as u32 }, 1));
                kasar.push(k);
            }
            let (g, kasar) = (Rc::new(g), Rc::new(kasar));
            let raw = b.wb.salin_u32(q.off, q.n * KATA);
            let ball = balls(&raw, shapes.iter().map(|v| &v[..]), None);
            let lb = Rc::new(kartu.buf_js(&b.wb.iris(q.loff, q.llen), BU::VERTEX)?);
            for i in 0..q.n {
                self.cliffs.push(Tebing {
                    g: g.clone(),
                    kasar: kasar.clone(),
                    nv,
                    raw: std::array::from_fn(|j| raw[i * KATA + j]),
                    lb: lb.clone(),
                    o: std::array::from_fn(|j| ball[i * 4 + j] as f64),
                    at: [q.at[i], q.at[i] + nv[0]],
                });
            }
        }
        Ok(())
    }
}
