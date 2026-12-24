//! The graphics card: buffers, textures, layouts and pipelines, with as few words as the picture needs.
use crate::jaga;
use crate::js;
use crate::web::*;
use js_sys::{Array, Object, Promise, Uint8Array};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::gpu_buffer_usage as BU;
use web_sys::gpu_shader_stage as SS;
use web_sys::gpu_texture_usage as TU;
use web_sys::*;

pub const HDR: &str = "rgba16float";
pub const DEPTH: &str = "depth32float";
pub const VF: u32 = SS::VERTEX | SS::FRAGMENT;
/// Vertex and fragment shader read it / it is drawn into and read.
pub const SASARAN: u32 = TU::RENDER_ATTACHMENT | TU::TEXTURE_BINDING;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = createImageBitmap)]
    fn create_image_bitmap(src: &JsValue, o: &JsValue) -> Hasil<Promise>;
}

/// Numbers as the bytes they are.
pub trait Angka: Copy {}
impl Angka for u8 {}
impl Angka for f32 {}
impl Angka for u32 {}
pub fn bita<T: Angka>(v: &[T]) -> &[u8] {
    // plain numbers without gaps, and any address will do for a byte
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), size_of_val(v)) }
}

/// What a worker made, still on the page's side: only what the engine itself has to look at is copied over.
#[derive(Clone)]
pub struct Gudang(pub Uint8Array);
impl Gudang {
    /// So many bytes from a place on.
    pub fn iris(&self, off: usize, len: usize) -> Uint8Array {
        self.0.subarray(off as u32, (off + len) as u32)
    }
    pub fn salin_u32(&self, off: usize, n: usize) -> Vec<u32> {
        js_sys::Uint32Array::new_with_byte_offset_and_length(&self.0.buffer(), self.0.byte_offset() + off as u32, n as u32).to_vec()
    }
    /// Gives its memory back at once, instead of whenever the browser next tidies up.
    pub fn buang(&self) {
        lepas(&self.0);
    }
    pub fn salin_f32(&self, off: usize, n: usize) -> Vec<f32> {
        js_sys::Float32Array::new_with_byte_offset_and_length(&self.0.buffer(), self.0.byte_offset() + off as u32, n as u32).to_vec()
    }
}

/// A mesh on the card.
#[derive(Clone)]
pub struct Geo {
    pub vb: GpuBuffer,
    pub ib: GpuBuffer,
    pub n: u32,
}

