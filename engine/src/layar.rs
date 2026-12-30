//! Draws the ride: rider, road, hillside, sea and sky, then a camera's worth of blur, glow and grain. WebGPU, no libraries.
use crate::armada::ARMADA;
use crate::car::wagon;
use crate::chassis::{FLOATS as FLOATS_H, Motor, Sikap};
use crate::debu::Debu;
use crate::fx::{MS, NM, NP, PS};
use crate::game::{Kamera, Lawan, Ride, Root, View};
use crate::gpu::*;
use crate::js;
use crate::juru::*;
use crate::light::{CARS, SOFT, Soft, Titik};
use crate::loose::{FLOATS, Loose, MOST, Rupa, cone, shades, shape};
use crate::math::*;
use crate::mobil::{self, MOBIL};
use crate::mutu::Mutu;
use crate::noise::NOISE;
use crate::orang;
use crate::panggung::{Bahan, Benda, Panggung};
use crate::rocks::KINDS;
use crate::see::{CAP, Jarak, KELUAR, Mata, See, versi, versi_jarak};
use crate::tepi::Tepi;
use crate::tubuh::TITIK;
use crate::warga::Kerumunan;
use crate::web::*;
use crate::world::{Path, run};
use js_sys::Object;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::gpu_buffer_usage as BU;
use web_sys::gpu_map_mode as MM;
use web_sys::gpu_texture_usage as TU;
use web_sys::*;

const NEAR: f64 = 0.05;
/// The distances at which things get plainer are meant for a picture this wide: one over the tangent of half its angle.
const LENSA: f64 = 1.45;
/// Where in Frame (common.wgsl) the traffic begins: place now, place before, paint, then four for its shade and wheels.
const LALU: usize = 348;
const RIG: usize = LALU + CARS * 12;
const SUSPENSI: usize = RIG + CARS * 16;
const BDY: usize = SUSPENSI + CARS * 8;
/// Numbers in the frame's own buffer, and after them the noise and the soft light.
const THIRD: usize = BDY + 32;
const FL: usize = THIRD + 16;
const FN: usize = FL * 4 + 4096 + SOFT * 16;
/// Up to which distance the cars are drawn finely.
const HALUS: f64 = 30.0;

// ---------- matrices
fn cam_mat(k: &Kamera, fx: f64, fy: f64, jx: f64, jy: f64) -> M16 {
    let row = |v: V3| [v[0], v[1], v[2], -dot(v, k.c)];
    let (r, u, f) = (row(k.r), row(k.u), row(k.f));
    let i = [0, 1, 2, 3];
    m4([i.map(|i| r[i] * fx + f[i] * jx), i.map(|i| u[i] * fy + f[i] * jy), [0.0, 0.0, 0.0, NEAR], f])
}
fn halton(mut i: u32, b: u32) -> f64 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= b as f64;
        r += f * (i % b) as f64;
        i /= b;
    }
    r
}

/// What the address may set, read once.
struct Setelan {
    step: bool,
    off: bool,
    expo: f64,
    ev: f64,
    lx: f64,
    dark: bool,
    eye: f64,
    dbg: f64,
    lens: f64,
    wr: f64,
    haze: f64,
    shp: f64,
    motes: bool,
    ao: bool,
    ns: bool,
    halang: bool,
    lalu: bool,
    cut: Option<[u32; 4]>,
}
/// How long the graphics card and the script took, and how much was drawn.
#[derive(Default)]
pub struct Catatan {
    pub gpu: f64,
    pub parts: Vec<f64>,
    pub tris: f64,
    /// How long the script took for the body, for the shadow maps, for the picture, and for handing it all over.
    pub split: [f64; 4],
}
struct Pewaktu {
    qs: GpuQuerySet,
    qb: GpuBuffer,
    qr: Vec<(GpuBuffer, Rc<Cell<bool>>)>,
}

/// The pipelines by their place in the order.
struct Pipa {
    rider: usize,
    rider_s: usize,
    /// The cars: whole, fading from one form to the other, in the shade map, and their windows.
    mobil: usize,
    pudar: usize,
    mobil_s: usize,
    kaca: usize,
    sky: usize,
    dust: usize,
    wires: usize,
    marks: usize,
    haze: usize,
    haze_up: usize,
    ao: usize,
    ao_up: usize,
    cliff: usize,
    cliff_s: usize,
    car: usize,
    rig: usize,
    loose: usize,
    cone: usize,
    gull: usize,
    taa: usize,
    tile: usize,
    near: usize,
    blur: usize,
    blur2: usize,
    low: usize,
    both: usize,
    down: usize,
    up: usize,
    comp: usize,
    comp_h: Option<usize>,
    adapt: usize,
}
/// Everything that depends on the picture size: drawn at rw x rh, shown at cw x ch.
struct Ukuran {
    all: Vec<GpuTexture>,
    /// The last two pictures, steadied.
    his_t: [GpuTexture; 2],
    taa: [GpuBindGroup; 2],
    tile: GpuBindGroup,
    near: GpuBindGroup,
    blur: [GpuBindGroup; 2],
    blur2: [GpuBindGroup; 2],
    /// Where the picture is built up to more pixels than were drawn.
    up_: Option<Naik>,
    down: Vec<GpuBindGroup>,
    up: Vec<GpuBindGroup>,
    adapt: [GpuBindGroup; 2],
    comp: [GpuBindGroup; 2],
    eye: [GpuTextureView; 2],
    dep_: GpuBindGroup,
    dep0: GpuBindGroup,
    vol: GpuTextureView,
    ao: GpuTextureView,
    col: GpuTextureView,
    vl: GpuTextureView,
    dep: GpuTextureView,
    mb: GpuTextureView,
    mb1: GpuTextureView,
    tl: GpuTextureView,
    tn: GpuTextureView,
    his: [GpuTextureView; 2],
    bd: Vec<GpuTextureView>,
    bu: Vec<GpuTextureView>,
}
struct Naik {
    low: [GpuBindGroup; 2],
    both: [GpuBindGroup; 2],
    lr: GpuTextureView,
    fin: GpuTextureView,
    df: GpuTextureView,
}
struct Lepasan {
    l: Loose,
    buf: GpuBuffer,
    geo: Vec<Geo>,
}
/// Gulls over the water (Run::gulls): for each one its place, circle, speed and size. After them room for those that stand by the road.
struct Camar {
    vb: GpuBuffer,
    n: u32,
    own: u32,
}
type Empat = [[GpuBindGroup; 2]; 2];

pub struct Perender {
    pub kartu: Kartu,
    pub cv: HtmlCanvasElement,
    q: Setelan,
    pub stats: Rc<RefCell<Catatan>>,
    /// Leaves things out by name (the cost test), and a number for the shaders to show something else.
    pub no: Option<js_sys::RegExp>,
    pub dbg: Option<f64>,
    /// For looking at a car from close by in a test: eye, aim, opening, and whether from the other rider's. Places measured from the car, x right, y ahead, z up.
    pub eye: Option<(V3, V3, f64, bool)>,
    pub mutu: Mutu,
    path: Rc<Path>,
    /// What stands beside the road and stops a car.
    pub tepi: Rc<Tepi>,
    sun: V3,
    sun_e: V3,
    ns: f64,
    p: Panggung,
    // what moves
    warga: Kerumunan,
    motor: [Motor; 3],
    soft: Soft,
    pub debu: Debu,
    loose: Lepasan,
    gulls: Camar,
    /// Whoever sits in them: who, fine and plain. The cars: whose, fine and plain, body and glass.
    orang: [[Geo; 2]; 2],
    mobil: [[[Geo; 2]; 2]; 3],
    rigs: Vec<[Geo; 3]>,
    // buffers
    f_b: GpuBuffer,
    f_m: [GpuBuffer; 2],
    f_s: GpuBuffer,
    h_b: [GpuBuffer; 3],
    o_b: [GpuBuffer; 3],
    fx_p: GpuBuffer,
    fx_m: GpuBuffer,
    see: See,
    see_vb: GpuBuffer,
    // groups and pipelines
    bg: [Empat; 3],
    fbg: Empat,
    sbg: [GpuBindGroup; 3],
    lbg: GpuBindGroup,
    rbg: [GpuBindGroup; 3],
    obg: [GpuBindGroup; 3],
    dgl: GpuBindGroupLayout,
    pbgl: GpuBindGroupLayout,
    s_edge: GpuSampler,
    eyes: [GpuTexture; 2],
    t0: GpuTexture,
    pipa: Vec<GpuRenderPipeline>,
    x: Pipa,
    v_r: GpuTextureView,
    wide: Bayang,
    fine: Bayang,
    timer: Option<Pewaktu>,
    // the picture
    ctx: Option<GpuCanvasContext>,
    out: Option<GpuTexture>,
    /// Where the pictures of the warm-up go. Safari stops asking for pictures when the page shows some while the card still works on its programs, so nothing is shown before they are done.
    belakang: Option<GpuTexture>,
    fmt: String,
    glow: &'static str,
    pub hdr: bool,
    size: [u32; 4],
    s: Option<Ukuran>,
    prev: Option<View>,
    fr: u32,
    flip: usize,
    a: Box<[f32; FL]>,
}

/// How much of a thing shows, in 128ths, as the shaders read it: 0 all of it. Below nothing: what the other form leaves.
fn bagian(f: f32) -> u32 {
    if f >= 1.0 { 0 } else { max(1.0, round(f.abs() as f64 * 127.0)) as u32 | if f < 0.0 { 128 } else { 0 } }
}
fn regex_jenis(k: &str) -> bool {
    // Prop, Misc and FarT cut themselves out while they are coloured in
    matches!(k, "fsMisc" | "fsProp" | "fsFarT")
}
fn warna(l: &[&GpuTextureView], load: &str) -> js_sys::Array {
    larik(l.iter().map(|v| js!(view: *v, loadOp: load, storeOp: "store", clearValue: larik([0, 0, 0, 0]))))
}
fn dalam(v: &GpuTextureView, x: f64, load: &str, store: &str) -> Object {
    js!(view: v, depthClearValue: x, depthLoadOp: load, depthStoreOp: store)
}
fn lihat(t: &GpuTexture) -> Hasil<GpuTextureView> {
    t.create_view()
}
fn dua<T>(mut f: impl FnMut(usize) -> Hasil<T>) -> Hasil<[T; 2]> {
    Ok([f(0)?, f(1)?])
}

fn tiga<T>(mut f: impl FnMut(usize) -> Hasil<T>) -> Hasil<[T; 3]> {
    Ok([f(0)?, f(1)?, f(2)?])
}

