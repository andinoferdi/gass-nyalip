//! Draws the still world into a picture or a shadow map, and keeps the two shadow maps that follow the ride.
use crate::gpu::*;
use crate::math::*;
use crate::panggung::{Benda, DISTANT_STRIDE, Kawan, Panggung, Potongan, Tebing};
use crate::see::See;
use crate::world::{Path, place, run};
use web_sys::{GpuBuffer, GpuIndexFormat, GpuRenderPassEncoder, GpuTextureView};

/// Half the width and height of the wide shadow map, then of the fine one, in metres; how many pixels they have.
pub const WH: f64 = 80.0;
pub const WV: f64 = 34.0;
pub const NH: f64 = 19.0;
pub const NV: f64 = 7.0;
pub const SW: f64 = 2048.0;

/// What is being drawn into.
#[derive(Clone, Copy, PartialEq)]
pub enum Untuk {
    Gambar,
    Dekat,
    Lebar,
}
/// Things of one mesh that were found to be in view, so that they need not be looked for again.
#[derive(Clone, Copy)]
pub struct Tumpuk<'a> {
    geo: &'a Geo,
    inst: &'a GpuBuffer,
    n: u32,
    at: u32,
}
/// One pass over the world.
pub struct Juru<'a> {
    pub k: &'a GpuRenderPassEncoder,
    pub see: &'a mut See,
    /// Where the things that see picks are copied to.
    pub vb: &'a GpuBuffer,
    pub tris: f64,
    /// Draw what is not in view as well: 1 things and cliffs, any number the ground.
    pub all: f64,
    /// Somebody is falling down the bank.
    pub lee: bool,
    pub kept: Option<Vec<Tumpuk<'a>>>,
}
pub fn mesh(k: &GpuRenderPassEncoder, g: &Geo) {
    k.set_vertex_buffer(0, Some(&g.vb));
    k.set_index_buffer(&g.ib, GpuIndexFormat::Uint32);
}
pub fn banyak(k: &GpuRenderPassEncoder, n: u32, times: u32, from: u32, first: u32) {
    k.draw_indexed_with_instance_count_and_first_index_and_base_vertex_and_first_instance(n, times, from, 0, first);
}
impl<'a> Juru<'a> {
    pub fn batch(&mut self, d: Tumpuk) {
        self.k.set_vertex_buffer(1, Some(d.inst));
        mesh(self.k, d.geo);
        banyak(self.k, d.geo.n, d.n, 0, d.at);
        self.tris += d.geo.n as f64 / 3.0 * d.n as f64;
    }
    /// Of the things between two places on the road, only those that this picture or this map can show.
    fn some(&mut self, w: &'a Kawan, geo: &'a Geo, i: usize, j: usize) {
        if j <= i {
            return;
        }
        let n = if self.all != 0.0 { None } else { self.see.pick(&w.raw, &w.ball, i, j) };
        let d = match n {
            Some(0) => return,
            Some(n) => Tumpuk { geo, inst: self.vb, n: n as u32, at: self.see.at as u32 },
            None => Tumpuk { geo, inst: &w.buf, n: (j - i) as u32, at: i as u32 },
        };
        self.batch(d);
        if let Some(k) = &mut self.kept {
            k.push(d);
        }
    }
    /// mid is the position along the road. Select detail on both sides of it.
    pub fn draw(&mut self, w: &'a Benda, s0: f64, s1: f64, to: Untuk, mid: f64) {
        if w.lee && !self.lee && !w.leaf {
            return;
        }
        let k = self.k;
        if let Some(q) = &w.inst {
            if q.all {
                mesh(k, &w.geo);
                k.set_vertex_buffer(1, Some(&q.buf));
                let mut n = 0;
                let mut go = |a: u32, b: u32| {
                    banyak(k, w.geo.n, b - a, 0, a);
                    n += b - a;
                };
                if self.all != 0.0 {
                    go(0, q.ni as u32);
                } else {
                    self.see.runs(&q.ball, q.ni, &mut go);
                }
                self.tris += w.geo.n as f64 / 3.0 * n as f64;
                return;
            }
            if w.lod.is_empty() {
                return self.some(q, &w.geo, q.bin(s0), q.bin(s1 + 4.0));
            }
            if to != Untuk::Gambar {
                let heavy = ["rock", "stone", "boul"].iter().any(|p| w.name.starts_with(p));
                let level = if to == Untuk::Lebar && heavy { 2 } else { 1 };
                let l = w.lod.get(level).or(w.lod.last());
                return self.some(q, l.map_or(&w.geo, |l| &l.geo), q.bin(s0), q.bin(s1));
            }
            let mut p = 0.0;
            for l in &w.lod {
                let (a, b) = (max(s0, mid - l.to), min(s1, mid + l.to));
                if p != 0.0 {
                    self.some(q, &l.geo, q.bin(a), q.bin(max(s0, mid - p)));
                    self.some(q, &l.geo, q.bin(min(s1, mid + p)), q.bin(b));
                } else {
                    self.some(q, &l.geo, q.bin(a), q.bin(b));
                }
                p = l.to;
            }
            return;
        }
        mesh(k, &w.geo);
        let see = &*self.see;
        let ball = |x: f64, y: f64, z: f64, r: f64| see.ball(x, y, z, r);
        let mut go = |n: u32, from: u32| k.draw_indexed_with_instance_count_and_first_index(n, 1, from);
        self.tris += match (&w.cut, &w.distant) {
            _ if self.all != 0.0 => {
                k.draw_indexed(w.geo.n);
                w.geo.n as f64 / 3.0
            }
            (Some(Potongan::Sheet(cut)), Some((distant, ib))) if to == Untuk::Gambar => {
                // The mountain mesh has a hole for the road corridor. Fill the entire
                // visible corridor, including other legs across a bend or valley.
                let stride = DISTANT_STRIDE as f64;
                let ds = w.ds.unwrap_or(1.0);
                let first = max(0.0, (s0 / (ds * stride)).floor());
                let last = (s1 / (ds * stride)).ceil();
                let mut n = cut.draw(ball, first * stride, last * stride, &mut go);
                k.set_index_buffer(ib, GpuIndexFormat::Uint32);
                n += distant.draw(ball, 0.0, first, &mut go);
                n += distant.draw(ball, last, distant.rows as f64, &mut go);
                n as f64
            }
            (Some(Potongan::Sheet(cut)), _) => {
                let ds = w.ds.unwrap_or(1.0);
                cut.draw(ball, (max(0.0, s0) / ds).floor(), (s1 / ds).ceil(), &mut go) as f64
            }
            (Some(Potongan::Heap(cut)), _) => cut.draw(see, &mut go) as f64,
            (None, _) => {
                k.draw_indexed(w.geo.n);
                w.geo.n as f64 / 3.0
            }
        };
    }
    pub fn cliffs(&mut self, l: &'a [Tebing], s0: f64, s1: f64, near: f64) {
        let k = self.k;
        let (mut c0, mut g0): (Option<&GpuBuffer>, Option<&Geo>) = (None, None);
        for c in l {
            if c.s + c.w < s0 || c.s - c.w > s1 || (self.all < 1.0 && !self.see.ball(c.o[0], c.o[1], c.o[2], c.o[3])) {
                continue;
            }
            let v = if (c.s - near).abs() - c.w < 45.0 { 0 } else { 1 };
            let g = &c.g[v];
            if !g0.is_some_and(|q| std::ptr::eq(q, g)) {
                mesh(k, g);
                g0 = Some(g);
            }
            if !c0.is_some_and(|q| std::ptr::eq(q, &*c.inst)) {
                k.set_vertex_buffer(1, Some(&c.inst));
                c0 = Some(&c.inst);
            }
            k.set_vertex_buffer_with_u32_and_u32(2, Some(&c.lb), c.at[v], c.nv[v]);
            banyak(k, g.n, 1, 0, c.i);
            self.tris += g.n as f64 / 3.0;
        }
    }
}

