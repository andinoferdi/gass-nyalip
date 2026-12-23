//! The graphics card: buffers, textures, layouts and pipelines, with as few words as the picture needs.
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
}
impl Kartu {
    pub fn new(d: GpuDevice) -> Kartu {
        Kartu { q: d.queue(), d }
    }
    // ---------- buffers
    pub fn kosong(&self, size: usize, usage: u32) -> Hasil<GpuBuffer> {
        self.d.create_buffer(&sebagai(js!(size: size as u32, usage: usage)))
    }
    fn isi(&self, len: usize, usage: u32, fill: impl FnOnce(Uint8Array)) -> Hasil<GpuBuffer> {
        let b = self.d.create_buffer(&sebagai(js!(size: len.div_ceil(4) as u32 * 4, usage: usage | BU::COPY_DST, mappedAtCreation: true)))?;
        let room: JsValue = b.get_mapped_range()?.into();
        fill(Uint8Array::new_with_byte_offset_and_length(&room, 0, len as u32));
        b.unmap();
        Ok(b)
    }
    pub fn buf<T: Angka>(&self, a: &[T], usage: u32) -> Hasil<GpuBuffer> {
        self.isi(size_of_val(a), usage, |to| to.copy_from(bita(a)))
    }
    pub fn buf_js(&self, a: &Uint8Array, usage: u32) -> Hasil<GpuBuffer> {
        self.isi(a.length() as usize, usage, |to| to.set(a, 0))
    }
    pub fn tulis<T: Angka>(&self, b: &GpuBuffer, at: usize, a: &[T]) {
        let _ = self.q.write_buffer_with_u32_and_u8_slice(b, at as u32, bita(a));
    }
    /// A mesh out of a store: n corners of stride bytes, ni indices.
    pub fn geo(&self, g: &Gudang, off: usize, n: usize, stride: usize, ioff: usize, ni: usize) -> Hasil<Geo> {
        Ok(Geo { vb: self.buf_js(&g.iris(off, n * stride), BU::VERTEX)?, ib: self.buf_js(&g.iris(ioff, ni * 4), BU::INDEX)?, n: ni as u32 })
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
    pub async fn tex(&self, l: Vec<Kerja<Hasil<JsValue>>>, srgb: bool, size: u32, mip: &Mip) -> Hasil<GpuTexture> {
        let im: Vec<ImageBitmap> = semua(l.into_iter().map(|q| Box::pin(async move { img(&q.await?, size).await }) as Kerja<_>)).await?;
        let (w, h) = (im[0].width(), im[0].height());
        let f = if srgb { "rgba8unorm-srgb" } else { "rgba8unorm" };
        let l = w.ilog2() + 1;
        let t = self.d.create_texture(&sebagai(js!(
            size: larik([w, h, im.len() as u32]),
            format: f,
            mipLevelCount: l,
            usage: TU::TEXTURE_BINDING | TU::COPY_DST | TU::RENDER_ATTACHMENT,
        )))?;
        let p = if srgb { &mip.srgb } else { &mip.unorm };
        let e = self.d.create_command_encoder();
        for (z, b) in im.iter().enumerate() {
            let z = z as u32;
            self.q.copy_external_image_to_texture_with_u32_sequence(
                &sebagai(js!(source: b)),
                &sebagai(js!(texture: &t, origin: larik([0, 0, z]), premultipliedAlpha: false)),
                &ukuran([w, h]),
            )?;
            for i in 1..l {
                let v = |m: u32| {
                    t.create_view_with_descriptor(&sebagai(
                        js!(dimension: "2d", baseMipLevel: m, mipLevelCount: 1, baseArrayLayer: z, arrayLayerCount: 1),
                    ))
                };
                let r = e.begin_render_pass(&sebagai(js!(colorAttachments: larik([js!(view: v(i)?, loadOp: "clear", storeOp: "store")]))))?;
                r.set_pipeline(p);
                r.set_bind_group(0, Some(&self.ikat(&p.get_bind_group_layout(0), [(0, v(i - 1)?.into()), (1, (&mip.s).into())])));
                r.draw(3);
                r.end();
            }
        }
        self.q.submit(&[e.finish()]);
        Ok(t)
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
/// Draws the smaller copies of a texture.
pub struct Mip {
    s: GpuSampler,
    srgb: GpuRenderPipeline,
    unorm: GpuRenderPipeline,
}
impl Mip {
    pub fn new(k: &Kartu, s: &GpuSampler) -> Hasil<Mip> {
        let m = k.modul(include_str!("shader/mip.wgsl"), "mip");
        let p = |f: &str| {
            k.d.create_render_pipeline(&sebagai(js!(
                layout: "auto",
                vertex: js!(module: &m),
                fragment: js!(module: &m, targets: larik([js!(format: f)])),
                primitive: js!(topology: "triangle-list"),
            )))
        };
        Ok(Mip { s: s.clone(), srgb: p("rgba8unorm-srgb")?, unorm: p("rgba8unorm")? })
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
    pub async fn jadi(self) -> Hasil<Vec<GpuRenderPipeline>> {
        let l: Array = tunggu(Promise::all(&self.0)).await?.unchecked_into();
        Ok(l.iter().map(JsCast::unchecked_into).collect())
    }
}

// ---------- matrices, column major
pub type M16 = [f32; 16];
pub fn m4(r: [[f64; 4]; 4]) -> M16 {
    std::array::from_fn(|i| r[i % 4][i / 4] as f32)
}