/// What the workers and the files have brought, ready to be put on the card.
pub struct Isi {
    pub b: Bahan,
    pub orang: orang::Isi,
    pub ob: Gudang,
    pub mobil: mobil::Isi,
    pub mb: Gudang,
    pub env: (u32, Gudang),
    pub tree: [GpuTexture; 2],
    pub ground: [GpuTexture; 2],
    pub sky: GpuTexture,
    pub cliff: [GpuTexture; 2],
    pub prop: [GpuTexture; 2],
    pub art: GpuTexture,
    /// Colours and relief of the two who drive.
    pub kulit: GpuTexture,
    pub s_l: GpuSampler,
}
impl Isi {
    /// Empties what the workers have brought.
    fn buang(self) {
        self.b.buang();
        self.ob.buang();
        self.mb.buang();
        self.env.1.buang();
    }
}

/// How everything is drawn: the layouts and the programs. All of it follows from the run and the card alone, so it is asked for as soon as there is a card, while the world is still being built.
pub struct Cetakan {
    o: Pesanan,
    x: Pipa,
    solid: Vec<((bool, &'static str), usize, Option<usize>)>,
    /// Shade of what is there once and of copies, wide and fine, and that of leaves.
    shadow: [[usize; 2]; 2],
    leaf: [usize; 2],
    vb: Object,
    ib: [Object; 2],
    world_m: GpuShaderModule,
    l_b: GpuPipelineLayout,
    bgl: GpuBindGroupLayout,
    fgl: GpuBindGroupLayout,
    sbgl: GpuBindGroupLayout,
    lgl: GpuBindGroupLayout,
    rbgl: GpuBindGroupLayout,
    ogl: GpuBindGroupLayout,
    dgl: GpuBindGroupLayout,
    pbgl: GpuBindGroupLayout,
    fmt: String,
    glow: &'static str,
}
/// What the things that stand in the world are drawn with: whether there are copies, and the shader. One that is missing here is only asked for later.
const PADAT: [(bool, &str); 10] = [
    (false, "fsRoad"),
    (false, "fsTerr"),
    (false, "fsFar"),
    (false, "fsMisc"),
    (false, "fsSea"),
    (true, "fsLeaf"),
    (true, "fsTree"),
    (true, "fsRock"),
    (true, "fsMisc"),
    (true, "fsFarT"),
];
impl Cetakan {
    pub fn buat(k: &Kartu, tanya: &Tanya, r11: bool, mutu: Mutu) -> Hasil<Cetakan> {
        let off = tanya.on("step") || tanya.on("off");
        let glow = if r11 { "rg11b10ufloat" } else { HDR };
        let fmt = if off || k.gl.is_some() {
            "rgba8unorm".to_string()
        } else {
            JsValue::from(crate::web::window().navigator().gpu().get_preferred_canvas_format()).as_string().unwrap_or_default()
        };
        let front = || vec![b_buffer(0), b_sampler(1), b_sampler(2), b_compare(3), b_tex(4), b_array(5), b_depth(6), b_depth(7), b_depth(11)];
        let bgl = k.denah(front().into_iter().chain([b_tex(10)]).chain([8, 9, 12, 13, 15, 16, 17, 18, 19].map(b_array)))?;
        // the passes that only read depth and haze need less of it
        let fgl = k.denah(front())?;
        let sbgl = k.denah([b_buffer(0)])?;
        let lgl = k.denah([b_buffer(0), b_sampler(2), b_array(18)])?;
        let rbgl = k.denah([b_storage(0)])?;
        let ogl = k.denah([b_storage(0), b_array(1)])?;
        let dgl = k.denah([b_depth(0), b_tex(1), b_tex(2), b_tex(3)])?;
        let pbgl = k.denah([b_buffer(0), b_sampler(1), b_tex(2), b_tex(3), b_tex(4), b_depth(5), b_tex(6)])?;
        let [world_m, orang_m, mobil_m, post_m, fx_m_] = naskah(&crate::build::raise::karang(), mutu.hemat)?.map(|(l, c)| k.modul(&c, l));

        let vb = lapis(48, false, &[BASE[0], BASE[1], BASE[2], (5, 40, "float16x4")]);
        let ib0 = lapis(40, false, &BASE);
        let ib1 = lapis(KELUAR * 4, true, &[(3, 0, "float32x4"), (4, 16, "unorm8x4"), (5, 20, "float16x4"), (6, 28, "float32")]);
        let cb1 = lapis(KELUAR * 4, true, &[(3, 0, "float32x4"), (4, 16, "unorm8x4"), (6, 28, "float32")]);
        let cb2 = lapis(8, false, &[(5, 0, "float16x4")]);
        let ovb = lapis(
            orang::SUDUT,
            false,
            &[(0, 0, "snorm16x4"), (1, 8, "snorm16x2"), (2, 12, "unorm16x2"), (3, 16, "uint8x4"), (4, 20, "unorm8x4"), (5, 24, "uint8x4")],
        );
        let mvb = lapis(mobil::SUDUT, false, &[(0, 0, "snorm16x4"), (1, 8, "snorm16x2"), (2, 12, "uint8x4")]);
        let lvb1 = lapis(FLOATS * 4, true, &[0, 1, 2, 3, 4].map(|i| (3 + i, i * 16, "float32x4")));
        let gvb = lapis(32, true, &[(3, 0, "float32x4"), (4, 16, "float32x4")]);
        let ds = || Some(uji_dalam("greater", true));
        let sh = || {
            let o = uji_dalam("less", true);
            set(&o, "depthBias", 1);
            set(&o, "depthBiasSlopeScale", 1.5);
            Some(o)
        };
        let warna = |f: &str| js!(format: f);
        let campur = |f: &str, color: Object, alpha: Object| js!(format: f, blend: js!(color: color, alpha: alpha));
        let tg = [warna(HDR), warna(HDR)];
        let (l_b, l_br, l_bo, l_s, l_sr, l_so, l_l, l_f, l_p) = (
            k.pl(&[&bgl]),
            k.pl(&[&bgl, &rbgl]),
            k.pl(&[&bgl, &ogl]),
            k.pl(&[&sbgl]),
            k.pl(&[&sbgl, &rbgl]),
            k.pl(&[&sbgl, &ogl]),
            k.pl(&[&lgl]),
            k.pl(&[&fgl, &dgl]),
            k.pl(&[&pbgl]),
        );
        let o = Pesanan::default();
        let keep = || faktor("zero", "one");
        let over = || faktor("one", "one-minus-src-alpha");
        let times = || faktor("dst", "zero");

        let shadow = [(&vb, "vsS", "vsN"), (&ib0, "vsIS", "vsIN")].map(|(v, s, n)| {
            let l = if std::ptr::eq(v, &vb) { vec![&vb] } else { vec![&ib0, &ib1] };
            [s, n].map(|vs| o.buat(k, &l_s, &world_m, vs, None, &l, sh(), &[]))
        });
        let leaf = ["vsLS", "vsLN"].map(|vs| o.buat(k, &l_l, &world_m, vs, Some("fsLS"), &[&ib0, &ib1], sh(), &[]));
        let full = |fs: &str, f: &str, blend: Option<[Object; 2]>| {
            let vs = if fs == "fsV" { "vsHaze" } else { "vsV" };
            let d = blend.as_ref().map(|_| uji_dalam("always", false));
            let t = blend.map_or_else(|| warna(f), |[c, a]| campur(f, c, a));
            o.buat(k, &l_f, &fx_m_, vs, Some(fs), &[], d, &[t])
        };
        let haze = full("fsV", HDR, None);
        let haze_up = full("fsU", HDR, Some([faktor("one", "one"), keep()]));
        let ao = full("fsA", "rg16float", None);
        let ao_up = full("fsB", HDR, Some([times(), keep()]));
        let air = |vs: &str, fs: &str, v: &Object, d: &str, color: Object| {
            o.buat(k, &l_f, &fx_m_, vs, Some(fs), &[v], Some(uji_dalam(d, false)), &[campur(HDR, color, keep())])
        };
        let f4 = |l: u32, o: u32| (l, o, "float32x4");
        let dust = air("vsP", "fsP", &lapis(PS * 4, true, &[f4(0, 0), f4(1, 16), f4(2, 32)]), "greater", over());
        let marks = air("vsM", "fsM", &lapis(MS * 4, true, &[f4(0, 0), f4(1, 16)]), "greater", times());
        let wires = air("vsW", "fsW", &ib0, "always", times());
        let pp = |fs: &str, f: &str, vs: &str, d: Option<Object>| o.buat(k, &l_p, &post_m, vs, Some(fs), &[], d, &[warna(f)]);
        let bright = k.gl.is_none() && bright(off, tanya);
        let post = ["taa", "tile", "near", "blur", "blur2", "low"].map(|fs| pp(fs, HDR, "vs", None));
        let both = pp("both", HDR, "vs", Some(uji_dalam("always", true)));
        let (down, up) = (pp("down", glow, "vs", None), pp("up", glow, "vs", None));
        let comp = pp("comp", &fmt, "vsC", None);
        let comp_h = bright.then(|| pp("comp", HDR, "vsC", None));
        let adapt = pp("adapt", HDR, "vs", None);
        let glass = [campur(HDR, over(), keep()), js!(format: HDR, writeMask: 0)];
        let x = Pipa {
            rider: o.buat(k, &l_bo, &orang_m, "vsOrang", Some("fsOrang"), &[&ovb], ds(), &tg),
            rider_s: o.buat(k, &l_so, &orang_m, "vsOrangS", None, &[&ovb], sh(), &[]),
            mobil: o.buat(k, &l_br, &mobil_m, "vsMobil", Some("fsMobil"), &[&mvb], ds(), &tg),
            pudar: o.buat(k, &l_br, &mobil_m, "vsMobil", Some("fsPudar"), &[&mvb], ds(), &tg),
            mobil_s: o.buat(k, &l_sr, &mobil_m, "vsMobilS", None, &[&mvb], sh(), &[]),
            kaca: o.buat(k, &l_br, &mobil_m, "vsMobil", Some("fsKaca"), &[&mvb], Some(uji_dalam("greater", false)), &glass),
            sky: o.buat(k, &l_b, &world_m, "vsSky", Some("fsSky"), &[], Some(uji_dalam("equal", false)), &tg),
            dust,
            wires,
            marks,
            haze,
            haze_up,
            ao,
            ao_up,
            cliff: o.buat(k, &l_b, &world_m, "vsI", Some("fsCliff"), &[&ib0, &cb1, &cb2], ds(), &tg),
            cliff_s: o.buat(k, &l_s, &world_m, "vsIS", None, &[&ib0, &ib1], sh(), &[]),
            car: o.buat(k, &l_b, &world_m, "vsCar", Some("fsCar"), &[&ib0], ds(), &tg),
            rig: o.buat(k, &l_b, &world_m, "vsRig", Some("fsMisc"), &[&ib0], ds(), &tg),
            loose: o.buat(k, &l_b, &world_m, "vsLoose", Some("fsRock"), &[&ib0, &lvb1], ds(), &tg),
            cone: o.buat(k, &l_b, &world_m, "vsLoose", Some("fsCone"), &[&ib0, &lvb1], ds(), &tg),
            gull: o.buat(k, &l_b, &world_m, "vsGull", Some("fsGull"), &[&gvb], ds(), &tg),
            taa: post[0],
            tile: post[1],
            near: post[2],
            blur: post[3],
            blur2: post[4],
            low: post[5],
            both,
            down,
            up,
            comp,
            comp_h,
            adapt,
        };
        let mut c =
            Cetakan { o, x, solid: vec![], shadow, leaf, vb, ib: [ib0, ib1], world_m, l_b, bgl, fgl, sbgl, lgl, rbgl, ogl, dgl, pbgl, fmt, glow };
        for (inst, fs) in PADAT {
            c.padat(k, inst, fs);
        }
        c.o.jaga();
        Ok(c)
    }
    /// The program for something solid, and the one that cuts its leaves out first.
    fn padat(&mut self, k: &Kartu, inst: bool, fs: &'static str) -> (usize, Option<usize>) {
        let key = (inst, fs);
        if let Some(q) = self.solid.iter().find(|q| q.0 == key) {
            return (q.1, q.2);
        }
        let ib = [&self.ib[0], &self.ib[1]];
        let (vs, vbs) = if inst { ("vsI", &ib[..]) } else { ("vs", &[&self.vb][..]) };
        let cut = fs == "fsTree";
        let ds = uji_dalam(if cut { "equal" } else { "greater" }, !cut);
        let a = self.o.buat(k, &self.l_b, &self.world_m, vs, Some(fs), vbs, Some(ds), &[js!(format: HDR), js!(format: HDR)]);
        let none = [js!(format: HDR, writeMask: 0), js!(format: HDR, writeMask: 0)];
        let z = cut.then(|| self.o.buat(k, &self.l_b, &self.world_m, "vsI", Some("fsTreeZ"), &ib, Some(uji_dalam("greater", true)), &none));
        self.solid.push((key, a, z));
        (a, z)
    }
}

impl Perender {
    pub async fn new(
        kartu: Kartu,
        cv: HtmlCanvasElement,
        tanya: &Tanya,
        mut c: Cetakan,
        isi: Isi,
        muat: &Muat,
        path: Rc<Path>,
        ts: bool,
        mutu: Mutu,
    ) -> Hasil<Perender> {
        let k = &kartu;
        let (fmt, glow) = (c.fmt.clone(), c.glow);
        let b = &isi.b;
        let w = &b.w;
        let step = tanya.on("step");
        let q = Setelan {
            step,
            off: step || tanya.on("off"),
            expo: tanya.num("exp", 1.0) * 1.15 / (w.sunE[1] * w.sun[2] + w.Es[1]),
            ev: tanya.num("ev", 1.0),
            lx: tanya.num("lx", 28.0),
            dark: tanya.on("dark"),
            eye: tanya.num("eye", 0.0),
            dbg: tanya.num("dbg", 0.0),
            lens: tanya.num("lens", 0.05),
            wr: tanya.num0("wr", 1.0),
            haze: tanya.num("haze", 6.0),
            shp: tanya.num("shp", 0.73),
            motes: !tanya.is("motes", "0"),
            ao: !tanya.is("ao", "0"),
            ns: !tanya.is("ns", "0"),
            halang: !tanya.is("halang", "0"),
            lalu: !tanya.is("lalu", "0"),
            cut: tanya
                .get("cut")
                .filter(|_| step)
                .and_then(|c| c.split(',').map(|x| x.trim().parse().ok()).collect::<Option<Vec<u32>>>()?.try_into().ok()),
        };
        let skip = tanya.get("skip").filter(|s| step && !s.is_empty()).map(|s| js_sys::RegExp::new(&s, ""));
        let tepi = Rc::new(Tepi::baru(&path, b.things(), &b.rails()));
        let mut p = Panggung::new(k, b, &path, |n| skip.as_ref().is_some_and(|r| r.test(n)))?;
        let sky_t = k.e9(&b.wb.iris(w.sky, 256 * 128 * 4), 256, 128, 1, "2d")?;
        let (layers, env) = (isi.env.0 * 6, &isi.env.1);
        let env_t = k.e9(&env.0, 64, 32 * 12, layers.div_ceil(12), "2d-array")?;
        // ---------- targets
        let t = |w: u32, h: u32, f: &str| k.tekstur(w, h, f, SASARAN);
        let sh_r = t(mutu.peta * 3, mutu.peta, DEPTH)?;
        let maps = |_| t(mutu.peta, mutu.peta, DEPTH);
        let (sh_w, sh_n) = (dua(maps)?, dua(maps)?);
        let ctx = if q.off {
            None
        } else if let Some(gl) = &k.gl {
            Some(gl.clone())
        } else {
            let c: GpuCanvasContext = cv.get_context("webgpu")?.ok_or_else(|| salah("no webgpu canvas"))?.unchecked_into();
            c.configure(&sebagai(js!(device: &k.d, format: &fmt)))?;
            Some(c)
        };
        // ---------- numbers and groups
        let uni = || k.kosong(FN, BU::UNIFORM | BU::COPY_DST);
        // Each rival has its own view of the frame. The world shadow pass has its own copy as well.
        let (f_b, f_m, f_s) = (uni()?, dua(|_| uni())?, uni()?);
        for b in [&f_b, &f_m[0], &f_m[1], &f_s] {
            k.tulis(b, FL * 4, &NOISE);
        }
        let s_l = &isi.s_l;
        let s_w = k.sampler(
            js!(magFilter: "linear", minFilter: "linear", mipmapFilter: "linear", addressModeU: "repeat", addressModeV: "repeat", maxAnisotropy: 8),
        );
        let s_c = k.sampler(js!(magFilter: "linear", minFilter: "linear", compare: "less-equal"));
        // for whole pictures, whose left edge has nothing to do with the right one
        let s_edge = k.sampler(js!(magFilter: "linear", minFilter: "linear"));
        let flat = |t: &GpuTexture| pandang(t, "2d");
        let arr = |t: &GpuTexture| pandang(t, "2d-array");
        let head = |f: &GpuBuffer, w: usize, n: usize| -> Hasil<Vec<(u32, JsValue)>> {
            Ok(vec![
                (0, res(f)),
                (1, s_l.into()),
                (2, (&s_w).into()),
                (3, (&s_c).into()),
                (4, (&sky_t).into()),
                (5, (&env_t).into()),
                (6, flat(&sh_r)?.into()),
                (7, flat(&sh_w[w])?.into()),
                (11, flat(&sh_n[n])?.into()),
            ])
        };
        let bg = tiga(|m| {
            dua(|w| {
                dua(|n| {
                    let mut l = head([&f_b, &f_m[0], &f_m[1]][m], w, n)?;
                    l.push((10, flat(&isi.sky)?.into()));
                    let t = [
                        &isi.ground[0],
                        &isi.ground[1],
                        &isi.cliff[0],
                        &isi.cliff[1],
                        &isi.prop[0],
                        &isi.prop[1],
                        &isi.art,
                        &isi.tree[0],
                        &isi.tree[1],
                    ];
                    for (i, t) in [8, 9, 12, 13, 15, 16, 17, 18, 19].into_iter().zip(t) {
                        l.push((i, arr(t)?.into()));
                    }
                    Ok(k.ikat(&c.bgl, l))
                })
            })
        })?;
        let fbg = dua(|w| dua(|n| Ok(k.ikat(&c.fgl, head(&f_b, w, n)?))))?;
        let sbg = [&f_s, &f_m[0], &f_m[1]].map(|b| k.ikat(&c.sbgl, [(0, res(b))]));
        let lbg = k.ikat(&c.lgl, [(0, res(&f_s)), (2, (&s_w).into()), (18, arr(&isi.tree[0])?.into())]);
        let h_b = tiga(|_| k.kosong(FLOATS_H * 4, BU::STORAGE | BU::COPY_DST))?;
        let o_b = tiga(|_| k.kosong(orang::FLOATS * 4, BU::STORAGE | BU::COPY_DST))?;
        let rbg = h_b.each_ref().map(|b| k.ikat(&c.rbgl, [(0, res(b))]));
        let kulit = arr(&isi.kulit)?;
        let obg = o_b.each_ref().map(|b| k.ikat(&c.ogl, [(0, res(b)), (1, (&kulit).into())]));

        for w in &mut p.world {
            (w.p, w.pz) = c.padat(k, w.inst.is_some(), w.fs);
            w.last = regex_jenis(w.fs);
            [w.ps, w.pn] = if w.leaf { c.leaf } else { c.shadow[w.inst.is_some() as usize] };
        }
        // the order things are drawn in: leaves are cut out first (pz), then comes all that is solid, then the leaves are coloured in where they still are in front, and last what cuts itself out while it is coloured in.
        // that pays where crowns stand in front of much (Run::crowns). elsewhere most trees stand behind the slope and would be cut out for nothing, so there what is solid comes first
        // what covers much and lies near goes first, so that the dots behind it are never painted
        const URUT: [&str; 6] = ["fsRock", "fsRoad", "fsTerr", "fsLeaf", "fsSea", "fsFar"];
        p.world.sort_by_key(|w| (w.last, URUT.iter().position(|u| *u == w.fs).unwrap_or(URUT.len())));
        let warga = Kerumunan::baru(&path, &p.world);
        // ---------- what moves: the cars with whoever sits in them, the others on the road, stones and cones, gulls
        let orang = dua(|i| dua(|l| k.geo_potong(&isi.ob, &isi.orang.bentuk[i][l], orang::SUDUT)))?;
        let mata = isi.orang.titik.map(|t| mul(add(t[TITIK], t[TITIK + 1]), 0.5));
        let mobil = tiga(|i| dua(|l| dua(|g| k.geo_potong(&isi.mb, &isi.mobil[i][l][g], mobil::SUDUT))))?;
        let made =
            |(v, i): (Vec<f32>, Vec<u32>)| -> Hasil<Geo> { Ok(Geo { vb: k.buf(&v, BU::VERTEX)?, ib: k.buf(&i, BU::INDEX)?, n: i.len() as u32 }) };
        let rigs = ARMADA
            .iter()
            .map(|q| if q.nama.is_empty() { tiga(|l| made(wagon(false, l))) } else { tiga(|l| b.geo(k, &crate::build::model::nama(q.nama, l))) })
            .collect::<Hasil<Vec<_>>>()?;
        let mut geo = KINDS.iter().map(|n| b.geo_batu(k, n)).collect::<Hasil<Vec<_>>>()?;
        let mut kinds: Vec<Rupa> = KINDS.iter().map(|n| Rupa { s: shape(&b.pts_batu(n).unwrap_or_default()), sit: true, n: 0, at: 0 }).collect();
        let kerucut = cone();
        let mut s = shape(&kerucut.0);
        s.c = [0.0, 0.0, 0.36];
        kinds.push(Rupa { s, sit: false, n: 0, at: 0 });
        geo.push(made(kerucut)?);
        let loose = Lepasan { l: Loose::new(kinds), buf: k.kosong(FLOATS * MOST * 4, BU::VERTEX | BU::COPY_DST)?, geo };
        let probes = &w.probes;
        let soft = Soft::new(
            Titik { ds: probes.ds, n: probes.n, u: probes.u.to_vec(), h: probes.h },
            &b.wb.salin_u32(probes.off, probes.n * probes.u.len() * probes.h.len() * 6),
            path.clone(),
        ); // light.rs: the light round them and the shade under them
        let two = |t: &[GpuTexture; 2]| dua(|i| lihat(&t[i]));
        let timer = if ts {
            Some(Pewaktu {
                qs: k.d.create_query_set(&sebagai(js!(type: "timestamp", count: 12)))?,
                qb: k.kosong(96, BU::QUERY_RESOLVE | BU::COPY_SRC)?,
                qr: (0..3).map(|_| Ok((k.kosong(96, BU::MAP_READ | BU::COPY_DST)?, Rc::default()))).collect::<Hasil<_>>()?,
            })
        } else {
            None
        };
        muat.phase("Menyiapkan tampilan", DITATA);
        // all of it lies on the card now
        let (sun, sun_e, ns) = (w.sun, w.sunE, w.ns as f64);
        isi.buang();
        let pipa = c.o.jadi(|k| muat.sampai(mix(DITATA, DISIAPKAN, k))).await?;
        Ok(Perender {
            q,
            stats: Rc::default(),
            no: None,
            dbg: None,
            eye: None,
            mutu,
            tepi,
            sun,
            sun_e,
            ns,
            wide: Bayang::new(&p.world, two(&sh_w)?, true),
            fine: Bayang::new(&p.world, two(&sh_n)?, false),
            v_r: lihat(&sh_r)?,
            p,
            warga,
            motor: [0, 1, 2].map(|i| Motor::new(path.clone(), MOBIL[i], i, mata[i.min(1)])),
            soft,
            debu: Debu::default(),
            loose,
            gulls: camar(k, &path)?,
            orang,
            mobil,
            rigs,
            f_b,
            f_m,
            f_s,
            h_b,
            o_b,
            fx_p: k.kosong(NP * PS * 4, BU::VERTEX | BU::COPY_DST)?,
            fx_m: k.kosong(NM * MS * 4, BU::VERTEX | BU::COPY_DST)?,
            see: See::default(),
            see_vb: k.kosong(CAP * KELUAR * 4, BU::VERTEX | BU::COPY_DST)?,
            bg,
            fbg,
            sbg,
            lbg,
            rbg,
            obg,
            dgl: c.dgl,
            pbgl: c.pbgl,
            s_edge,
            eyes: dua(|_| t(1, 1, HDR))?,
            t0: t(1, 1, HDR)?,
            pipa,
            x: c.x,
            timer,
            ctx,
            out: None,
            belakang: None,
            fmt,
            glow,
            hdr: false,
            size: [0; 4],
            s: None,
            prev: None,
            fr: 0,
            flip: 0,
            a: Box::new([0.0; FL]),
            path,
            cv,
            kartu,
        })
    }
    // ---------- sizes: the picture is drawn at RW x RH and shown at the canvas size
    pub fn size(&self) -> [u32; 4] {
        self.size
    }
    fn target_out(&self, hdr: bool) -> Hasil<GpuTexture> {
        self.kartu.tekstur(self.size[2], self.size[3], if hdr { HDR } else { &self.fmt }, TU::RENDER_ATTACHMENT | TU::COPY_SRC)
    }
    pub fn bright(&self, tanya: &Tanya) -> bool {
        self.kartu.gl.is_none() && bright(self.q.off, tanya)
    }
    /// On a screen that can go brighter than white, the sun, its path on the sea and the shine on the road do. Everything below white stays as it is.
    pub fn light(&mut self, on: bool, tanya: &Tanya) -> bool {
        let on = on && self.x.comp_h.is_some() && self.bright(tanya);
        if on != self.hdr {
            self.hdr = on;
            if self.out.is_some() {
                self.out = self.target_out(on).ok();
            }
            if self.belakang.is_some() {
                self.sembunyi(true);
            }
            if let Some(c) = &self.ctx {
                let o = js!(device: &self.kartu.d, format: if on { HDR } else { &self.fmt });
                if on {
                    set(&o, "toneMapping", js!(mode: "extended"));
                }
                let _ = c.configure(&sebagai(o));
            }
        }
        self.hdr
    }
    /// Draws behind the page instead of on it, or on it again. WebGL draws into a picture of its own either way.
    pub fn sembunyi(&mut self, ya: bool) {
        if let Some(t) = self.belakang.take() {
            t.destroy();
        }
        if ya && self.ctx.is_some() && self.kartu.gl.is_none() {
            self.belakang = self.target_out(self.hdr).ok();
        }
    }
    pub fn set_size(&mut self, cw: u32, ch: u32, sc: f64) -> Hasil<()> {
        let same = self.s.is_some() && self.size[2..] == [cw, ch];
        if !same {
            self.cv.set_width(cw);
            self.cv.set_height(ch);
        }
        let dim = |x: u32| max(64.0, round(x as f64 * sc)) as u32;
        let (rw, rh) = (dim(cw), dim(ch));
        self.size = [rw, rh, cw, ch];
        let bigger = cw as f64 > rw as f64 * 1.02;
        let (hw, hh) = if bigger { (cw, ch) } else { (rw, rh) };
        // what the last pictures left behind is as large as the screen, however large they were drawn. where that stays as it is, so does the picture: the size can change in the middle of a ride
        let kept = self.s.as_ref().map(|s| s.his_t.clone()).filter(|t| same && t[0].width() == hw && t[0].height() == hh);
        for t in self.s.iter().flat_map(|s| s.all.iter().chain(if kept.is_some() { &[][..] } else { &s.his_t[..] })) {
            t.destroy();
        }
        let all = RefCell::new(vec![]);
        let k = &self.kartu;
        let n = |w: u32, h: u32, f: &str| -> Hasil<GpuTexture> {
            let t = k.tekstur(w, h, f, SASARAN)?;
            all.borrow_mut().push(t.clone());
            Ok(t)
        };
        let (col, vl, dep) = (n(rw, rh, HDR)?, n(rw, rh, HDR)?, n(rw, rh, DEPTH)?);
        let stays = kept.is_some();
        let his = match kept {
            Some(t) => t,
            None => dua(|_| k.tekstur(hw, hh, HDR, SASARAN))?,
        };
        let (mb, mb1) = (n(rw, rh, HDR)?, n(rw, rh, HDR)?);
        let up = if bigger { Some((n(rw, rh, HDR)?, n(cw, ch, HDR)?, n(cw, ch, DEPTH)?)) } else { None };
        let vol = n(rw.div_ceil(3), rh.div_ceil(3), HDR)?;
        let ao = n(rw.div_ceil(2), rh.div_ceil(2), "rg16float")?;
        let (tw, th) = (rw.div_ceil(16), rh.div_ceil(16));
        let (tl, tn) = (n(tw, th, HDR)?, n(tw, th, HDR)?);
        let (mut bd, mut bu) = (vec![], vec![]);
        for i in 1..=7 {
            let (w, h) = ((rw >> i).max(2), (rh >> i).max(2));
            bd.push(n(w, h, self.glow)?);
            bu.push(n(w, h, self.glow)?);
        }
        if self.q.off {
            self.out = Some(self.target_out(self.hdr)?);
        }
        if let Some(t) = self.belakang.take() {
            t.destroy();
            self.belakang = Some(self.target_out(self.hdr)?);
        }
        let flat = |t: &GpuTexture| pandang(t, "2d").map(JsValue::from);
        let t0 = &self.t0;
        let pg = |a: &GpuTexture, b: &GpuTexture, c: Option<&GpuTexture>, d: Option<&GpuTexture>| -> Hasil<GpuBindGroup> {
            Ok(k.ikat(
                &self.pbgl,
                [
                    (0, res(&self.f_b)),
                    (1, (&self.s_edge).into()),
                    (2, flat(a)?),
                    (3, flat(b)?),
                    (4, flat(c.unwrap_or(&vl))?),
                    (5, flat(&dep)?),
                    (6, flat(d.unwrap_or(t0))?),
                ],
            ))
        };
        let last = |i: usize| up.as_ref().map_or(&his[i], |u| &u.0);
        let views = |l: &[GpuTexture]| l.iter().map(lihat).collect::<Hasil<Vec<_>>>();
        let dg = |l: [&GpuTexture; 4]| -> Hasil<GpuBindGroup> {
            Ok(k.ikat(&self.dgl, [(0, flat(l[0])?), (1, flat(l[1])?), (2, flat(l[2])?), (3, flat(l[3])?)]))
        };
        let eye = &self.eyes;
        let s = Ukuran {
            taa: dua(|i| pg(&col, &his[1 - i], None, None))?,
            tile: pg(&col, &col, None, None)?,
            near: pg(&tl, &tl, None, None)?,
            blur: dua(|i| pg(last(i), &tn, None, None))?,
            blur2: dua(|i| pg(&mb1, &tn, None, Some(last(i))))?,
            up_: match &up {
                Some((lr, fin, df)) => Some(Naik {
                    low: dua(|i| pg(&his[i], &his[i], None, None))?,
                    both: dua(|i| pg(&his[i], &mb, None, None))?,
                    lr: lihat(lr)?,
                    fin: lihat(fin)?,
                    df: lihat(df)?,
                }),
                None => None,
            },
            down: (0..7).map(|i| if i > 0 { pg(&bd[i - 1], &bd[i - 1], None, None) } else { pg(&mb, &mb, None, None) }).collect::<Hasil<_>>()?,
            up: (0..6).map(|i| pg(&bd[i], if i == 5 { &bd[6] } else { &bu[i + 1] }, None, None)).collect::<Hasil<_>>()?,
            adapt: dua(|i| pg(t0, t0, Some(&bd[6]), Some(&eye[1 - i])))?,
            comp: dua(|i| pg(up.as_ref().map_or(&mb, |u| &u.1), &bu[0], Some(&eye[i]), Some(&bu[3])))?,
            eye: dua(|i| lihat(&eye[i]))?,
            dep_: dg([&dep, &vol, &vl, &ao])?,
            dep0: dg([&dep, t0, t0, t0])?,
            vol: lihat(&vol)?,
            ao: lihat(&ao)?,
            col: lihat(&col)?,
            vl: lihat(&vl)?,
            dep: lihat(&dep)?,
            mb: lihat(&mb)?,
            mb1: lihat(&mb1)?,
            tl: lihat(&tl)?,
            tn: lihat(&tn)?,
            his: dua(|i| lihat(&his[i]))?,
            bd: views(&bd)?,
            bu: views(&bu)?,
            all: all.take(),
            his_t: his,
        };
        self.s = Some(s);
        if !stays {
            self.prev = None;
        }
        Ok(())
    }
    /// The next picture has nothing to do with the last one.
    pub fn cut(&mut self) {
        self.prev = None;
        self.fr = 0;
        self.debu.fx.clear();
    }
    /// The cost test leaves things out by name.
    fn on(&self, n: &str) -> bool {
        !self.no.as_ref().is_some_and(|r| r.test(n))
    }
    // ---------- pose: the cars with whoever sits in them (chassis.rs), and what becomes of the player's in a crash (tumble.rs)
    fn pose(&mut self, g: &mut Ride, v: &View, dt: f64) {
        let sim = g.fall.as_ref().and_then(|f| f.sim.as_ref());
        self.pose_one(g.slot, &Sikap { r: &v.r, life: &v.life, sim, rusak: sim.map_or(&g.rusak, |s| &s.rusak), depth: v.depth, v: v.v, t: v.t }, dt);
    }
    fn pose_mate(&mut self, r: &Ride, m: &Lawan, dt: f64) {
        let sim = r.fall.as_ref().and_then(|f| f.sim.as_ref());
        self.pose_one(r.slot, &Sikap { r: &m.r, life: &m.life, sim, rusak: sim.map_or(&r.rusak, |s| &s.rusak), depth: m.depth, v: m.v, t: m.t }, dt);
    }
    fn pose_one(&mut self, i: usize, v: &Sikap, dt: f64) {
        let m = &mut self.motor[i];
        let car = m.pose(v, dt);
        self.kartu.tulis(&self.h_b[i], 0, &m.data);
        self.kartu.tulis(&self.o_b[i], 0, &m.orang);
        self.soft.body(i, &car, m.ukuran);
    }
    pub fn smoke(&mut self, g: &mut Ride, cur: &View, dt: f64) {
        self.pose(g, cur, dt);
        let mate = self.on("MATE");
        self.debu.smoke(g, cur, &self.motor, mate, dt, self.mutu.hemat);
    }
    fn eyed(&self, g: &Ride, cur: &mut View) {
        let Some((at, to, fov, mate)) = self.eye.filter(|_| self.q.step) else { return };
        let mut m = cur.mate.as_ref().filter(|_| mate).map_or(cur.r.m, |m| m.r.m);
        let r = g.mate.as_ref().filter(|_| mate).map_or(g, |m| &m.r);
        if let Some(q) = r.fall.as_ref().and_then(|f| f.sim.as_ref()).map(|s| s.matrix()) {
            // a wreck is looked at from beside it, however it lies
            let l = nz(hypot(&[q[4], q[5]]), 1.0);
            let (x, y) = (q[4] / l, q[5] / l);
            m = [y, -x, 0.0, 0.0, x, y, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, q[12], q[13], q[14], 1.0];
        }
        let p = |a: V3| [0, 1, 2].map(|i| m[12 + i] + m[i] * a[0] + m[4 + i] * a[1] + m[8 + i] * a[2]);
        let c = p(at);
        let d = sub(p(to), c);
        let l = hypot(&d);
        let f = d.map(|v| v / l);
        let k = hypot(&[f[0], f[1]]);
        let r = [f[1] / k, -f[0] / k, 0.0];
        cur.c = Kamera { c, f, r, u: cross(r, f), fov: nz(fov, 40.0) };
    }
    fn put(&mut self, o: usize, a: &[f64]) {
        for (to, x) in self.a[o..].iter_mut().zip(a) {
            *to = *x as f32;
        }
    }
    fn put32(&mut self, o: usize, a: &[f32]) {
        self.a[o..o + a.len()].copy_from_slice(a);
    }
    // ---------- one frame
    pub fn frame(&mut self, g: &mut Ride, mut cur: View, dt: f64, clock: f64, slow: f64) -> Hasil<()> {
        if self.s.is_none() {
            return Ok(());
        }
        if !self.q.lalu {
            cur.cars.clear();
        }
        self.eyed(g, &mut cur);
        // Never blend opposite views in temporal AA or motion blur. Keep
        // existing particles in the world when glancing back and returning.
        if self.prev.as_ref().is_some_and(|p| dot(p.c.f, cur.c.f) < 0.0) {
            self.prev = None;
            self.fr = 0;
        }
        let t0 = kini();
        let first = self.prev.is_none();
        if first {
            self.motor.iter_mut().for_each(|m| m.fresh = true);
        }
        let [rw, rh, cw, ch] = self.size.map(|x| x as f64);
        let n = self.fr;
        let jn = n % (if self.s.as_ref().is_some_and(|s| s.up_.is_some()) { 32 } else { 16 }) + 1;
        let (jx, jy) = (halton(jn, 2) - 0.5, halton(jn, 3) - 0.5);
        let c = cur.c;
        // the picture before this one: its camera, the car, the others on the road
        let (q, was_m) = self.prev.as_ref().map_or((c, cur.r.m), |p| (p.c, p.r.m));
        let fx = 1.0 / tan((c.fov * PI) / 360.0);
        let fy = (fx * rw) / rh;
        let gx = 1.0 / tan((q.fov * PI) / 360.0);
        let gy = (gx * rw) / rh;
        let s = cur.r.s;
        let sun = self.sun;
        self.put32(0, &cam_mat(&c, fx, fy, (2.0 * jx) / rw, (-2.0 * jy) / rh));
        self.put32(16, &cam_mat(&c, fx, fy, 0.0, 0.0));
        self.put32(32, &cam_mat(&q, gx, gy, 0.0, 0.0));
        let (half, hv) = (2.42, 1.22);
        let fallen = g.fall.as_ref().and_then(|f| f.p.map(|p| (p, f.off)));
        let mut mobil = vec![(s, fallen.map_or(cur.r.p, |(p, _)| p), cur.r.f, g.half)];
        let others = [cur.mate.clone(), cur.third.clone()].map(|r| r.filter(|_| self.on("MATE")));
        // Draw order starts with the camera car. Mesh, driver, and light indices
        // stay with the assigned car even when a different driver has the camera.
        let models = [g.slot, g.rival(0).map_or(1, |r| r.slot), g.rival(1).map_or(2, |r| r.slot)];
        for (i, m) in others.iter().enumerate() {
            if let Some(m) = m {
                mobil.push((m.r.s, m.r.p, m.r.f, MOBIL[models[i + 1]].setengah));
            }
        }
        self.warga.frame(&mut self.p.world, &mobil, dt);
        let light_of = |r: &Root| ortho(add(r.p, mul(r.up, 0.62)), sun, half, 2.9, 14.0, hv);
        self.put32(48, &fallen.map_or_else(|| light_of(&cur.r), |(p, _)| ortho(add(p, [0.0, 0.0, 0.25]), sun, half, 2.9, 14.0, hv)));
        self.wide.steer(sun, &self.path, s, first);
        if self.q.ns {
            self.fine.steer(sun, &self.path, s, first);
        }
        let set = &self.q;
        let expo = set.ev * set.expo;
        let bright = if self.hdr {
            3.5
        } else if set.dark {
            -3.5
        } else {
            1.0
        };
        // how far somebody has fallen off the road and down the bank, 0 to 1
        let down = fallen.map_or(0.0, |(p, off)| max(sst(2.0, 7.0, off), sst(1.0, 4.0, self.path.at(s).z - p[2])));
        let (lx, eye, ns) = (set.lx, set.eye, set.ns);
        let (fine_m, wide_m) = (self.fine.m, self.wide.m);
        self.put32(208, &fine_m);
        let (gw, gn) = (self.wide.geser(&self.path, s), self.fine.geser(&self.path, s));
        self.put(192, &[gw[0], gw[1], gn[0], gn[1]]);
        self.put(224, &[0.024 / (2.0 * NH), 0.02 / (2.0 * NV), 0.00022, if ns { 1.0 } else { 0.0 }]);
        self.put32(64, &wide_m);
        self.put(80, &cur.r.m);
        self.put(96, &was_m);
        let (cr, cu, qr, qu) = (mul(c.r, 1.0 / fx), mul(c.u, 1.0 / fy), mul(q.r, 1.0 / gx), mul(q.u, 1.0 / gy));
        let e = self.sun_e;
        #[rustfmt::skip]
        self.put(112, &[
            c.c[0], c.c[1], c.c[2], expo,
            q.c[0], q.c[1], q.c[2], lx,
            cr[0], cr[1], cr[2], 2.0 / (rw * fx),
            cu[0], cu[1], cu[2], if first { -1.0 } else { dt },
            c.f[0], c.f[1], c.f[2], rw / cw,
            qr[0], qr[1], qr[2], bright,
            qu[0], qu[1], qu[2], eye,
            q.f[0], q.f[1], q.f[2], log2(rw / cw),
            sun[0], sun[1], sun[2], 0.0,
            e[0], e[1], e[2], down,
            rw, rh, 1.0 / rw, 1.0 / rh,
        ]);
        let lee = fallen.map_or(0.0, |(_, off)| sst(1.5, 6.0, off));
        let falls = g.fall.is_some();
        let places = [Some(fallen.map_or(cur.r.p, |(p, _)| p)), others[0].as_ref().map(|m| m.r.p), others[1].as_ref().map(|m| m.r.p)];
        let rupa = {
            let to = Jarak { to: vec![HALUS, 1e9], thin: 0.0 };
            let lens = fx / LENSA;
            let bentuk = |p: V3| match self.mutu.mobil {
                0 => versi(&to, hypot(&sub(p, c.c)) / lens, 0.5, &self.mutu),
                l => [Some((l, 1.0)), None],
            };
            places.map(|p| p.map_or([None; 2], bentuk))
        };
        let set = &self.q;
        let (dbg, lens, wr, haze, shp) = (self.dbg.unwrap_or(set.dbg), set.lens, set.wr, set.haze, set.shp);
        let steady = if set.step { 0.0 } else { 1.0 };
        let world_ns = self.ns;
        #[rustfmt::skip]
        self.put(156, &[
            clock, 0.0, min(1.0 / (if falls { 180.0 } else { 155.0 }) / max(dt, 1.0 / 240.0), 4.0), n as f64,
            1.5, 0.032, -jx, -jy,
            s / 20.0, world_ns, steady, 0.0,
            0.001, 16.5, half * 2.0, hv * 2.0,
            dbg, 0.85, lens, cur.lean,
            cw, ch, wr, haze * 1e-4,
            0.11 / (2.0 * WH), 0.11 / (2.0 * WV), 0.0007, shp,
        ]);
        for i in 0..CARS {
            let Some(a) = cur.cars.get(i) else {
                self.put(LALU + i * 4, &[0.0, 0.0, -1e4, 0.0]);
                self.put(LALU + CARS * 4 + i * 4, &[0.0, 0.0, -1e4, 0.0]);
                self.put(LALU + CARS * 8 + i * 4, &[0.0; 4]);
                continue;
            };
            let b = self.prev.as_ref().and_then(|p| p.cars.iter().find(|x| x.id == a.id)).unwrap_or(a);
            let (bp, bh) = (b.p, b.h);
            self.put(LALU + i * 4, &[a.p[0], a.p[1], a.p[2], a.h]);
            self.put(LALU + CARS * 4 + i * 4, &[bp[0], bp[1], bp[2], bh]);
            let stop = if a.stop { 2.0 } else { 0.0 };
            self.put(
                LALU + CARS * 8 + i * 4,
                &if a.jenis > 0 { [stop, a.v, -1.0 - a.jenis as f64, a.g] } else { [a.col[0] + stop, a.col[1], a.col[2], a.g] },
            );
            // Reuse the same rotations for all vertices and shadow samples.
            let angles = [a.steer, a.pitch, a.lean, a.spin];
            self.put(SUSPENSI + i * 8, &angles.map(sin));
            self.put(SUSPENSI + i * 8 + 4, &angles.map(cos));
            let k = &ARMADA[a.jenis];
            self.put(RIG + i * 16, &k.a);
            self.put(RIG + 5 + i * 16, &k.b);
            self.put(RIG + 10 + i * 16, &k.roda);
            self.put(RIG + 15 + i * 16, &[(a.id as f64 * 0.37).rem_euclid(1.0)]);
        }
        self.put(184, &[0.0, 0.0, 0.0, -1.0]);
        self.put(228, &[0.0; 24]);
        self.put(BDY, &[0.0; 32]);
        if let Some(t) = g.fall.as_ref().and_then(|f| f.sim.as_ref()) {
            self.put(228, &[t.p[0], t.p[1], t.p[2], 0.5]);
        }
        self.put(268, &[0.0, 1.0, 2.0, g.slot as f64]);
        for (off, m) in [252, THIRD].into_iter().zip(&others) {
            if let Some(m) = m {
                self.put32(off, &light_of(&m.r));
            } else {
                self.put(off, &[0.0; 16]);
                self.put(off + 14, &[2.0, 1.0]);
            }
        }
        self.put(272, &[0.0; 8]);
        if let Some(m) = others.iter().flatten().next() {
            self.put(272, &[m.r.p[0], m.r.p[1], m.r.p[2], 1.0, m.r.f[0], m.r.f[1], m.r.f[2], 0.0]);
        }
        self.gulls.own = 0;
        if let Some(b) = &g.birds {
            self.gulls.own = b.list.len().min(9) as u32;
            let mut flock = [0.0f32; 72];
            for (f, q) in flock.chunks_exact_mut(8).zip(&b.list) {
                let since = if b.age < 0.0 { 1e6 } else { clock - b.age + q.wait };
                for (f, x) in f.iter_mut().zip([q.x[0], q.x[1], q.x[2], since, q.h, 0.0, q.k, q.r]) {
                    *f = x as f32;
                }
            }
            self.kartu.tulis(&self.gulls.vb, self.gulls.n as usize * 32, &flock);
        }
        {
            let d = self.loose.l.pack(&mut cur.loose, first);
            if !d.is_empty() {
                self.kartu.tulis(&self.loose.buf, 0, d);
            }
            shades(&cur.loose, c.c, &mut self.a[280..]);
        }
        let r = cur.rush;
        self.put(188, &[0.72 + min(0.45, 0.45 * r), 0.24 - 0.15 * min(1.2, r), 0.52 - 0.11 * min(1.2, r), 0.28 * min(1.0, r)]); // how much longer things streak toward the edges of the picture, from where to where that grows, and how much longer everywhere
        self.kartu.tulis(&self.f_b, 0, &self.a[..]);
        let mut along = [None; 3];
        along[g.slot] = Some(s);
        for (i, other) in others.iter().enumerate() {
            let Some(r) = g.rival(i) else { continue };
            let Some(m) = other else {
                self.motor[r.slot].fresh = true;
                continue;
            };
            along[r.slot] = Some(m.r.s);
            self.pose_mate(r, m, min(dt, 0.05));
            let mut o = self.a.clone();
            let mut put = |at: usize, l: &[f64]| o[at..].iter_mut().zip(l).for_each(|(a, b)| *a = *b as f32);
            let was = self.prev.as_ref().and_then(|p| [&p.mate, &p.third][i].as_ref());
            put(80, &m.r.m);
            put(96, &was.unwrap_or(m).r.m);
            put(272, &[cur.r.p[0], cur.r.p[1], cur.r.p[2], 1.0, cur.r.f[0], cur.r.f[1], cur.r.f[2], 0.0]);
            if was.is_none() {
                put(127, &[-1.0]);
            }
            // Its own view of the sun goes first, without moving its shadow tile.
            let off = [252, THIRD][i];
            o.swap(268, 269 + i);
            o[48..64].copy_from_slice(&self.a[off..off + 16]);
            o[off..off + 16].copy_from_slice(&self.a[48..64]);
            self.kartu.tulis(&self.f_m[i], 0, &o[..]);
        }
        if let Some(m) = self.wide.next.as_ref().map(|q| q.m) {
            self.put32(64, &m);
        }
        if let Some(m) = self.fine.next.as_ref().map(|q| q.m) {
            self.put32(208, &m);
        }
        self.kartu.tulis(&self.f_s, 0, &self.a[..]);
        self.smoke(g, &cur, min(dt, 0.05) * slow);
        {
            let l = self.soft.pack(along, cur.cars.iter().map(|c| (c.p, c.s)));
            self.kartu.tulis(&self.f_b, FL * 4 + 4096, l);
            for (i, m) in others.iter().enumerate() {
                if m.is_some() {
                    self.kartu.tulis(&self.f_m[i], FL * 4 + 4096, l);
                }
            }
        }
        let cam_v = self.debu.cam_v;
        let fxd = &mut self.debu.fx;
        let d = fxd.pack(cam_v, 1.0 / 75.0, self.q.motes.then_some(c.c), c.f, clock, Some(c.c), tan((c.fov * PI) / 360.0));
        if !d.is_empty() {
            self.kartu.tulis(&self.fx_p, 0, d);
        }
        if fxd.dirty {
            self.kartu.tulis(&self.fx_m, 0, &fxd.marks);
            fxd.dirty = false;
        }
        let t1 = kini();
        let e = self.kartu.d.create_command_encoder();
        let tm = |o: Object, a: u32, b: u32| {
            if let Some(t) = &self.timer {
                crate::web::set(&o, "timestampWrites", js!(querySet: &t.qs, beginningOfPassWriteIndex: a, endOfPassWriteIndex: b));
            }
            o
        };
        e.begin_compute_pass_with_descriptor(&sebagai(tm(Object::new(), 0, 1))).end();
        if self.on("MAPS") {
            let only_fine = self.q.ns && self.fine.next.is_some();
            let wide = !only_fine || self.wide.next.as_ref().is_some_and(|q| q.now);
            let alat = AlatBayang { pipa: &self.pipa, cliff: self.x.cliff_s, solid: &self.sbg[0], leaf: &self.lbg };
            for m in [only_fine.then_some(&mut self.fine), wide.then_some(&mut self.wide)].into_iter().flatten() {
                let Some((v, clear)) = m.target() else { continue };
                let load = if clear { "clear" } else { "load" };
                let k =
                    e.begin_render_pass(&sebagai(js!(colorAttachments: js_sys::Array::new(), depthStencilAttachment: dalam(v, 1.0, load, "store"))))?;
                let mut j = Juru { k: &k, see: &mut self.see, vb: &self.see_vb, tris: 0.0, mata: None, halang: None, lee, kept: None };
                m.shade(&mut j, &self.p, &alat);
                k.end();
            }
        }
        let (iw, inn) = (self.wide.cur, self.fine.cur);
        let (bg, fbg) = (&self.bg[0][iw][inn], &self.fbg[iw][inn]);
        {
            let k = e.begin_render_pass(&sebagai(tm(
                js!(colorAttachments: js_sys::Array::new(), depthStencilAttachment: dalam(&self.v_r, 1.0, "clear", "store")),
                2,
                3,
            )))?;
            for i in 0..3 {
                if places[i].is_none() {
                    continue;
                }
                let model = models[i];
                k.set_viewport((self.mutu.peta * i as u32) as f32, 0.0, self.mutu.peta as f32, self.mutu.peta as f32, 0.0, 1.0);
                k.set_bind_group(0, Some(&self.sbg[i]));
                // the same form as in the picture, or its own shade would cut through it
                let bentuk = rupa[i].iter().flatten().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
                let l = bentuk.map_or(1, |b| b.0);
                let (body, orang) = (&self.mobil[model][l][0], &self.orang[model.min(1)][l]);
                k.set_pipeline(&self.pipa[self.x.mobil_s]);
                k.set_bind_group(1, Some(&self.rbg[model]));
                mesh16(&k, body);
                k.draw_indexed(body.n);
                k.set_pipeline(&self.pipa[self.x.rider_s]);
                k.set_bind_group(1, Some(&self.obg[model]));
                mesh16(&k, orang);
                k.draw_indexed(orang.n);
            }
            k.end();
        }
        let t2 = kini();
        self.see.camera(c.c, c.r, c.u, c.f, fx, fy, rh);
        // the picture is a little wider at the corners, looking down or up
        let half = (hypot(&[1.0 / fx, 1.0 / fy]) * 1.06).atan() / max(0.2, hypot(&[c.f[0], c.f[1]]));
        if self.q.halang {
            self.p.halang.lihat(c.c, c.f, half);
        }
        let mata = Mata { c: c.c, lens: fx / LENSA, px: fx * rw / 2.0, mutu: self.mutu };
        let sz = self.s.as_ref().unwrap_throw();
        let on = |n: &str| !self.no.as_ref().is_some_and(|r| r.test(n));
        let tris;
        {
            let o = js!(colorAttachments: warna(&[&sz.col, &sz.vl], "clear"), depthStencilAttachment: dalam(&sz.dep, 0.0, "clear", "store"));
            let k = e.begin_render_pass(&sebagai(tm(o, 4, 5)))?;
            if let Some([x, y, w, h]) = self.q.cut {
                k.set_scissor_rect(x, y, w, h);
            }
            k.set_bind_group(0, Some(bg));
            let mut j =
                Juru { k: &k, see: &mut self.see, vb: &self.see_vb, tris: 0.0, mata: Some(mata), halang: Some(&self.p.halang), lee, kept: None };
            // part: 0 the body with whoever sits in it, 1 the windows
            let mobil = |j: &mut Juru, i: usize, part: usize| {
                let model = models[i];
                k.set_bind_group(0, Some(&self.bg[i][iw][inn]));
                k.set_bind_group(1, Some(&self.rbg[model]));
                for (l, f) in rupa[i].into_iter().flatten() {
                    let what = &self.mobil[model][l][part];
                    k.set_pipeline(
                        &self.pipa[if part == 1 {
                            self.x.kaca
                        } else if f < 1.0 {
                            self.x.pudar
                        } else {
                            self.x.mobil
                        }],
                    );
                    mesh16(&k, what);
                    banyak(&k, what.n, 1, 0, bagian(f));
                    j.tris += what.n as f64 / 3.0;
                }
                if part == 0 {
                    k.set_pipeline(&self.pipa[self.x.rider]);
                    k.set_bind_group(1, Some(&self.obg[model]));
                    for (l, f) in rupa[i].into_iter().flatten() {
                        let what = &self.orang[model.min(1)][l];
                        mesh16(&k, what);
                        banyak(&k, what.n, 1, 0, bagian(f));
                        j.tris += what.n as f64 / 3.0;
                    }
                }
                k.set_bind_group(0, Some(bg));
            };
            let visible = |i: usize| places[i].is_some() && (i != 0 || on("RIDER"));
            for i in (0..3).filter(|&i| visible(i)) {
                mobil(&mut j, i, 0);
            }
            if on("CAR") {
                for (i, a) in cur.cars.iter().enumerate() {
                    let vehicle = &ARMADA[a.jenis];
                    // The full list still supplies light, shadows and traffic simulation.
                    if !j.see.ball(a.p[0], a.p[1], a.p[2], vehicle.radius_gambar()) {
                        continue;
                    }
                    let d = hypot(&sub(a.p, c.c)) / mata.lens;
                    let to = if vehicle.roda[3] == 0. { &[31., 88., 1e9] } else { &[46., 126., 1e9] };
                    let p = if vehicle.nama.is_empty() { self.x.car } else { self.x.rig };
                    k.set_pipeline(&self.pipa[p]);
                    for (l, fade) in versi_jarak(to, 0., d, 0.5, &self.mutu).into_iter().flatten() {
                        let car = &self.rigs[a.jenis][l];
                        let f = fade * a.muncul as f32;
                        mesh(&k, car);
                        // which car it is, and above that how much of it shows
                        banyak(&k, car.n, 1, 0, i as u32 | bagian(f) << 5);
                        j.tris += car.n as f64 / 3.0;
                    }
                }
            }
            if self.loose.l.n > 0 && on("LOOSE") {
                k.set_vertex_buffer(1, Some(&self.loose.buf));
                for (q, geo) in self.loose.l.kinds.iter().zip(&self.loose.geo) {
                    if q.n > 0 {
                        k.set_pipeline(&self.pipa[if q.sit { self.x.loose } else { self.x.cone }]);
                        mesh(&k, geo);
                        banyak(&k, geo.n, q.n as u32, 0, q.at as u32);
                        j.tris += geo.n as f64 / 3.0 * q.n as f64;
                    }
                }
            }
            k.set_pipeline(&self.pipa[self.x.gull]);
            k.set_vertex_buffer(0, Some(&self.gulls.vb));
            k.draw_with_instance_count(39, self.gulls.n + self.gulls.own);

            let world = &self.p.world;
            let mut crowns = Tajuk { world, pipa: &self.pipa, on: &on, l: None };
            let early = run().crowns.is_empty() || run().crowns.iter().any(|c| s >= c[0] && s < c[1]);
            if early {
                crowns.potong(&mut j);
            }
            if !self.p.cliffs.is_empty() && on("CLIFF") {
                k.set_pipeline(&self.pipa[self.x.cliff]);
                j.cliffs(&self.p.cliffs);
            }
            let mut lp = usize::MAX;
            for w in world {
                if w.pz.is_some() || !on(&w.name) {
                    continue;
                }
                if w.last {
                    crowns.gambar(&mut j);
                    lp = usize::MAX;
                }
                if w.p != lp {
                    lp = w.p;
                    k.set_pipeline(&self.pipa[lp]);
                }
                j.draw(w);
            }
            crowns.gambar(&mut j);
            if on("SKY") {
                k.set_pipeline(&self.pipa[self.x.sky]);
                k.draw(3);
            }
            // whoever is farther away first
            let far = |i: usize| places[i].map_or(0.0, |p| hypot(&sub(p, c.c)));
            let mut order = [0, 1, 2];
            order.sort_by(|&i, &j| far(j).total_cmp(&far(i)));
            for i in order.into_iter().filter(|&i| visible(i)) {
                mobil(&mut j, i, 1);
            }
            k.end();
            tris = j.tris;
        }
        // whole pictures, one after the other
        let ps = |v: &GpuTextureView, p: usize, g: &GpuBindGroup, time: Option<(u32, u32)>| -> Hasil<()> {
            let o = js!(colorAttachments: warna(&[v], "clear"));
            let k = e.begin_render_pass(&sebagai(time.map_or_else(|| o.clone(), |(a, b)| tm(o.clone(), a, b))))?;
            k.set_pipeline(&self.pipa[p]);
            k.set_bind_group(0, Some(g));
            k.draw(3);
            k.end();
            Ok(())
        };
        let ao = self.q.ao && self.mutu.sudut;
        for (go, v, p) in [(on("HAZE"), &sz.vol, self.x.haze), (ao && on("CORNERS"), &sz.ao, self.x.ao)] {
            if go {
                let k = e.begin_render_pass(&sebagai(js!(colorAttachments: warna(&[v], "clear"))))?;
                k.set_bind_group(0, Some(fbg));
                k.set_bind_group(1, Some(&sz.dep0));
                k.set_pipeline(&self.pipa[p]);
                k.draw(3);
                k.end();
            }
        }
        let fxd = &self.debu.fx;
        {
            let k = e.begin_render_pass(&sebagai(
                js!(colorAttachments: warna(&[&sz.col], "load"), depthStencilAttachment: js!(view: &sz.dep, depthReadOnly: true)),
            ))?;
            k.set_bind_group(0, Some(fbg));
            k.set_bind_group(1, Some(&sz.dep_));
            if ao {
                k.set_pipeline(&self.pipa[self.x.ao_up]);
                k.draw(3);
            }
            k.set_pipeline(&self.pipa[self.x.haze_up]);
            k.draw(3);
            if fxd.mn > 0 {
                k.set_pipeline(&self.pipa[self.x.marks]);
                k.set_vertex_buffer(0, Some(&self.fx_m));
                k.draw_with_instance_count(6, fxd.mn as u32);
            }
            if fxd.n0 > 0 {
                k.set_pipeline(&self.pipa[self.x.dust]);
                k.set_vertex_buffer(0, Some(&self.fx_p));
                k.draw_with_instance_count(6, fxd.n0 as u32);
            }
            k.end();
        }
        let flip = self.flip;
        let x = &self.x;
        if on("STEADY") {
            ps(&sz.his[flip], x.taa, &sz.taa[flip], Some((6, 7)))?;
        }
        if let Some(u) = &sz.up_ {
            ps(&u.lr, x.low, &u.low[flip], None)?;
        }
        if on("BLUR") {
            ps(&sz.tl, x.tile, &sz.tile, None)?;
            ps(&sz.tn, x.near, &sz.near, None)?;
            ps(&sz.mb1, x.blur, &sz.blur[flip], Some((8, 9)))?;
            ps(&sz.mb, x.blur2, &sz.blur2[flip], None)?;
        }
        if self.p.wires.is_some() || sz.up_.is_some() || fxd.n > fxd.n0 {
            let o = match &sz.up_ {
                Some(u) => js!(colorAttachments: warna(&[&u.fin], "clear"), depthStencilAttachment: dalam(&u.df, 0.0, "clear", "discard")),
                None => js!(colorAttachments: warna(&[&sz.mb], "load"), depthStencilAttachment: js!(view: &sz.dep, depthReadOnly: true)),
            };
            let k = e.begin_render_pass(&sebagai(o))?;
            if let Some(u) = &sz.up_ {
                k.set_pipeline(&self.pipa[x.both]);
                k.set_bind_group(0, Some(&u.both[flip]));
                k.draw(3);
            }
            k.set_bind_group(0, Some(fbg));
            k.set_bind_group(1, Some(&sz.dep_));
            if let Some(w) = &self.p.wires {
                k.set_pipeline(&self.pipa[x.wires]);
                mesh(&k, w);
                k.draw_indexed(w.n);
            }
            k.set_bind_group(1, Some(&sz.dep0));
            if fxd.n > fxd.n0 {
                k.set_pipeline(&self.pipa[x.dust]);
                k.set_vertex_buffer(0, Some(&self.fx_p));
                k.draw_with_instance_count_and_first_vertex_and_first_instance(6, (fxd.n - fxd.n0) as u32, 0, fxd.n0 as u32);
            }
            k.end();
        }
        if on("GLOW") {
            for (v, g) in sz.bd.iter().zip(&sz.down) {
                ps(v, x.down, g, None)?;
            }
            for (v, g) in sz.bu.iter().zip(&sz.up).rev() {
                ps(v, x.up, g, None)?;
            }
        }
        ps(&sz.eye[flip], x.adapt, &sz.adapt[flip], None)?;
        let to = match (&self.ctx, self.belakang.as_ref().or(self.out.as_ref())) {
            (_, Some(t)) if self.belakang.is_some() => t.clone(),
            (Some(c), _) => c.get_current_texture()?,
            (None, Some(t)) => t.clone(),
            _ => return Ok(()),
        };
        ps(&lihat(&to)?, x.comp_h.filter(|_| self.hdr).unwrap_or(x.comp), &sz.comp[flip], Some((10, 11)))?;
        let mut rb = None;
        if let Some(t) = &self.timer {
            rb = t.qr.iter().find(|q| !q.1.get());
            if let Some((b, busy)) = rb {
                e.resolve_query_set_with_u32(&t.qs, 0, 12, &t.qb, 0);
                busy.set(true);
                e.copy_buffer_to_buffer_with_u32_and_u32_and_u32(&t.qb, 0, b, 0, 96)?;
            }
        }
        let t3 = kini();
        if self.see.n > 0 {
            self.kartu.tulis(&self.see_vb, 0, &self.see.out[..self.see.n * KELUAR]);
            self.see.n = 0;
        }
        self.kartu.q.submit(&[e.finish()]);
        {
            let mut st = self.stats.borrow_mut();
            st.tris = tris;
            st.split = [t1 - t0, t2 - t1, t3 - t2, kini() - t3];
        }
        if let Some((b, busy)) = rb {
            // asked for right away: what waits for the card after this frame then finds the times already read
            let ada = b.map_async(MM::READ);
            wasm_bindgen_futures::spawn_local(baca_waktu(ada, b.clone(), busy.clone(), self.stats.clone()));
        }
        self.prev = Some(cur);
        self.flip = 1 - flip;
        self.fr += 1;
        Ok(())
    }
    /// The picture that was drawn last, as a file in an address. Only where it is drawn off screen.
    pub fn read(&self, q: f64) -> impl Future<Output = Hasil<String>> + use<> {
        let [_, _, w, h] = self.size;
        let (kartu, out) = (self.kartu.clone(), self.out.clone());
        async move {
            let out = out.ok_or_else(|| salah("nothing drawn off screen"))?;
            let bpr = (w * 4).div_ceil(256) * 256;
            let b = kartu.kosong((bpr * h) as usize, BU::MAP_READ | BU::COPY_DST)?;
            let e = kartu.d.create_command_encoder();
            e.copy_texture_to_buffer_with_u32_sequence(&sebagai(js!(texture: &out)), &sebagai(js!(buffer: &b, bytesPerRow: bpr)), &ukuran([w, h]))?;
            kartu.q.submit(&[e.finish()]);
            tunggu(b.map_async(MM::READ)).await?;
            let room: JsValue = b.get_mapped_range()?.into();
            let s = js_sys::Uint8Array::new(&room).to_vec();
            b.destroy();
            let mut o: Vec<u8> = s.chunks_exact(bpr as usize).flat_map(|r| &r[..w as usize * 4]).copied().collect();
            o.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
            let k: HtmlCanvasElement = document().create_element("canvas")?.unchecked_into();
            k.set_width(w);
            k.set_height(h);
            let c = k.get_context("2d")?.ok_or_else(|| salah("no canvas"))?;
            let d = ImageData::new_with_u8_clamped_array_and_sh(wasm_bindgen::Clamped(&o), w, h)?;
            call(&c, "putImageData", &[d.into(), 0.into(), 0.into()])?;
            k.to_data_url_with_type_and_encoder_options("image/jpeg", &q.into())
        }
    }
    /// Until the graphics card has done all that it was given.
    pub fn done(&self) -> js_sys::Promise {
        self.kartu.q.on_submitted_work_done().unchecked_into()
    }
}
async fn baca_waktu(ada: impl JsCast, b: GpuBuffer, busy: Rc<Cell<bool>>, stats: Rc<RefCell<Catatan>>) {
    if tunggu(ada).await.is_err() {
        return;
    }
    if let Ok(r) = b.get_mapped_range() {
        let room: JsValue = r.into();
        let v = js_sys::Uint8Array::new(&room).to_vec();
        let t: Vec<i64> = v.chunks_exact(8).map(|c| i64::from_le_bytes(std::array::from_fn(|i| c[i]))).collect();
        let ms = |i: usize, j: usize| (t[j] - t[i]) as f64 / 1e6;
        let mut s = stats.borrow_mut();
        s.parts = (0..6).map(|i| ms(i * 2, i * 2 + 1)).collect();
        s.gpu = ms(0, 11);
    }
    b.unmap();
    busy.set(false);
}
/// The leaves of the crowns: cut out in depth first, then drawn once more with the picture's own pipeline.
struct Tajuk<'a, 'b> {
    world: &'a [Benda],
    pipa: &'b [GpuRenderPipeline],
    /// Whether a thing is drawn at all.
    on: &'b dyn Fn(&str) -> bool,
    /// What the first round drew, for each pipeline of the picture.
    l: Option<Vec<(usize, Vec<Tumpuk<'a>>)>>,
}
impl<'a> Tajuk<'a, '_> {
    fn potong(&mut self, j: &mut Juru<'a>) {
        let l = self.l.insert(vec![]);
        for w in self.world {
            if let Some(pz) = w.pz.filter(|_| (self.on)(&w.name)) {
                j.k.set_pipeline(&self.pipa[pz]);
                j.kept = Some(vec![]);
                j.draw(w);
                l.push((w.p, j.kept.take().unwrap_or_default()));
            }
        }
    }
    fn gambar(&mut self, j: &mut Juru<'a>) {
        if self.l.is_none() {
            self.potong(j);
        }
        for (p, l) in self.l.replace(vec![]).into_iter().flatten() {
            j.k.set_pipeline(&self.pipa[p]);
            for d in l {
                j.batch(d);
            }
        }
    }
}
fn bright(off: bool, tanya: &Tanya) -> bool {
    if off { tanya.is("hdr", "2") } else { crate::web::window().match_media("(dynamic-range: high)").ok().flatten().is_some_and(|m| m.matches()) }
}
/// All shaders by name, each as one text. WebGL gets them translated beforehand (scripts/shader.mjs), so what they say may depend on nothing but the run and on hemat.
pub fn naskah(stacks: &[[f64; 4]], hemat: bool) -> Hasil<[(&'static str, String); 5]> {
    let gloom = format!("const GLOOM={};", tetap(nz(run().gloom, 0.084), 3));
    let common =
        include_str!("shader/common.wgsl").replace("const GLOOM=.084;", &gloom).replace("const HEMAT=false;", &format!("const HEMAT={hemat};"));
    let world = common.clone() + &bersiap(stacks)?;
    let cut = |a: &str| common.find(a).unwrap_or(0);
    let ign = &common[cut("fn ign")..cut("fn noiseT")];
    Ok([
        ("world", world.clone()),
        ("people", world.clone() + include_str!("shader/orang.wgsl")),
        ("mobil", world + include_str!("shader/mobil.wgsl")),
        ("post", format!("{}{}{ign}", &common[..cut("@group(0)")], include_str!("shader/post.wgsl"))),
        ("dust", common.clone() + include_str!("shader/fx.wgsl")),
    ])
}
/// The world's shader with what this run says: where the finish is, how deep the shade goes, and which rocks stand in the sea.
fn bersiap(stacks: &[[f64; 4]]) -> Hasil<String> {
    let mut sea = include_str!("shader/world.wgsl").to_string();
    if !stacks.is_empty() {
        let l = stacks.iter().map(|k| format!("vec4f({})", k.map(|x| tetap(x, 1)).join(","))).collect::<Vec<_>>().join(",");
        let side = |i: usize, s: f64| {
            let v: Vec<f64> = stacks.iter().map(|k| k[i]).collect();
            if s < 0.0 { min_of(&v) - 360.0 } else { max_of(&v) + 120.0 }
        };
        let b = [side(0, -1.0), side(1, -1.0), side(0, 1.0), side(1, 1.0)].map(|x| tetap(x, 1)).join(",");
        let n = stacks.len();
        let a = sea.find("const NSTK=0;");
        let z = a.and_then(|a| sea[a..].find("//STACKS").map(|z| a + z + "//STACKS".len()));
        if let (Some(a), Some(z)) = (a, z) {
            sea.replace_range(a..z, &format!("const NSTK={n};const STK=array<vec4f,{n}>({l});const STKB=vec4f({b});"));
        }
    }
    let line = "const LINE=0.;";
    if !sea.contains(line) {
        return Err(salah("no finish line in the shaders"));
    }
    Ok(sea.replacen(line, &format!("const LINE={};", tetap(run().finish, 1)), 1).replacen(
        "const DEEP=false;",
        &format!("const DEEP={};", run().shade),
        1,
    ))
}
fn camar(k: &Kartu, path: &Path) -> Hasil<Camar> {
    let mut a: Vec<f32> = vec![];
    for (at, l) in run().gulls {
        let p = path.at(*at);
        for (i, &[az, el, d, r]) in l.iter().enumerate() {
            let (za, zb) = (az / 57.3, el / 57.3);
            let j = (a.len() / 8) as f64;
            let w = ((9.0 + (i % 3) as f64) / r) * if i % 2 == 1 { -1.0 } else { 1.0 };
            let q = [p.x + sin(za) * cos(zb) * d, p.y + cos(za) * cos(zb) * d, p.z + sin(zb) * d, r, j * 2.4, w, 1.05 + 0.12 * (j % 3.0), j * 1.7];
            a.extend(q.map(|x| x as f32));
        }
    }
    let n = a.len() / 8;
    a.extend([0.0; 72]);
    Ok(Camar { vb: k.buf(&a, BU::VERTEX | BU::COPY_DST)?, n: n as u32, own: 0 })
}