// ---------- matrices of the sun
pub fn ortho(c: V3, sun: V3, half: f64, back: f64, front: f64, hv: f64) -> M16 {
    let z = mul(sun, -1.0);
    let x = nrm(cross(z, if z[2].abs() > 0.95 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }));
    let y = cross(x, z);
    let d = |v: V3| -dot(v, c);
    let row = |v: V3, s: f64, l: f64| {
        let v = mul(v, s);
        [v[0], v[1], v[2], l]
    };
    m4([
        row(x, 1.0 / half, d(x) / half),
        row(y, 1.0 / hv, d(y) / hv),
        row(z, 1.0 / (back + front), (d(z) + back) / (back + front)),
        [0.0, 0.0, 0.0, 1.0],
    ])
}
/// Keeps a shadow map's grid still while its centre moves, so edges don't crawl when it is redrawn.
fn snap(sun: V3, c: V3, h: f64, v: f64) -> V3 {
    let x = nrm(cross(mul(sun, -1.0), [0.0, 0.0, 1.0]));
    let y = cross(x, mul(sun, -1.0));
    let q = |a: V3, s: f64| {
        let d = dot(c, a);
        let u = (2.0 * s) / SW;
        round(d / u) * u - d
    };
    add(c, add(mul(x, q(x, h)), mul(y, q(y, v))))
}

