//! Where it begins: the graphics card, everything on disk, the workers that build the world, and then the ride.
use crate::build::kit::Letak;
use crate::build::raise::Dunia;
use crate::bungkus::buka;
use crate::game::{Ride, set_hand};
use crate::gpu::{Gudang, Kartu, Kemasan, Pabrik};
use crate::jaga;
use crate::jalan::{Detak, jendela, kemudi, play};
use crate::js;
use crate::layar::{Cetakan, Isi, Perender};
use crate::lukis::lukis;
use crate::math::*;
use crate::mutu::{Mutu, PENUH, PONSEL};
use crate::panggung::Bahan;
use crate::tepi::Tepi;
use crate::web::*;
use crate::world::{Path, place, run};
use js_sys::{Array, Function, JsString, Object, Promise, RegExp, Uint8Array};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{future_to_promise, spawn_local};
use web_sys::{GpuDevice, GpuSampler, GpuTexture, HtmlCanvasElement, ImageData, OffscreenCanvas};

/// The scans on the ground, by the layer the shaders ask for.
const GL: [&str; 7] = ["worn_asphalt", "dry_ground_rocks", "cliff_side", "withered_grass", "rock_face_03", "rocks_ground_02", "asphalt_01"];
/// The scans the rocks of code are clothed in: tiles, by layer (build/stone.rs, build/things.rs).
const STONE: [&str; 4] = ["rock_face_03", "cliff_side", "rocks_ground_02", "dry_ground_rocks"];
const FACE: [&str; 3] = ["rock_face_03", "cliff_side", "rock_face_03"];
/// Things that have a picture of their own. The others borrow that of the first (BENDA in world.wgsl).
const PROPS: [usize; 7] = [8, 8, 8, 14, 16, 17, 18];
/// All of them are brought to this size.
const GN: u32 = 1024;

fn prop(s: &str) -> Vec<String> {
    STONE.iter().map(|n| format!("{n}_{s}.jpg")).chain(PROPS.map(|i| format!("p{s}_{i}.jpg"))).collect()
}
/// One of the things that are under way at the same time.
enum Datang {
    Mobil(Uint8Array),
    Orang(Uint8Array),
    Gambar(GpuTexture),
    Buatan(Vec<Uint8Array>),
    Beres,
}
fn tambah_salah(t: &str) -> String {
    let g = js_sys::global();
    let all = get(&g, "GPUERR").as_string().unwrap_or_default() + t;
    set(&g, "GPUERR", &all);
    all
}

thread_local!(static PUTUS: Cell<bool> = const { Cell::new(false) });
pub const TERPUTUS: &str = "Koneksi ke kartu grafis terputus. Muat ulang halaman untuk bermain lagi.";
/// Whether the graphics card has gone away under the game: its driver started anew, or a phone took it for something else.
pub fn putus() -> bool {
    PUTUS.get()
}

