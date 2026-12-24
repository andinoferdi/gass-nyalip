//! Draws the still world into a picture or a shadow map, and keeps the two shadow maps that follow the ride.
//! In a picture every thing gives way to its plainer copy where the difference is about a pixel, and it does so by thinning out, never at a stroke. The shadow maps draw one and the same copy at any distance, so that a shadow keeps its shape.
use crate::gpu::*;
use crate::halang::Halang;
use crate::math::*;
use crate::panggung::{Benda, DISTANT_STRIDE, Panggung, Potongan, Tebing};
use crate::see::{Jarak, Mata, ROW, See, versi};
use crate::world::{Path, place, run};
use web_sys::{GpuBuffer, GpuIndexFormat, GpuRenderPassEncoder, GpuTextureView};

/// Half the width and height of the wide shadow map, then of the fine one, in metres; how many pixels they have.
pub const WH: f64 = 96.0;
pub const WV: f64 = 34.0;
pub const NH: f64 = 19.0;
pub const NV: f64 = 7.0;
/// A shadow map moves by one of so many steps of its width, which are whole pixels in the smaller map and in the larger one.
pub const LANGKAH: f64 = 1024.0;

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
    /// Whose picture it is. None: a shadow map.
    pub mata: Option<Mata>,
    /// What the hills hide in it.
    pub halang: Option<&'a Halang>,
    /// How far somebody has fallen down the bank, 0 to 1: what grows there shows by that much.
    pub lee: f64,
    pub kept: Option<Vec<Tumpuk<'a>>>,
}
/// Up to here the near version of a big rock, and beyond it the far one, which gets plainer still.
const TEBING: f64 = 62.0;
impl Tebing {
    /// Each plainer one takes over where nobody can tell it from the one before: its corners are about a pixel apart there, and what it leaves out is less.
    fn jarak(&self, m: &Mata) -> Jarak {
        let s = f32::from_bits(self.raw[3]) as f64;
        // a machine that is slow takes the far version sooner, but this is counted in its own pixels already
        let far = self.kasar.iter().map(|k| max(k[0] / 1.2, k[1] / 0.5) * s * m.px / m.lens / m.mutu.halus);
        Jarak { to: std::iter::once(TEBING).chain(far).chain([1e9]).collect(), thin: 0.0 }
    }
}
pub fn mesh(k: &GpuRenderPassEncoder, g: &Geo) {
    k.set_vertex_buffer(0, Some(&g.vb));
    k.set_index_buffer(&g.ib, GpuIndexFormat::Uint32);
}
/// The same for a mesh whose triangles are numbered in 16 bits.
pub fn mesh16(k: &GpuRenderPassEncoder, g: &Geo) {
    k.set_vertex_buffer(0, Some(&g.vb));
    k.set_index_buffer(&g.ib, GpuIndexFormat::Uint16);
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
    /// All there is of one thing in this picture or this map.
    pub fn draw(&mut self, w: &'a Benda) {
        let k = self.k;
        let Some(q) = &w.inst else { return self.ground(w) };
        if let Some(buf) = &q.buf {
            mesh(k, &w.geo);
            k.set_vertex_buffer(1, Some(buf));
            let mut n = 0;
            self.see.runs(&q.ball, q.ni, &mut |a, b| {
                banyak(k, w.geo.n, b - a, 0, a);
                n += b - a;
            });
            self.tris += w.geo.n as f64 / 3.0 * n as f64;
            return;
        }
        // bushes stand out from the slope across a bend, so they are always there
        let most = if w.lee && !w.leaf { self.lee } else { 1.0 };
        if most <= 0.0 {
            return;
        }
        let hidden = self.halang;
        let hidden = |b: [f64; 4]| hidden.is_some_and(|h| h.tertutup(b[0], b[1], b[2], b[3]));
        let l = self.see.pilih(&q.raw, &q.ball, &q.grup, &w.jarak, self.mata.as_ref(), most as f32, &hidden);
        let one = 1.min(w.lod.len() - 1);
        for (i, (at, n)) in l.into_iter().enumerate() {
            if n > 0 {
                let d = Tumpuk { geo: &w.lod[if self.mata.is_some() { i } else { one }], inst: self.vb, n: n as u32, at: at as u32 };
                self.batch(d);
                if let Some(k) = &mut self.kept {
                    k.push(d);
                }
            }
        }
    }
    fn ground(&mut self, w: &'a Benda) {
        let k = self.k;
        mesh(k, &w.geo);
        let see = &*self.see;
        let hidden = self.halang;
        let ball = |x: f64, y: f64, z: f64, r: f64| see.ball(x, y, z, r) && !hidden.is_some_and(|h| h.tertutup(x, y, z, r));
        let mut go = |n: u32, from: u32| k.draw_indexed_with_instance_count_and_first_index(n, 1, from);
        self.tris += match (&w.cut, &w.distant, self.mata) {
            // the same ground in fewer rows wherever that is less than a pixel off. both share the rows a block begins and ends with, so there is no gap between them
            (Some(Potongan::Sheet(cut)), Some((distant, ib, off)), Some(m)) => {
                let fine: Vec<bool> = off
                    .iter()
                    .enumerate()
                    .map(|(b, off)| {
                        let d = distant.dekat(b, m.c) / m.lens;
                        d < 180.0 * m.mutu.halus || off * m.px * m.mutu.halus > 0.7 * d
                    })
                    .collect();
                let mut n = 0;
                for (yes, sheet, rows) in [(true, cut, ROW * DISTANT_STRIDE), (false, distant, ROW)] {
                    if !yes {
                        k.set_index_buffer(ib, GpuIndexFormat::Uint32);
                    }
                    for (b, _) in fine.iter().enumerate().filter(|f| *f.1 == yes) {
                        n += sheet.draw(ball, b * rows, (b + 1) * rows, &mut go);
                    }
                }
                n as f64
            }
            (Some(Potongan::Sheet(cut)), ..) => cut.draw(ball, 0, cut.rows, &mut go) as f64,
            (Some(Potongan::Heap(cut)), ..) => cut.draw(ball, &mut go) as f64,
            (None, ..) => {
                k.draw_indexed(w.geo.n);
                w.geo.n as f64 / 3.0
            }
        };
    }
    pub fn cliffs(&mut self, l: &'a [Tebing]) {
        let k = self.k;
        k.set_vertex_buffer(1, Some(self.vb));
        let mut g0: Option<&Geo> = None;
        for c in l {
            if !self.see.ball(c.o[0], c.o[1], c.o[2], c.o[3]) || self.halang.is_some_and(|h| h.tertutup(c.o[0], c.o[1], c.o[2], c.o[3])) {
                continue;
            }
            let v = match self.mata {
                Some(m) => versi(&c.jarak(&m), max(0.0, hypot(&[0, 1, 2].map(|i| c.o[i] - m.c[i])) - c.o[3]) / m.lens, 0.5, &m.mutu),
                None => [Some((1, 1.0)), None],
            };
            for (v, f) in v.into_iter().flatten() {
                let (g, l) = &c.g[v];
                if !g0.is_some_and(|q| std::ptr::eq(q, g)) {
                    mesh(k, g);
                    g0 = Some(g);
                }
                let at = self.see.satu(&c.raw, f);
                k.set_vertex_buffer_with_u32_and_u32(2, Some(&c.lb), c.at[*l], c.nv[*l]);
                banyak(k, g.n, 1, 0, at as u32);
                self.tris += g.n as f64 / 3.0;
            }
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
        let u = (2.0 * s) / LANGKAH;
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
            w.inst.as_ref().map_or(7e5, |q| w.lod.get(1).unwrap_or(&w.geo).n as f64 * q.ni as f64)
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
impl Bayang {
    pub fn new(world: &[Benda], v: [GpuTextureView; 2], wide: bool) -> Bayang {
        let far = |w: &Benda| run().shade && matches!(w.name.as_str(), "far" | "road" | "tunnel");
        let mut list: Vec<Isi> =
            (0..world.len()).filter(|&i| if wide { world[i].shadow || far(&world[i]) } else { world[i].near }).map(Isi::Benda).collect();
        if wide {
            list.push(Isi::Tebing);
        }
        let (step, lead, far, n) = if wide { (6.0, 18.0, 50.0, 12) } else { (2.4, 4.6, 10.0, 4) };
        Bayang { v, wide, step, lead, far, parts: share(world, list, n), cur: 0, s: -1e9, m: [0.0; 16], next: None }
    }
    /// The middle of what the map is for, on a ride that has come this far.
    fn tengah(&self, path: &Path, s: f64) -> V3 {
        let (on, up) = if self.wide { (46.0, 5.0) } else { (9.0, 2.5) };
        place(path, min(s + on, path.len - 1.0), 0.0, up)
    }
    fn at(&self, sun: V3, path: &Path, s: f64) -> M16 {
        let c = self.tengah(path, s);
        if self.wide { ortho(snap(sun, c, WH, WV), sun, WH, 150.0, 170.0, WV) } else { ortho(snap(sun, c, NH, NV), sun, NH, 45.0, 45.0, NV) }
    }
    /// Where in the map in use that middle lies now, the ride having gone on since it was drawn. The shade fades out round this point: it glides, while the map itself is swapped for the next one every few metres.
    pub fn geser(&self, path: &Path, s: f64) -> V2 {
        let c = self.tengah(path, s);
        [0, 1].map(|r| (0..3).map(|i| self.m[i * 4 + r] as f64 * c[i]).sum::<f64>() + self.m[12 + r] as f64)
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
    pub fn shade<'a>(&mut self, j: &mut Juru<'a>, p: &'a Panggung, a: &AlatBayang<'a>) {
        let Some(q) = &mut self.next else { return };
        j.see.light(&q.m.map(|x| x as f64));
        let parts = if q.now {
            &self.parts[..]
        } else {
            q.k += 1;
            &self.parts[q.k - 1..q.k]
        };
        for l in parts {
            for i in l {
                match i {
                    Isi::Tebing => {
                        j.k.set_bind_group(0, Some(a.solid));
                        j.k.set_pipeline(&a.pipa[a.cliff]);
                        j.cliffs(&p.cliffs);
                    }
                    Isi::Benda(i) => {
                        let w = &p.world[*i];
                        j.k.set_bind_group(0, Some(if w.leaf { a.leaf } else { a.solid }));
                        j.k.set_pipeline(&a.pipa[if self.wide { w.ps } else { w.pn }]);
                        j.draw(w);
                    }
                }
            }
        }
        if q.now {
            self.next = None;
        }
    }
}