// ---------- the shade of the road's surroundings is kept in two maps, a wide one and a fine one, that have to follow the ride. drawing one takes long enough to miss a picture, so the next one is
// drawn into a spare copy, a few kinds of things per frame, and swapped in when it is complete. the wide one waits while the fine one is being drawn, so that no picture has to carry both
/// A thing of the world by its place in the list, or all the cliffs together.
#[derive(Clone, Copy)]
pub enum Isi {
    Benda(usize),
    Tebing,
}
/// A map that is being drawn: for which place, from where the sun sees it, how many parts of it are there. now: all of it at once.
pub struct Berikut {
    s: f64,
    pub m: M16,
    k: usize,
    pub now: bool,
}
pub struct Bayang {
    v: [GpuTextureView; 2],
    wide: bool,
    /// So far past its middle the next one is begun.
    step: f64,
    /// So far ahead of him that one lies.
    lead: f64,
    /// Beyond this it is drawn at once.
    far: f64,
    parts: Vec<Vec<Isi>>,
    pub cur: usize,
    s: f64,
    pub m: M16,
    pub next: Option<Berikut>,
}
/// Pipelines and groups of the shadow passes.
pub struct AlatBayang<'a> {
    pub pipa: &'a [web_sys::GpuRenderPipeline],
    pub cliff: usize,
    pub solid: &'a web_sys::GpuBindGroup,
    pub leaf: &'a web_sys::GpuBindGroup,
}
/// The same work for every part.
fn share(world: &[Benda], list: Vec<Isi>, n: usize) -> Vec<Vec<Isi>> {
    let cost = |i: &Isi| match i {
        Isi::Tebing => 1e6,
        Isi::Benda(i) => {
            let w = &world[*i];
            w.inst.as_ref().map_or(7e5, |q| w.lod.get(1).map_or(&w.geo, |l| &l.geo).n as f64 * q.ni as f64)
        }
    };
    let mut l: Vec<(f64, Isi)> = list.into_iter().map(|i| (cost(&i), i)).collect();
    l.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut p: Vec<(f64, Vec<Isi>)> = vec![(0.0, vec![]); n];
    for (c, i) in l {
        let mut q = 0;
        for j in 1..n {
            if p[j].0 < p[q].0 {
                q = j;
            }
        }
        p[q].0 += c;
        p[q].1.push(i);
    }
    p.into_iter().map(|q| q.1).collect()
}
/// Run::shade: what throws shade is not only what stands along this stretch. Every stretch of the road that lies in the map's light counts, whichever leg it is on, and so do the road and the far land.
fn stretches(see: &See, path: &Path, s: f64) -> Vec<V2> {
    const LEG: f64 = 20.0;
    if !run().shade {
        return vec![[s - 50.0, s + 215.0]];
    }
    let mut o: Vec<V2> = vec![];
    let mut a = 0.0;
    while a < path.len {
        let p = path.at(a + LEG / 2.0);
        if see.ball(p.x, p.y, p.z, 75.0) {
            match o.last_mut() {
                Some(q) if q[1] == a => q[1] = a + LEG,
                _ => o.push([a, a + LEG]),
            }
        }
        a += LEG;
    }
    o
}
impl Bayang {
    pub fn new(world: &[Benda], v: [GpuTextureView; 2], wide: bool) -> Bayang {
        let far = |w: &Benda| run().shade && matches!(w.name.as_str(), "far" | "road" | "tunnel");
        let mut list: Vec<Isi> =
            (0..world.len()).filter(|&i| if wide { world[i].shadow || far(&world[i]) } else { world[i].near }).map(Isi::Benda).collect();
        if wide {
            list.push(Isi::Tebing);
        }
        let (step, lead, far, n) = if wide { (8.0, 26.0, 50.0, 12) } else { (2.4, 4.6, 10.0, 4) };
        Bayang { v, wide, step, lead, far, parts: share(world, list, n), cur: 0, s: -1e9, m: [0.0; 16], next: None }
    }
    fn at(&self, sun: V3, path: &Path, s: f64) -> M16 {
        if self.wide {
            ortho(snap(sun, place(path, min(s + 46.0, path.len - 1.0), 0.0, 5.0), WH, WV), sun, WH, 150.0, 170.0, WV)
        } else {
            ortho(snap(sun, place(path, min(s + 9.0, path.len - 1.0), 0.0, 2.5), NH, NV), sun, NH, 45.0, 45.0, NV)
        }
    }
    pub fn steer(&mut self, sun: V3, path: &Path, s: f64, cut: bool) {
        if let Some(q) = self.next.take_if(|q| q.k >= self.parts.len()) {
            self.cur ^= 1;
            self.m = q.m;
            self.s = q.s;
        }
        if cut || (s - self.s).abs() > self.far {
            self.s = s;
            self.m = self.at(sun, path, s);
            self.next = Some(Berikut { s, m: self.m, k: 0, now: true });
        } else if self.next.is_none() && (s - self.s > self.step || self.s - s > self.lead + 3.0) {
            let s = s + self.lead;
            self.next = Some(Berikut { s, m: self.at(sun, path, s), k: 0, now: false });
        }
    }
    /// Which of its two textures is drawn into next, and whether that begins anew.
    pub fn target(&self) -> Option<(&GpuTextureView, bool)> {
        self.next.as_ref().map(|q| (&self.v[if q.now { self.cur } else { self.cur ^ 1 }], q.k == 0))
    }
    /// Draws the next part, or all of it where it is wanted at once.
    pub fn shade<'a>(&mut self, j: &mut Juru<'a>, p: &'a Panggung, path: &Path, a: &AlatBayang<'a>) {
        let Some(q) = &mut self.next else { return };
        j.see.light(&q.m.map(|x| x as f64));
        let s = q.s;
        let parts = if q.now {
            &self.parts[..]
        } else {
            q.k += 1;
            &self.parts[q.k - 1..q.k]
        };
        for l in parts {
            let legs = if self.wide { stretches(j.see, path, s) } else { vec![] };
            for i in l {
                match i {
                    Isi::Tebing => {
                        j.k.set_bind_group(0, Some(a.solid));
                        j.k.set_pipeline(&a.pipa[a.cliff]);
                        for l in &legs {
                            j.cliffs(&p.cliffs, l[0], l[1], 1e9);
                        }
                    }
                    Isi::Benda(i) => {
                        let w = &p.world[*i];
                        j.k.set_bind_group(0, Some(if w.leaf { a.leaf } else { a.solid }));
                        j.k.set_pipeline(&a.pipa[if self.wide { w.ps } else { w.pn }]);
                        if !self.wide {
                            j.draw(w, s - 10.0, s + 30.0, Untuk::Dekat, 0.0);
                        } else if w.name == "far" {
                            j.draw(w, 0.0, 0.0, Untuk::Lebar, 0.0);
                        } else {
                            for l in &legs {
                                j.draw(w, l[0], l[1], Untuk::Lebar, 0.0);
                            }
                        }
                    }
                }
            }
        }
        if q.now {
            self.next = None;
        }
    }
}