/// What a renderer is built from. Kept, because it can be needed again.
#[derive(Clone)]
pub struct Bengkel {
    cv: HtmlCanvasElement,
    spawn: Function,
    webgl: Function,
    tanya: Rc<Tanya>,
    touch: bool,
    /// What kind of card it turned out to be: WebGL or not, and how much it is given to draw.
    kenal: Rc<Cell<Option<(bool, Mutu)>>>,
}
impl Bengkel {
    /// WebGPU where there is a card for it, WebGL everywhere else.
    async fn kartu(self) -> Hasil<Graphics> {
        let macet = jaga::pernah_macet() && !self.tanya.has("renderer");
        if !macet && !self.tanya.is("renderer", "webgl") {
            // the canvas is only taken once everything else is there, so WebGL can still have it when no answer comes
            let mut g = Box::pin(webgpu(&self.cv, &self.tanya, self.touch));
            if let Some(Ok(g)) = jaga::dalam(&mut g, jaga::SABAR).await {
                return Ok(g);
            }
        }
        dengar(&self.cv, "webglcontextlost", |e: web_sys::Event| {
            // without this the browser never gives the context back
            e.prevent_default();
            PUTUS.set(true);
        });
        let mutu = Mutu::pilih(self.tanya.get("mutu").as_deref(), self.touch, "", "");
        match self.webgl(mutu).await {
            Ok(g) => Ok(g),
            Err(e) => {
                jeda(100).await;
                if putus() {
                    return self.lagi(true, mutu).await;
                }
                // no WebGL here either: the next visit starts with WebGPU again
                jaga::lupakan();
                Err(e)
            }
        }
    }
    async fn webgl(&self, mutu: Mutu) -> Hasil<Graphics> {
        // it starts on its shaders at once, long before they are asked for
        let gl = tunggu(self.webgl.call2(&JsValue::NULL, &self.cv, &mutu.hemat.into())?).await?;
        jaga::kenalkan(&get(&gl, "nama").as_string().unwrap_or_default());
        let k = Kartu::new(get(&gl, "device").unchecked_into(), Some(gl.unchecked_into()));
        Ok(Graphics { k, ts: false, r11: false, kemasan: None, mutu })
    }
    /// The same kind of card once more: a canvas never changes between WebGPU and WebGL. The browser may need a while before it has one again.
    async fn lagi(&self, gl: bool, mutu: Mutu) -> Hasil<Graphics> {
        for _ in 0..40 {
            jeda(500).await;
            PUTUS.set(false);
            let g = if gl {
                let c = self.cv.get_context("webgl2")?;
                if c.is_none_or(|c| call(&c, "isContextLost", &[]).is_ok_and(|v| v.is_truthy())) {
                    continue;
                }
                self.webgl(mutu).await
            } else {
                webgpu(&self.cv, &self.tanya, self.touch).await.map(|g| Graphics { mutu, ..g })
            };
            if g.is_ok() && !putus() {
                return g;
            }
        }
        Err(salah(TERPUTUS))
    }
    /// Everything anew after the card has gone, for the ride that is under way.
    pub async fn ulang(&self, gl: bool, mutu: Mutu, muat: &Rc<Muat>) -> Hasil<(Perender, bool)> {
        let b = self.clone();
        self.sampai_jadi(Box::pin(async move { b.lagi(gl, mutu).await }), muat).await
    }
    /// The card can also go while the world is being built.
    async fn sampai_jadi(&self, mut kartu: Kerja<Hasil<Graphics>>, muat: &Rc<Muat>) -> Hasil<(Perender, bool)> {
        for sisa in (0..3).rev() {
            let o = bangun(self, kartu, muat).await;
            if o.is_err() {
                // calls that fail because the card is gone come before the word that it is
                jeda(100).await;
            }
            let Some((gl, mutu)) = self.kenal.get().filter(|_| putus() && sisa > 0) else { return o };
            let b = self.clone();
            kartu = Box::pin(async move { b.lagi(gl, mutu).await });
        }
        Err(salah(TERPUTUS))
    }
}