#[derive(Clone)]
pub struct Kartu {
    pub d: GpuDevice,
    pub q: GpuQueue,
    /// The WebGL adapter in src/engine/webgl implements the commands used here.
    pub gl: Option<GpuCanvasContext>,
}
impl Kartu {
    pub fn new(d: GpuDevice, gl: Option<GpuCanvasContext>) -> Kartu {
        Kartu { q: d.queue(), d, gl }
    }
    // ---------- buffers
    pub fn kosong(&self, size: usize, usage: u32) -> Hasil<GpuBuffer> {
        self.d.create_buffer(&sebagai(js!(size: size as u32, usage: usage)))
    }
    // written, not mapped: a mapped buffer lies in memory three times over until the card has fetched it
    pub fn buf<T: Angka>(&self, a: &[T], usage: u32) -> Hasil<GpuBuffer> {
        let b = self.kosong(size_of_val(a), usage | BU::COPY_DST)?;
        self.tulis(&b, 0, a);
        Ok(b)
    }
    pub fn buf_js(&self, a: &Uint8Array, usage: u32) -> Hasil<GpuBuffer> {
        let b = self.kosong(a.length() as usize, usage | BU::COPY_DST)?;
        self.q.write_buffer_with_u32_and_buffer_source(&b, 0, a)?;
        Ok(b)
    }
    pub fn tulis<T: Angka>(&self, b: &GpuBuffer, at: usize, a: &[T]) {
        let _ = self.q.write_buffer_with_u32_and_u8_slice(b, at as u32, bita(a));
    }
    /// A mesh out of a store: n corners of stride bytes, ni indices.
    pub fn geo(&self, g: &Gudang, off: usize, n: usize, stride: usize, ioff: usize, ni: usize) -> Hasil<Geo> {
        Ok(Geo { vb: self.buf_js(&g.iris(off, n * stride), BU::VERTEX)?, ib: self.buf_js(&g.iris(ioff, ni * 4), BU::INDEX)?, n: ni as u32 })
    }
    /// One of the meshes of the two cars or of whoever drives them. sudut: bytes of a corner.
    pub fn geo_potong(&self, g: &Gudang, p: &crate::mobil::Potong, sudut: usize) -> Hasil<Geo> {
        let ib = g.iris(p.ioff, (p.ni * 2).next_multiple_of(4));
        Ok(Geo { vb: self.buf_js(&g.iris(p.off, p.n * sudut), BU::VERTEX)?, ib: self.buf_js(&ib, BU::INDEX)?, n: p.ni as u32 })
    }
    // ---------- textures
    pub fn tekstur(&self, w: u32, h: u32, f: &str, usage: u32) -> Hasil<GpuTexture> {
        self.d.create_texture(&sebagai(js!(size: larik([w, h]), format: f, usage: usage)))
    }
    /// Light with a shared exponent, straight from the bytes.
    pub fn e9(&self, q: &Uint8Array, w: u32, h: u32, n: u32, dim: &str) -> Hasil<GpuTextureView> {
        let t = self.d.create_texture(&sebagai(js!(size: larik([w, h, n]), format: "rgb9e5ufloat", usage: TU::TEXTURE_BINDING | TU::COPY_DST)))?;
        let to = js!(texture: &t);
        self.q.write_texture_with_buffer_source_and_u32_sequence(
            &sebagai(to),
            q,
            &sebagai(js!(bytesPerRow: w * 4, rowsPerImage: h)),
            &ukuran([w, h, n]),
        )?;
        pandang(&t, dim)
    }
    /// Pictures as the layers of one texture, each with its smaller copies. srgb: colours, not directions. size: they are brought to it first, 0 leaves them as they are.
    /// One after the other: a picture that has been unpacked takes many times the room of its file.
    pub async fn tex(&self, l: Vec<JsValue>, srgb: bool, size: u32, alat: &Pabrik) -> Hasil<GpuTexture> {
        let mut o: Option<Lembaran> = None;
        let n = l.len() as u32;
        for (z, q) in l.into_iter().enumerate() {
            let _giliran = alat.meja.masuk().await;
            let b = img(&q, size).await?;
            if o.is_none() {
                o = Some(alat.lembaran(self, [b.width(), b.height()], n, srgb)?);
            }
            if let Some(o) = &o {
                alat.isi(self, o, &b, z as u32)?;
            }
            b.close();
            // the picture is only gone from here once the card has it
            let mut done = Box::pin(tunggu(self.q.on_submitted_work_done()));
            if !jaga::bisu() {
                match jaga::dalam(&mut done, jaga::SABAR).await {
                    Some(r) => _ = r?,
                    // it only saves memory, and a card that is gone shows soon enough
                    None => jaga::anggap_bisu(true),
                }
            }
        }
        let o = o.ok_or_else(|| salah("no pictures"))?;
        o.meja.destroy();
        if let Some(b) = &o.wadah {
            b.destroy();
        }
        Ok(o.jadi)
    }
    /// WebGL can generate the whole mip chain directly, including sRGB layers.
    pub async fn tex_gl(&self, l: Vec<JsValue>, srgb: bool, size: u32, paruh: u32) -> Hasil<GpuTexture> {
        let layers = l.len() as u32;
        let mut texture = JsValue::UNDEFINED;
        for (i, q) in l.into_iter().enumerate() {
            let b = img(&q, size).await?;
            let upload = call(&self.d, "uploadLayer", &[texture, (&b).into(), (i as u32).into(), layers.into(), srgb.into(), paruh.into()]);
            let result = tunggu(upload?).await;
            b.close();
            texture = result?;
        }
        Ok(texture.unchecked_into())
    }
    // ---------- layouts and groups
    pub fn sampler(&self, o: Object) -> GpuSampler {
        self.d.create_sampler_with_descriptor(&sebagai(o))
    }
    pub fn denah(&self, l: impl IntoIterator<Item = Object>) -> Hasil<GpuBindGroupLayout> {
        self.d.create_bind_group_layout(&sebagai(js!(entries: larik(l))))
    }
    pub fn ikat(&self, layout: &GpuBindGroupLayout, l: impl IntoIterator<Item = (u32, JsValue)>) -> GpuBindGroup {
        let entries = larik(l.into_iter().map(|(b, r)| js!(binding: b, resource: r)));
        self.d.create_bind_group(&sebagai(js!(layout: layout, entries: entries)))
    }
    pub fn pl(&self, l: &[&GpuBindGroupLayout]) -> GpuPipelineLayout {
        self.d.create_pipeline_layout(&sebagai(js!(bindGroupLayouts: larik(l.iter().copied()))))
    }
    pub fn modul(&self, code: &str, label: &str) -> GpuShaderModule {
        self.d.create_shader_module(&sebagai(js!(code: code, label: label)))
    }
}
pub fn ukuran<const N: usize>(l: [u32; N]) -> [js_sys::Number; N] {
    l.map(Into::into)
}
pub fn pandang(t: &GpuTexture, dim: &str) -> Hasil<GpuTextureView> {
    t.create_view_with_descriptor(&sebagai(js!(dimension: dim)))
}
/// A picture out of a file, a canvas or numbers, its colours left as they are.
async fn img(src: &JsValue, size: u32) -> Hasil<ImageBitmap> {
    let o = js!(colorSpaceConversion: "none", premultiplyAlpha: "none");
    if size > 0 {
        set(&o, "resizeWidth", size);
        set(&o, "resizeHeight", size);
        set(&o, "resizeQuality", "high");
    }
    Ok(tunggu(create_image_bitmap(src, &o)?).await?.unchecked_into())
}
/// How the pictures lie packed on the card: as graphics cards in computers read them, or as those in phones do. Both take a byte for a pixel.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kemasan {
    Bc7,
    Astc,
}
/// Makes textures out of pictures: draws the smaller copies, and packs them all where the card can read them packed.
pub struct Pabrik {
    s: GpuSampler,
    srgb: GpuRenderPipeline,
    unorm: GpuRenderPipeline,
    kemas: Option<(GpuComputePipeline, Kemasan)>,
    /// How often each picture is halved before it is used.
    paruh: u32,
    /// So many pictures are unpacked at once.
    meja: Giliran,
}
/// One texture in the making.
struct Lembaran {
    /// Where one picture at a time gets its smaller copies.
    meja: GpuTexture,
    wadah: Option<GpuBuffer>,
    jadi: GpuTexture,
    srgb: bool,
    /// Width and height of the picture as it comes.
    wh: [u32; 2],
}
/// Bytes in a row of packed blocks, as the card wants them for copying.
fn baris(w: u32) -> u32 {
    (w.div_ceil(4) * 16).next_multiple_of(256)
}
impl Pabrik {
    pub fn new(k: &Kartu, s: &GpuSampler, cara: Option<Kemasan>, paruh: u32) -> Hasil<Pabrik> {
        let m = k.modul(include_str!("shader/mip.wgsl"), "mip");
        let p = |f: &str| {
            k.d.create_render_pipeline(&sebagai(js!(
                layout: "auto",
                vertex: js!(module: &m),
                fragment: js!(module: &m, targets: larik([js!(format: f)])),
                primitive: js!(topology: "triangle-list"),
            )))
        };
        let kemas = cara.map(|c| {
            let m = k.modul(if c == Kemasan::Bc7 { include_str!("shader/kemas.wgsl") } else { include_str!("shader/kemas_astc.wgsl") }, "kemas");
            (k.d.create_compute_pipeline(&sebagai(js!(layout: "auto", compute: js!(module: &m)))), c)
        });
        Ok(Pabrik { s: s.clone(), srgb: p("rgba8unorm-srgb")?, unorm: p("rgba8unorm")?, kemas, paruh, meja: Giliran::new(4) })
    }
    fn lembaran(&self, k: &Kartu, wh: [u32; 2], n: u32, srgb: bool) -> Hasil<Lembaran> {
        let [w, h] = wh;
        let all = w.ilog2() + 1;
        let meja = k.d.create_texture(&sebagai(js!(
            size: larik([w, h]),
            format: "rgba8unorm",
            viewFormats: larik(["rgba8unorm-srgb"]),
            mipLevelCount: all,
            usage: TU::TEXTURE_BINDING | TU::COPY_DST | TU::COPY_SRC | TU::RENDER_ATTACHMENT,
        )))?;
        let (w, h) = (w >> self.paruh, h >> self.paruh);
        let packed = self.kemas.is_some();
        let f = match (self.kemas.as_ref().map(|k| k.1), srgb) {
            (Some(Kemasan::Bc7), true) => "bc7-rgba-unorm-srgb",
            (Some(Kemasan::Bc7), false) => "bc7-rgba-unorm",
            (Some(Kemasan::Astc), true) => "astc-4x4-unorm-srgb",
            (Some(Kemasan::Astc), false) => "astc-4x4-unorm",
            (None, true) => "rgba8unorm-srgb",
            (None, false) => "rgba8unorm",
        };
        let jadi = k.d.create_texture(&sebagai(
            js!(size: larik([w, h, n]), format: f, mipLevelCount: all - self.paruh, usage: TU::TEXTURE_BINDING | TU::COPY_DST),
        ))?;
        let wadah = packed.then(|| k.kosong((baris(w) * h.div_ceil(4)) as usize, BU::STORAGE | BU::COPY_SRC)).transpose()?;
        Ok(Lembaran { meja, wadah, jadi, srgb, wh })
    }
    /// Puts one picture into a texture, as its layer z.
    fn isi(&self, k: &Kartu, o: &Lembaran, b: &ImageBitmap, z: u32) -> Hasil<()> {
        let [w, h] = o.wh;
        k.q.copy_external_image_to_texture_with_u32_sequence(
            &sebagai(js!(source: b)),
            &sebagai(js!(texture: &o.meja, premultipliedAlpha: false)),
            &ukuran([w, h]),
        )?;
        let (p, f) = if o.srgb { (&self.srgb, "rgba8unorm-srgb") } else { (&self.unorm, "rgba8unorm") };
        let v = |m: u32, f: &str| o.meja.create_view_with_descriptor(&sebagai(js!(format: f, baseMipLevel: m, mipLevelCount: 1)));
        let e = k.d.create_command_encoder();
        for i in 1..o.meja.mip_level_count() {
            let r = e.begin_render_pass(&sebagai(js!(colorAttachments: larik([js!(view: v(i, f)?, loadOp: "clear", storeOp: "store")]))))?;
            r.set_pipeline(p);
            r.set_bind_group(0, Some(&k.ikat(&p.get_bind_group_layout(0), [(0, v(i - 1, f)?.into()), (1, (&self.s).into())])));
            r.draw(3);
            r.end();
        }
        for i in self.paruh..o.meja.mip_level_count() {
            let (w, h) = ((w >> i).max(1), (h >> i).max(1));
            let to = js!(texture: &o.jadi, mipLevel: i - self.paruh, origin: larik([0, 0, z]));
            match (&self.kemas, &o.wadah) {
                (Some((p, _)), Some(b)) => {
                    let c = e.begin_compute_pass();
                    c.set_pipeline(p);
                    c.set_bind_group(0, Some(&k.ikat(&p.get_bind_group_layout(0), [(0, v(i, "rgba8unorm")?.into()), (1, res(b))])));
                    c.dispatch_workgroups_with_workgroup_count_y(w.div_ceil(4).div_ceil(8), h.div_ceil(4).div_ceil(8));
                    c.end();
                    let from = js!(buffer: b, bytesPerRow: baris(w));
                    e.copy_buffer_to_texture_with_u32_sequence(
                        &sebagai(from),
                        &sebagai(to),
                        &ukuran([w.next_multiple_of(4), h.next_multiple_of(4)]),
                    )?;
                }
                _ => {
                    let from = js!(texture: &o.meja, mipLevel: i);
                    e.copy_texture_to_texture_with_u32_sequence(&sebagai(from), &sebagai(to), &ukuran([w, h]))?;
                }
            }
        }
        k.q.submit(&[e.finish()]);
        Ok(())
    }
}