async fn boot(cv: HtmlCanvasElement, spawn: Function, webgl: Function) -> Hasil<()> {
    let tanya = Rc::new(Tanya::baca());
    let muat = Rc::new(Muat::default());
    set(&js_sys::global(), "LOAD", Array::new());
    settings(&tanya);
    let detak = Detak::default();
    detak.dengar();
    let touch = window().match_media("(pointer: coarse)").ok().flatten().is_some_and(|q| q.matches());
    let b = Bengkel { cv, spawn, webgl, tanya: tanya.clone(), touch, kenal: Rc::default() };
    {
        let kenal = b.kenal.clone();
        jaga::awasi(muat.clone(), tanya.clone(), move || kenal.get().map(|q| q.0));
    }
    let sound = Titipan::default();
    if !tanya.on("step") {
        let (send, loader) = (sound.clone(), muat.clone());
        spawn_local(async move { send.beri(crate::suara::Sound::load(loader).await) });
    }
    let (mut l, ts) = b.sampai_jadi(Box::pin(b.clone().kartu()), &muat).await?;
    if tanya.on("step") {
        l.set_size(tanya.num("w", 1920.0) as u32, tanya.num("h", 1080.0) as u32, tanya.num("scale", 1.0))?;
        let l = RefCell::new(l);
        game(Rc::new(move |f| f(&mut l.borrow_mut())), ts);
        minggir();
        return Ok(());
    }
    let mut g = Ride::new(Rc::new(Path::new()));
    g.pasang(l.tepi.clone());
    muat.phase("Menyiapkan suara", muat.sejauh());
    let snd = sound.await;
    play(tanya, muat, l, g, ts, b, detak, snd).await
}
/// Everything on disk, and everything that is built, up to a renderer that can draw.
/// Nothing waits for the card that can do without it: files, workers and the card itself come at the same time.
async fn bangun(b: &Bengkel, kartu: Kerja<Hasil<Graphics>>, muat: &Rc<Muat>) -> Hasil<(Perender, bool)> {
    let (tanya, spawn) = (&b.tanya, &b.spawn);
    jaga::anggap_bisu(false);
    muat.phase("Membangun jalan", 0.0);
    // the world takes longest, so it starts at once. the others share what is left
    let tukang = Giliran::new(if b.touch { PONSEL } else { PENUH }.tukang);
    let sky = [Titipan::<Uint8Array>::default(), Titipan::default()];
    let shore = Titipan::<JsValue>::default();
    let meja = Bersama::<Rc<Meja>>::default();
    let file = |n: String| -> Kerja<Hasil<JsValue>> {
        let muat = muat.clone();
        Box::pin(async move { muat.blob(&n).await })
    };
    let tex = |l: Vec<Kerja<Hasil<JsValue>>>, srgb: bool, size: u32| -> Kerja<Hasil<Datang>> {
        let meja = meja.clone();
        Box::pin(async move {
            let l = semua(l).await?;
            let m = meja.await;
            Ok(Datang::Gambar(match &m.pabrik {
                Some(p) => m.g.k.tex(l, srgb, size, p).await?,
                None => m.g.k.tex_gl(l, srgb, size, m.g.mutu.paruh).await?,
            }))
        })
    };
    let files = |l: Vec<String>, srgb: bool, size: u32| tex(l.into_iter().map(file).collect(), srgb, size);
    let make = |i: usize, job: &'static str, steps: f64, part: usize| -> Kerja<Hasil<Datang>> {
        let (muat, spawn, tukang) = (muat.clone(), spawn.clone(), tukang.clone());
        Box::pin(async move {
            let _giliran = tukang.masuk().await;
            Ok(Datang::Buatan(muat.make(i, &spawn, job, steps, None, part).await?))
        })
    };
    let mut all: Vec<Kerja<Hasil<Datang>>> = vec![];
    {
        let (muat, spawn, sky, shore) = (muat.clone(), spawn.clone(), sky[0].clone(), shore.clone());
        all.push(Box::pin(async move {
            let o = muat.make(0, &spawn, "world", 14.0, Some(&sky.await), 0).await?;
            shore.beri(pantai(&buka::<(Dunia, Vec<(String, Letak)>)>(&o[0].to_vec()).0, &o[1])?);
            Ok(Datang::Buatan(o))
        }));
    }
    {
        let (muat, spawn, sky, tukang) = (muat.clone(), spawn.clone(), sky[1].clone(), tukang.clone());
        all.push(Box::pin(async move {
            let sky = sky.await;
            let _giliran = tukang.masuk().await;
            Ok(Datang::Buatan(muat.make(1, &spawn, "mirrors", 1.0, Some(&sky), 0).await?))
        }));
    }
    all.extend((0..4).map(|p| make(2 + p, "models", 24.0, p)));
    {
        let (muat, sky) = (muat.clone(), sky);
        all.push(Box::pin(async move {
            let b = muat.bytes("sky.bin").await?;
            sky.iter().for_each(|s| s.beri(b.clone()));
            Ok(Datang::Beres)
        }));
    }
    {
        let (meja, b) = (meja.clone(), b.clone());
        all.push(Box::pin(async move {
            let g = kartu.await?;
            b.kenal.set(Some((g.k.gl.is_some(), g.mutu)));
            let s_l = g.k.sampler(js!(magFilter: "linear", minFilter: "linear", mipmapFilter: "linear"));
            let pabrik = if g.k.gl.is_some() { None } else { Some(Pabrik::new(&g.k, &s_l, g.kemasan, g.mutu.paruh)?) };
            let cetak = Cell::new(Some(Cetakan::buat(&g.k, &b.tanya, g.r11, g.mutu)?));
            meja.beri(Rc::new(Meja { g, s_l, pabrik, cetak }));
            Ok(Datang::Beres)
        }));
    }
    {
        let muat = muat.clone();
        all.push(Box::pin(async move { Ok(Datang::Mobil(muat.bytes("mobil.bin").await?)) }));
    }
    {
        let muat = muat.clone();
        all.push(Box::pin(async move { Ok(Datang::Orang(muat.bytes("orang.bin").await?)) }));
    }
    let named = |l: &[&str], s: &str| l.iter().map(|n| format!("{n}_{s}.jpg")).collect::<Vec<_>>();
    all.push(files((0..6).map(|i| format!("ta_{i}.webp")).collect(), true, 0));
    all.push(files((0..6).map(|i| format!("tn_{i}.jpg")).collect(), false, 0));
    all.push(files(named(&GL, "d"), true, 0));
    let mut l: Vec<_> = named(&GL, "n").into_iter().chain(["waves.png".into()]).map(file).collect();
    l.push(Box::pin(async move { Ok(shore.await) }));
    all.push(tex(l, false, GN));
    all.push(files(vec!["sky.jpg".into()], false, 0));
    all.push(files(named(&FACE, "d"), true, 0));
    all.push(files(named(&FACE, "n"), false, 0));
    all.push(files(prop("d"), true, GN));
    all.push(files(prop("n"), false, GN));
    let art = lukis(&|n| OffscreenCanvas::new(n, n))?;
    all.push(tex(art.into_iter().map(|c| Box::pin(async move { Ok(c.into()) }) as Kerja<_>).collect(), true, 0));
    all.push(files((0..4).map(|i| format!("orang_{i}.webp")).collect(), false, 0));

    let (mut made, mut pic, mut mobil, mut orang) = (vec![], vec![], None, None);
    for q in semua(all).await? {
        match q {
            Datang::Buatan(o) => made.push(o),
            Datang::Gambar(t) => pic.push(t),
            Datang::Mobil(b) => mobil = Some(b),
            Datang::Orang(b) => orang = Some(b),
            Datang::Beres => {}
        }
    }
    let Some((mobil, mb)) = mobil.and_then(|b| Some((crate::mobil::kepala(&b.to_vec())?, Gudang(b)))) else {
        return Err(salah("the cars are not there"));
    };
    let Some((orang, ob)) = orang.and_then(|b| Some((crate::orang::kepala(&b.to_vec())?, Gudang(b)))) else {
        return Err(salah("the drivers are not there"));
    };
    let [world, env, parts @ ..] = &made[..] else { return Err(salah("the world is not there")) };
    let Ok([tree, tree_n, ground, ground_n, sky, cliff, cliff_n, prop, prop_n, art, kulit]) = <[GpuTexture; 11]>::try_from(pic) else {
        return Err(salah("the pictures are not there"));
    };
    muat.phase("Menata lintasan", DIBANGUN);
    muat.sabar.set(jaga::MENATA);
    let m = meja.await;
    let cetak = m.cetak.take().ok_or_else(|| salah("no programs"))?;
    let (w, p) = buka::<(Dunia, Vec<(String, Letak)>)>(&world[0].to_vec());
    let store = |o: &Vec<Uint8Array>, i: usize| Gudang(o[i].clone());
    let isi = Isi {
        b: Bahan::new(w, store(world, 1), p, store(world, 2), parts.iter().map(|o| (buka(&o[0].to_vec()), store(o, 1))).collect()),
        orang,
        ob,
        mobil,
        mb,
        env: (buka::<usize>(&env[0].to_vec()) as u32, store(env, 1)),
        tree: [tree, tree_n],
        ground: [ground, ground_n],
        sky,
        cliff: [cliff, cliff_n],
        prop: [prop, prop_n],
        art,
        kulit,
        s_l: m.s_l.clone(),
    };
    let g = &m.g;
    Ok((Perender::new(g.k.clone(), b.cv.clone(), tanya, cetak, isi, muat, Rc::new(Path::new()), g.ts, g.mutu).await?, g.ts))
}
/// The card and what is made with it alone.
struct Meja {
    g: Graphics,
    s_l: GpuSampler,
    pabrik: Option<Pabrik>,
    cetak: Cell<Option<Cetakan>>,
}
struct Graphics {
    k: Kartu,
    ts: bool,
    r11: bool,
    kemasan: Option<Kemasan>,
    mutu: Mutu,
}
async fn webgpu(cv: &HtmlCanvasElement, tanya: &Tanya, touch: bool) -> Hasil<Graphics> {
    let nav = window().navigator();
    let gpu = get(&nav, "gpu");
    if !gpu.is_truthy() {
        return Err(salah("WebGPU tidak tersedia."));
    }
    let ad = tunggu(call(&gpu, "requestAdapter", &[js!(powerPreference: "high-performance").into()])?).await?;
    if !ad.is_truthy() {
        return Err(salah("Perangkat grafis untuk WebGPU tidak ditemukan."));
    }
    let has = |k: &str| call(&get(&ad, "features"), "has", &[k.into()]).is_ok_and(|v| v.is_truthy());
    let (ts, r11) = (has("timestamp-query"), has("rg11b10ufloat-renderable"));
    // pictures packed the way the card reads them, in a quarter of the memory. computers and phones each have their own way
    let kemasan = [("bc", "texture-compression-bc", Kemasan::Bc7), ("astc", "texture-compression-astc", Kemasan::Astc)]
        .into_iter()
        .find(|q| has(q.1) && !tanya.is(q.0, "0"));
    let info = |k: &str| get(&get(&ad, "info"), k).as_string().unwrap_or_default();
    let mut mutu = Mutu::pilih(tanya.get("mutu").as_deref(), touch, &info("vendor"), &info("architecture"));
    if kemasan.is_some() {
        // whole pictures, packed, take no more room than halved ones that are not
        mutu.paruh = 0;
    }
    let limit = |k: &str, most: f64| min(most, get(&get(&ad, "limits"), k).as_f64().unwrap_or(most));
    let want = js!(
        requiredFeatures: larik([ts.then_some("timestamp-query"), r11.then_some("rg11b10ufloat-renderable"), kemasan.map(|q| q.1)].into_iter().flatten()),
        requiredLimits: js!(
            maxStorageBuffersPerShaderStage: limit("maxStorageBuffersPerShaderStage", 10.0),
            maxTextureArrayLayers: limit("maxTextureArrayLayers", 1024.0),
        ),
    );
    let d: GpuDevice = tunggu(call(&ad, "requestDevice", &[want.into()])?).await?.unchecked_into();
    // Claim the canvas only after the device is ready. A browser cannot
    // switch an existing WebGPU canvas to a WebGL context.
    if !d.is_truthy() || (!tanya.on("step") && !tanya.on("off") && cv.get_context("webgpu")?.is_none()) {
        return Err(salah("Kanvas WebGPU tidak tersedia."));
    }
    let nama = who(&ad, &nav.user_agent().unwrap_or_default());
    jaga::kenalkan(&nama);
    watch(&d, &nama);
    Ok(Graphics { k: Kartu::new(d, None), ts, r11, kemasan: kemasan.map(|q| q.2), mutu })
}