// ---------- what a shader may read
pub fn b_buffer(b: u32) -> Object {
    js!(binding: b, visibility: VF, buffer: Object::new())
}
pub fn b_storage(b: u32) -> Object {
    js!(binding: b, visibility: VF, buffer: js!(type: "read-only-storage"))
}
pub fn b_sampler(b: u32) -> Object {
    js!(binding: b, visibility: VF, sampler: Object::new())
}
pub fn b_compare(b: u32) -> Object {
    js!(binding: b, visibility: VF, sampler: js!(type: "comparison"))
}
pub fn b_tex(b: u32) -> Object {
    js!(binding: b, visibility: VF, texture: Object::new())
}
pub fn b_array(b: u32) -> Object {
    js!(binding: b, visibility: VF, texture: js!(viewDimension: "2d-array"))
}
pub fn b_depth(b: u32) -> Object {
    js!(binding: b, visibility: VF, texture: js!(sampleType: "depth"))
}
pub fn res(b: &GpuBuffer) -> JsValue {
    js!(buffer: b).into()
}

// ---------- how corners lie in a buffer
/// Location in the shader, bytes from the start, kind.
pub type Atribut = (u32, u32, &'static str);
pub const BASE: [Atribut; 3] = [(0, 0, "float32x3"), (1, 12, "float32x3"), (2, 24, "float32x4")];
pub fn lapis(stride: usize, inst: bool, l: &[Atribut]) -> Object {
    let a = larik(l.iter().map(|&(at, offset, format)| js!(shaderLocation: at, offset: offset, format: format)));
    js!(arrayStride: stride as u32, stepMode: if inst { "instance" } else { "vertex" }, attributes: a)
}

// ---------- pipelines: all of them are ordered at once, and each is known by its place in the order
pub fn faktor(src: &str, dst: &str) -> Object {
    js!(srcFactor: src, dstFactor: dst, operation: "add")
}
pub fn uji_dalam(c: &str, w: bool) -> Object {
    js!(format: DEPTH, depthCompare: c, depthWriteEnabled: w)
}
#[derive(Default)]
pub struct Pesanan(Array);
impl Pesanan {
    /// vs, fs: names in the shader. Without fs only depth is drawn.
    pub fn buat(
        &self,
        k: &Kartu,
        l: &GpuPipelineLayout,
        m: &GpuShaderModule,
        vs: &str,
        fs: Option<&str>,
        vbs: &[&Object],
        depth: Option<Object>,
        targets: &[Object],
    ) -> usize {
        let o = js!(
            layout: l,
            vertex: js!(module: m, entryPoint: vs, buffers: larik(vbs.iter().copied())),
            fragment: fs.map(|fs| js!(module: m, entryPoint: fs, targets: larik(targets.iter()))),
            primitive: js!(topology: "triangle-list"),
            depthStencil: depth,
        );
        self.0.push(&k.d.create_render_pipeline_async(&sebagai(o))) as usize - 1
    }
    /// They are waited for much later. One that fails before that is no news for the console.
    pub fn jaga(&self) {
        let all = Promise::all(&self.0);
        wasm_bindgen_futures::spawn_local(async move {
            let _ = tunggu(all).await;
        });
    }
    /// maju hears how much of them is done, 0 to 1.
    pub async fn jadi(&self, maju: impl Fn(f64)) -> Hasil<Vec<GpuRenderPipeline>> {
        // asked for all of them first: one that fails is an answer to that, whichever is waited for just now
        let all = wasm_bindgen_futures::JsFuture::from(Promise::all(&self.0));
        let n = self.0.length();
        for i in 0..n {
            if tunggu(self.0.get(i)).await.is_err() {
                break;
            }
            maju((i + 1) as f64 / n as f64);
        }
        let l: Array = all.await?.unchecked_into();
        Ok(l.iter().map(JsCast::unchecked_into).collect())
    }
}

// ---------- matrices, column major
pub type M16 = [f32; 16];
pub fn m4(r: [[f64; 4]; 4]) -> M16 {
    std::array::from_fn(|i| r[i % 4][i / 4] as f32)
}