/// What the address says about the camera.
fn settings(tanya: &Tanya) {
    let mut o = run().opening;
    let usual = o;
    o.up = tanya.num("open_up", usual.up);
    o.level = tanya.num("open_level", usual.level);
    o.room = tanya.num("open_room", usual.room);
    if ["open_up", "open_level", "open_room"].iter().any(|k| tanya.on(k)) {
        let mut r = run().clone();
        r.opening = o;
        crate::world::use_run(r);
    }
    // ?cam=2, or #cam2 where nothing with = gets through
    for n in 0..3 {
        if tanya.is("cam", &n.to_string()) || tanya.has(&format!("cam{n}")) {
            set_hand(n);
        }
    }
}
/// The card and the browser by name, for whoever is told about a fault.
fn who(ad: &JsValue, agent: &str) -> String {
    let i = get(ad, "info");
    let of = |k: &str| if i.is_object() { get(&i, k).as_string().unwrap_or_default() } else { String::new() };
    let r = RegExp::new(r"^.*?(Chrome\/[\d.]+|Version\/[\d.]+|Firefox\/[\d.]+).*$", "");
    let b: String = JsString::from(agent).replace_by_pattern(&r, "$1").into();
    format!("{} {} {}, {b}", of("vendor"), of("architecture"), of("description"))
}
/// Says on the page what goes wrong on the card, the first few times.
fn watch(d: &GpuDevice, who: &str) {
    let (who, n) = (who.to_string(), Cell::new(0));
    let bad = Rc::new(move |t: &str| {
        web_sys::console::error_1(&t.into());
        let all = tambah_salah(&format!("{t}\n"));
        n.set(n.get() + 1);
        if n.get() <= 4 {
            say(&format!("Terjadi masalah pada kartu grafis ({who}):\n\n{}", all.chars().take(2400).collect::<String>()), true);
        }
    });
    let lost = get(d, "lost");
    spawn_local(async move {
        if let Ok(i) = tunggu(lost).await
            && get(&i, "reason").as_string().as_deref() != Some("destroyed")
        {
            web_sys::console::warn_2(&"WebGPU:".into(), &get(&i, "message"));
            PUTUS.set(true);
        }
    });
    dengar(d, "uncapturederror", move |e: JsValue| bad(&pesan(&get(&e, "error"))));
}
/// How deep the water is near the shore, as a grey picture.
fn pantai(w: &Dunia, wb: &Uint8Array) -> Hasil<JsValue> {
    let (off, n) = w.shore;
    let o: Vec<u8> = Gudang(wb.clone()).iris(off, n * n).to_vec().into_iter().flat_map(|g| [g, g, g, 255]).collect();
    Ok(ImageData::new_with_u8_clamped_array_and_sh(wasm_bindgen::Clamped(&o), n as u32, n as u32)?.into())
}

// ---------- window.GAME: test pictures. it plays the ride by itself up to a moment, draws the last few frames and hands back a picture
/// Whoever has the renderer lends it out for a moment.
pub type Pinjam = Rc<dyn Fn(&mut dyn FnMut(&mut Perender))>;
fn pakai<T>(p: &Pinjam, f: impl FnOnce(&mut Perender) -> T) -> T {
    let (mut f, mut o) = (Some(f), None);
    p(&mut |l| o = f.take().map(|f| f(l)));
    o.unwrap_throw()
}
fn nth() -> Ride {
    let tanya = Tanya::baca();
    let mut g = Ride::new(Rc::new(Path::new()));
    if tanya.on("ride") {
        g.ride = tanya.num("ride", 1.0) as usize;
        g.salt = tanya.num("salt", 0.0);
        g.start(0.0);
    }
    g
}
/// A test may begin anywhere, FROM: metre, speed, metres right of the middle, how far ahead Supri is. And it may end soon, CELAKA: "tiang", a pole nine metres ahead that is so far off his middle, "guling", thrown sideways at that speed. With "supri" as the third it is him.
pub fn dari(g: &mut Ride) {
    let global = js_sys::global();
    let Ok(f) = get(&global, "FROM").dyn_into::<Array>() else { return };
    let [s, v, u] = run().start;
    let of = |i: u32, usual: f64| f.get(i).as_f64().unwrap_or(usual);
    g.reset(of(0, s), of(1, v), of(2, u), of(3, 0.0));
    let Ok(c) = get(&global, "CELAKA").dyn_into::<Array>() else { return };
    let x = c.get(1).as_f64().unwrap_or(0.0);
    let r = match &mut g.mate {
        Some(m) if c.get(2) == "supri" => {
            let s = m.r.s;
            m.r.reset(s, of(1, v), of(2, u), 0.0);
            &mut m.r
        }
        _ => g,
    };
    if c.get(0) == "tiang" {
        let p = place(&r.path, r.s + 9.0, r.u + x, 0.0);
        r.tepi = Some(Rc::new(Tepi::baru(&r.path, vec![[p[0], p[1], 0.15, p[2] + 7.0, 0.5]], &[])));
    } else {
        (r.vu, r.b.vy, r.b.r) = (x, x, 1.5);
    }
}
async fn read(p: &Pinjam, q: f64) -> Hasil<String> {
    let f = pakai(p, |l| l.read(q));
    f.await
}
async fn shot(p: Pinjam, t: f64, warm: f64) -> Hasil<JsValue> {
    let mut g = nth();
    let lead = max(0.0, warm / 60.0 - t);
    if lead != 0.0 {
        g.start(lead);
    }
    dari(&mut g);
    let n = round((t + lead) * 120.0) as i32;
    pakai(&p, Perender::cut);
    for i in 0..n {
        let a = kemudi(&g);
        g.step(1.0 / 120.0, a);
        if (n - i) % 2 == 1 {
            if (i as f64) >= n as f64 - warm * 2.0 {
                let (v, at) = (g.view(), 100.0 + g.time);
                pakai(&p, |l| l.frame(&mut g, v, 1.0 / 60.0, at, 1.0))?;
            } else if i > n - 600 || g.crash != 0.0 {
                let v = g.view();
                pakai(&p, |l| l.smoke(&mut g, &v, 1.0 / 60.0));
            }
        }
    }
    let done = pakai(&p, |l| l.done());
    tunggu(done).await?;
    let url = read(&p, 0.93).await?;
    let tris = pakai(&p, |l| l.stats.borrow().tris);
    let info = format!("s {} u {} v {} slide {} tris {}k", tetap(g.s, 0), tetap(g.u, 1), tetap(g.v, 1), tetap(g.slide_w, 2), round(tris / 1000.0));
    Ok(js!(url: url, info: info).into())
}
/// The same for a run of pictures, 30 a second, to judge how things move.
async fn film(p: Pinjam, t: f64, n: i32, save: Function) -> Hasil<JsValue> {
    let mut g = nth();
    dari(&mut g);
    pakai(&p, Perender::cut);
    let a = round(t * 120.0) as i32;
    for i in 0..a + n * 4 {
        let q = kemudi(&g);
        g.step(1.0 / 120.0, q);
        if i % 4 != 3 {
            continue;
        }
        let v = g.view();
        if i >= a - 24 {
            let at = 100.0 + g.time;
            pakai(&p, |l| l.frame(&mut g, v, 1.0 / 30.0, at, 1.0))?;
        } else if i > a - 240 {
            pakai(&p, |l| l.smoke(&mut g, &v, 1.0 / 30.0));
        }
        if i >= a {
            let done = pakai(&p, |l| l.done());
            tunggu(done).await?;
            let url = read(&p, 0.93).await?;
            tunggu(Promise::resolve(&save.call1(&JsValue::NULL, &url.into())?)).await?;
        }
    }
    Ok(JsValue::UNDEFINED)
}
pub fn game(p: Pinjam, ts: bool) {
    let o = Object::new();
    let q = p.clone();
    set(
        &o,
        "shot",
        Closure::<dyn Fn(f64, Option<f64>) -> Promise>::new(move |t: f64, warm: Option<f64>| {
            future_to_promise(shot(q.clone(), t, warm.unwrap_or(8.0)))
        })
        .into_js_value(),
    );
    let q = p.clone();
    set(
        &o,
        "film",
        Closure::<dyn Fn(f64, i32, Function) -> Promise>::new(move |t: f64, n: i32, save: Function| future_to_promise(film(q.clone(), t, n, save)))
            .into_js_value(),
    );
    let q = p.clone();
    set(
        &o,
        "read",
        Closure::<dyn Fn(Option<f64>) -> Promise>::new(move |k: Option<f64>| {
            let q = q.clone();
            future_to_promise(async move { read(&q, k.unwrap_or(0.93)).await.map(Into::into) })
        })
        .into_js_value(),
    );
    let q = p.clone();
    set(
        &o,
        "setSize",
        Closure::<dyn Fn(f64, f64, f64) -> Result<(), JsValue>>::new(move |w: f64, h: f64, s: f64| pakai(&q, |l| l.set_size(w as u32, h as u32, s)))
            .into_js_value(),
    );
    set(&o, "D", pakai(&p, |l| l.kartu.d.clone()));
    let renderer = pakai(&p, |l| if l.kartu.gl.is_some() { "webgl2" } else { "webgpu" });
    set(&o, "info", js!(ts: ts, renderer:renderer));
    let st = Object::new();
    let see = |k: &str, f: fn(&crate::layar::Catatan) -> JsValue| {
        let s = pakai(&p, |l| l.stats.clone());
        jendela(&st, k, move || f(&s.borrow()), None);
    };
    see("gpu", |s| s.gpu.into());
    see("tris", |s| s.tris.into());
    see("parts", |s| larik(s.parts.iter().copied()).into());
    see("split", |s| larik(s.split).into());
    // no: the cost test leaves things out by name. dbg: draws one of the steps instead of the picture
    let put = |o: &Object, k: &str, f: fn(&mut Perender, JsValue)| {
        let (kept, q) = (Rc::new(RefCell::new(JsValue::UNDEFINED)), p.clone());
        let old = kept.clone();
        jendela(
            o,
            k,
            move || old.borrow().clone(),
            Some(Box::new(move |v| {
                *kept.borrow_mut() = v.clone();
                pakai(&q, |l| f(l, v));
            })),
        );
    };
    put(&st, "no", |l, v| l.no = v.dyn_into().ok());
    put(&st, "dbg", |l, v| l.dbg = v.as_f64());
    set(&o, "stats", &st);
    // for looking at a car from close by (?step=1): places measured from the car, x right, y ahead, z up
    put(&o, "eye", |l, v| {
        l.eye = v.is_object().then(|| {
            let of = |k: &str| {
                let a: Array = get(&v, k).unchecked_into();
                [0, 1, 2].map(|i| a.get(i).as_f64().unwrap_or(0.0))
            };
            (of("at"), of("to"), get(&v, "fov").as_f64().unwrap_or(0.0), get(&v, "mate").is_truthy())
        });
    });
    set(&js_sys::global(), "GAME", &o);
}

thread_local!(static RUNNING: RefCell<Option<Promise>> = const { RefCell::new(None) });
/// A fault in here is told to the console with its place, not only as "unreachable".
pub fn lapor() {
    std::panic::set_hook(Box::new(|i| web_sys::console::error_1(&i.to_string().into())));
}
/// Called by the page once its canvas is there. It starts once, however often the page asks. spawn: gives a new worker. versi: the edition of the files in public/drive.
#[wasm_bindgen]
pub fn start(canvas: HtmlCanvasElement, spawn: Function, webgl: Function, versi: &str) -> Promise {
    if let Some(p) = RUNNING.with_borrow(Clone::clone) {
        return p;
    }
    lapor();
    edisi(versi);
    dengar(&window(), "unhandledrejection", |e: JsValue| say(&pesan(&get(&e, "reason")), true));
    let p = future_to_promise(async move {
        if let Err(e) = boot(canvas, spawn, webgl).await {
            jaga::gagal();
            web_sys::console::error_1(&e);
            let t = pesan(&e);
            tambah_salah(&t);
            say(&t, true);
        }
        Ok(JsValue::UNDEFINED)
    });
    RUNNING.set(Some(p.clone()));
    p
}
