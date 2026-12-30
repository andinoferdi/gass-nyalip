//! Plays the ride on screen: keys, even frame pacing, the words that come and go, starting over.
use crate::game::{Kejadian, Masukan, Ride, bersama::Prediction, goal_for, goal_of, time_worth};
use crate::jaga;
use crate::js;
use crate::klip::{Klip, clip};
use crate::layar::Perender;
use crate::math::*;
use crate::mulai::{Bengkel, TERPUTUS, putus};
use crate::mutu::{Mutu, PENUH, PONSEL};
use crate::papan::{Papan, koma, selisih, waktu};
use crate::pengemudi::autopilot;
use crate::resolusi::{Gambar, Resolusi, size_for};
use crate::suara::Sound;
use crate::surya::arah;
use crate::web::{self, *};
use crate::world::run;
use js_sys::{Array, Function, Object};
use std::cell::{Cell, RefCell};
use std::collections::{HashSet, VecDeque};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Blob, EventTarget, HtmlAnchorElement, HtmlButtonElement, HtmlElement, KeyboardEvent, MediaStream, PointerEvent, Url};

/// A trace of the words at the top is there all the time.
const TRACE: f64 = 0.006;
const HDR_KEY: &str = "gass-nyalip-hdr";
/// Milliseconds without a word from the card until pictures are drawn without waiting for one.
const BISU: f64 = 2000.0;
/// What a picture is taken to cost where the card could not be timed.
const AMAN: f64 = 30.0;
const BERAT_KEY: &str = "gass-nyalip-berat";

fn num(x: f64) -> String {
    js_sys::Number::from(round(x)).to_locale_string("id-ID").into()
}
fn text(e: &HtmlElement, t: &str) {
    e.set_text_content(Some(t));
}
fn class(e: &HtmlElement, k: &str, on: bool) {
    let _ = e.class_list().toggle_with_force(k, on);
}
fn style(e: &HtmlElement, k: &str, v: &str) {
    let _ = e.style().set_property(k, v);
}
fn global(k: &str) -> JsValue {
    web::get(&js_sys::global(), k)
}
/// A page that is steered from outside.
fn hands() -> Option<Function> {
    global("HANDS").dyn_into().ok()
}
/// Who steers a ride that nobody rides: a page's own hands, or the autopilot.
pub fn kemudi(g: &Ride) -> Masukan {
    let Some(q) = hands().and_then(|f| f.call1(&JsValue::NULL, &potret(g)).ok()).filter(|q| q.is_object()) else { return autopilot(g) };
    let n = |k: &str| web::get(&q, k).as_f64().unwrap_or(0.0);
    Masukan { steer: n("steer"), gas: n("gas"), rem: n("rem"), tangan: n("tangan") }
}
fn body() -> HtmlElement {
    document().body().unwrap_throw()
}

/// What is kept in the browser: t the best time, p the most points, r the road the person is on, g the time Supri rides there, l how often he has won there, s the number the cars come from.
struct Rekor {
    o: Object,
    key: String,
}
impl Rekor {
    fn baca() -> Rekor {
        // A previous course can have a much shorter time and a different opponent target.
        let key = format!("gass-nyalip-best-{}-2", run().name);
        let old = || js_sys::JSON::parse(&window().local_storage().ok()??.get_item(&key).ok()??).ok()?.dyn_into().ok();
        Rekor { o: if hands().is_some() { None } else { old() }.unwrap_or_default(), key }
    }
    fn get(&self, k: &str) -> Option<f64> {
        web::get(&self.o, k).as_f64()
    }
    /// The same, but nought counts as nothing.
    fn some(&self, k: &str) -> Option<f64> {
        self.get(k).filter(|x| *x != 0.0 && !x.is_nan())
    }
    fn put(&self, k: &str, v: f64) {
        web::set(&self.o, k, v);
    }
    /// Where that is not allowed it lasts until the page is closed, and a page that is steered from outside neither reads nor writes any of it.
    fn keep(&self) {
        if hands().is_none()
            && let Ok(Some(s)) = window().local_storage()
            && let Ok(t) = js_sys::JSON::stringify(&self.o)
        {
            let _ = s.set_item(&self.key, &String::from(t));
        }
    }
}
/// A word at the top of the picture. firm: such a text stays its full time, and an ordinary one that comes meanwhile is refused. 1 waits its turn, 1.5 is a warning and waits half as long, 2 comes at once.
struct Kata {
    at: f64,
    ms: f64,
    firm: f64,
}
struct Antre {
    a: String,
    b: String,
    ms: f64,
    due: f64,
}
/// How large a picture is drawn, what that costs in ms, and up to how many pixels it is built up.
#[derive(Clone, Copy)]
struct Cara {
    scale: f64,
    cost: f64,
    out: f64,
}
const SMOOTH: usize = 0;
const SHARP: usize = 1;
/// One picture of a ride: where on the road, time since the last one, how much of it was this script, and what the graphics card needed.
struct Catat {
    s: f64,
    ms: f64,
    work: f64,
    parts: String,
    gpu: f64,
    six: Vec<f64>,
    after: String,
}
impl Catat {
    fn js(&self) -> Array {
        larik([
            JsValue::from(self.s),
            self.ms.into(),
            self.work.into(),
            (&self.parts).into(),
            self.gpu.into(),
            larik(self.six.iter().copied()).into(),
            (&self.after).into(),
        ])
    }
}
#[derive(Clone)]
enum Rekam {
    /// Something is about to be filmed.
    Bakal,
    Klip(Rc<Klip>),
    /// For browsers without an encoder that pages can use: the recorder they do have.
    Lama(JsValue),
}
/// The elements that the page has for the engine (game.tsx), besides the ones that are always on (papan.rs).
struct Rupa {
    muat: HtmlElement,
    gas: HtmlButtonElement,
    tirai: HtmlElement,
    kabar: HtmlElement,
    /// The word itself, and what is said about it.
    kata: [HtmlElement; 2],
    ngepot: HtmlElement,
    ngepot_isi: HtmlElement,
    hasil: HtmlElement,
    jeda: HtmlElement,
    hdr: HtmlElement,
    klip: HtmlElement,
    klip_isi: HtmlElement,
    simpan: HtmlButtonElement,
    ukur: HtmlElement,
}
impl Rupa {
    fn baca() -> Rupa {
        let kabar = el("kabar");
        let kotak = kabar.first_element_child().unwrap_throw();
        let kata = [kotak.first_element_child(), kotak.last_element_child()].map(|e| e.unwrap_throw().unchecked_into());
        Rupa {
            muat: el("muat"),
            gas: el("gas").unchecked_into(),
            tirai: el("tirai"),
            kabar,
            kata,
            ngepot: el("ngepot"),
            ngepot_isi: el("ngepot_isi"),
            hasil: el("hasil"),
            jeda: el("jeda"),
            hdr: el("ada_hdr"),
            klip: el("klip"),
            klip_isi: el("klip_isi"),
            simpan: el("simpan").unchecked_into(),
            ukur: el("ukur"),
        }
    }
}

pub struct Main {
    tanya: Rc<Tanya>,
    bengkel: Rc<Bengkel>,
    /// When the graphics card had to be found again, and whether that is going on.
    pulihan: Vec<f64>,
    pulih: bool,
    muat: Rc<Muat>,
    pub l: Perender,
    pub g: Ride,
    prediction: Prediction,
    snd: Sound,
    e: Rupa,
    papan: Papan,
    ts: bool,
    // the size of the picture, and of the window it was made for
    rupa: [f64; 2],
    force: f64,
    scale: f64,
    /// The size follows what the graphics card needs, unless somebody has asked for one.
    res: Option<Resolusi>,
    out: f64,
    hdr: bool,
    filming: Option<Rekam>,
    period: f64,
    cost: f64,
    hard: Option<f64>,
    warm: i32,
    ways: [Cara; 2],
    way: usize,
    // keys
    down: HashSet<String>,
    mine: bool,
    paused: bool,
    /// How often the person has already come to the end of a ride, down or in the gravel, and how often down.
    rides: u32,
    downs: u32,
    /// The space bar was pressed during a crash: on to the next ride.
    hurry: bool,
    fingers: bool,
    /// Fingers on the glass: which one, and how far from the left edge, 0 to 1.
    pts: Vec<(i32, f64)>,
    // starting over: a white-out into the sun, then the top of the road again
    fade: f64,
    fade_to: f64,
    last_near: f64,
    braked: bool,
    gased: bool,
    whole: bool,
    bends: Vec<([f64; 3], bool)>,
    /// The place in the last picture. A picture takes several small steps.
    seen_at: f64,
    /// Which way the picture looks on the map, in degrees.
    look: f64,
    rear: bool,
    /// Supri was beaten, so another ride comes.
    next: bool,
    told: (String, f64),
    word: Option<Kata>,
    stays: f64,
    queue: Option<Antre>,
    silent: bool,
    top: Rekor,
    /// The ride the person is on, the same one until Supri is beaten there.
    road: usize,
    salt: f64,
    /// What the person's own keys ask for right now.
    own: Masukan,
    /// Seconds since the line.
    ended: f64,
    panel: bool,
    // filming and timing
    prep: bool,
    rolled: f64,
    testing: bool,
    tested: bool,
    save: Option<Closure<dyn FnMut()>>,
    dl: Rc<RefCell<JsValue>>,
    // pacing
    slide_at: f64,
    last: f64,
    times: VecDeque<f64>,
    rate: f64,
    best: f64,
    /// Seconds of riding so far, for the size of the picture.
    umur: f64,
    slow: f64,
    tries: u32,
    shown: u32,
    ema: f64,
    last_draw: f64,
    seen: VecDeque<f64>,
    log: Vec<Catat>,
    logs: Vec<Vec<Catat>>,
    work: f64,
    parts: String,
    load: Vec<f64>,
    risen: bool,
    /// Everything is there, and the sheet waits for somebody to press Gas.
    siap: bool,
    /// The race is on.
    live: bool,
    born: f64,
    demos: usize,
    /// How many pictures are under way, and how many may be at once.
    line: Rc<Cell<i32>>,
    /// Since when nothing has come back from the card although the line is full. Nought: it does come back.
    penuh: Rc<Cell<f64>>,
    /// The card took too long over the warm-up.
    macet: bool,
    line_max: i32,
    done: Closure<dyn FnMut(JsValue)>,
}
type M = Rc<RefCell<Main>>;

/// So long at least a crash is seen, in seconds: until then a thumb on the glass or the space bar is still driving, after that it asks for the next ride.
const TONTON: f64 = 1.5;
/// So long the road is seen after the line, before the result comes over it.
const LEWAT_GARIS: f64 = 1.1;
/// What a finger holds in each quarter of the screen, from the left: turn left, turn right, handbrake, brake.
const PEDAL_JARI: [&str; 4] = ["p_kiri", "p_kanan", "p_tangan", "p_rem"];
fn key_of(code: &str) -> Option<&'static str> {
    Some(match code {
        "ArrowLeft" | "KeyA" => "l",
        "ArrowRight" | "KeyD" => "r",
        "ArrowUp" | "KeyW" => "u",
        "ArrowDown" | "KeyS" => "b",
        "Space" | "ShiftLeft" | "ShiftRight" => "s",
        _ => return None,
    })
}
/// For timing on another machine: with the F display open, 1 to 5 fix the drawing size and the pace, 6 turns building up to the screen's own pixels off and on.
fn size_of_key(k: &str) -> Option<[f64; 2]> {
    Some(match k {
        "1" => [0.7, 30.0],
        "2" => [0.85, 30.0],
        "3" => [1.0, 30.0],
        "4" => [0.85, 40.0],
        "5" => [0.7, 40.0],
        _ => return None,
    })
}

impl Main {
    // ---------- picture size: fills the window. up to 1440p worth of pixels are drawn, and on a screen that has more of them the steadying pass builds the picture up to out pixels, from many slightly shifted ones
    fn jendela() -> [f64; 2] {
        let of = |v: Hasil<JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
        [of(window().inner_width()), of(window().inner_height())]
    }
    /// The window is as wide as it was when the picture was made, and about as high.
    fn nyaris_sama(&self) -> bool {
        let ([w, h], [a, b]) = (Self::jendela(), self.rupa);
        w == a && (h - b).abs() < 0.25 * b
    }
    fn fit(&mut self) {
        self.rupa = Self::jendela();
        let (cw, ch, sc) = if self.filming.is_some() {
            (1920.0, 1080.0, self.scale)
        } else {
            let [w, h] = self.rupa;
            let q = nz(window().device_pixel_ratio(), 1.0);
            let k = min(q, (self.l.mutu.luas / (w * h)).sqrt());
            let o = min(q, (self.out / (w * h)).sqrt());
            let f = if o > k * 1.12 { o } else { k };
            let even = |x: f64| (round(x * f) as i32 & !1) as f64;
            (max(320.0, even(w)), max(180.0, even(h)), (self.scale * k) / f)
        };
        if let Err(e) = self.l.set_size(cw as u32, ch as u32, sc) {
            web_sys::console::error_1(&e);
        }
    }
    /// HDR: the sun and its glints brighter than white, on screens that can show it.
    fn lit(&mut self) -> bool {
        self.e.hdr.set_hidden(!self.l.bright(&self.tanya));
        self.l.light(self.hdr && self.filming.is_none(), &self.tanya)
    }
    fn draw(&mut self, dt: f64) {
        let v = self.g.view();
        let t = self.g.time;
        self.frame(v, dt, t, 1.0);
    }
    fn frame(&mut self, v: crate::game::View, dt: f64, t: f64, slow: f64) {
        if let Err(e) = self.l.frame(&mut self.g, v, dt, t, slow) {
            web_sys::console::error_1(&e);
        }
    }
    /// So many steps by itself, each with a picture.
    fn go(&mut self, n: i32) {
        for _ in 0..n {
            let a = autopilot(&self.g);
            self.g.step(1.0 / 60.0, a);
            self.draw(1.0 / 60.0);
        }
    }
    fn at(&mut self, s: f64) {
        let u = run().start[2];
        self.g.reset(s, 21.0, u, 0.0);
    }

    // ---------- keys
    fn restart(&mut self) {
        if !self.g.online {
            self.fade_to = 1.0;
        }
    }
    fn take(&mut self, again: bool, k: &str) {
        if !self.live {
            if k == "s" && !again {
                self.berangkat();
            }
            return;
        }
        self.snd.wake();
        if self.g.online {
            return;
        }
        // only the space bar or a tap cuts a crash short
        if !again && self.g.crash > TONTON && k == "s" {
            self.hurry = true;
        }
        if !again && self.ended > 0.0 && self.panel && k == "s" {
            self.restart();
        }
        if !self.mine {
            self.mine = true;
            if self.g.s > run().start[0] + 85.0 || self.g.ride != self.road {
                self.restart();
            } else {
                self.g.goal = Some(self.goal());
                self.g.ease();
            }
        }
    }
    fn goal(&self) -> f64 {
        goal_of(self.top.get("g").unwrap_or(f64::NAN), self.top.get("l").unwrap_or(0.0))
    }
    /// P or Escape holds the game, and any key goes on: a riding key rides at once, the others do what they always do. Only the sound can be changed meanwhile.
    fn hold(&mut self, on: bool) {
        self.paused = on;
        self.e.jeda.set_hidden(!on);
        self.snd.rest(on);
    }
    fn free(&self) -> bool {
        self.filming.is_none() && !self.testing && !self.prep
    }
    fn key(me: &M, e: &KeyboardEvent) {
        if e.meta_key() || e.ctrl_key() || e.alt_key() || body().class_list().contains("di-ruang") {
            return;
        }
        let m = &mut *me.borrow_mut();
        let code = e.code();
        let k = key_of(&code);
        if !m.live {
            if matches!(code.as_str(), "Enter" | "Space")
                && document().active_element().is_some_and(|el| matches!(el.tag_name().as_str(), "BUTTON" | "A" | "INPUT"))
            {
                return;
            }
            if m.siap && !e.repeat() && (k.is_some() || code == "Enter") {
                e.prevent_default();
                m.down.extend(k.map(String::from));
                m.berangkat();
            }
            return;
        }
        if m.g.online && matches!(code.as_str(), "KeyP" | "Escape" | "KeyR" | "KeyO" | "KeyT" | "Enter" | "KeyC") {
            return;
        }
        if m.paused {
            // the way to the two buttons
            let button = document().active_element().is_some_and(|e| e.tag_name() == "BUTTON");
            let press = matches!(code.as_str(), "Enter" | "NumpadEnter" | "Space");
            if e.repeat() || matches!(code.as_str(), "Tab" | "ShiftLeft" | "ShiftRight") || button && press {
                return;
            }
            if code == "KeyM" {
                class(&body(), "senyap", m.snd.mute());
                return;
            }
            m.hold(false);
            if let Some(k) = k {
                e.prevent_default();
                m.down.insert(k.into());
                m.take(true, k);
                return;
            }
            if press || matches!(code.as_str(), "KeyP" | "Escape") {
                return;
            }
        }
        if let Some(k) = k {
            e.prevent_default();
            m.down.insert(k.into());
            m.take(e.repeat(), k);
            return;
        }
        if e.repeat() {
            return;
        }
        let open = !m.e.ukur.hidden();
        match code.as_str() {
            "KeyR" => {
                m.restart();
                m.snd.wake();
            }
            "KeyH" => {
                let _ = body().class_list().toggle("polos");
            }
            "KeyF" => {
                m.tested = false;
                m.e.ukur.set_hidden(open);
            }
            "KeyM" => {
                m.snd.wake();
                class(&body(), "senyap", m.snd.mute());
            }
            "KeyP" | "Escape" => {
                if m.live && !m.testing && !m.prep {
                    m.hold(true);
                }
            }
            "KeyO" => {
                m.mine = false;
                m.snd.wake();
            }
            "KeyT" => spawn_local(test(me.clone())),
            _ if open && size_of_key(&e.key()).is_some() && m.free() => {
                let [scale, rate] = size_of_key(&e.key()).unwrap_or([1.0, 30.0]);
                m.scale = scale;
                m.rate = rate;
                m.best = rate;
                m.tries = 9;
                m.slow = -1e9;
                m.res = None;
                m.fit();
                m.l.cut();
            }
            _ if open && e.key() == "6" && m.free() => {
                m.out = if m.out != 0.0 { 0.0 } else { 5.4e6 };
                m.fit();
                m.l.cut();
            }
            "KeyQ" if m.free() => {
                m.way = 1 - m.way;
                let w = m.ways[m.way];
                (m.scale, m.cost, m.out) = (w.scale, w.cost, w.out);
                m.follow();
                if m.force == 0.0 {
                    m.best = m.fits();
                    m.rate = m.best;
                }
                m.slow = 0.0;
                m.tries = 0;
                m.fit();
                m.l.cut();
                let t = format!("target {} fps", m.rate);
                m.pop(if m.way == SMOOTH { "Lebih mulus" } else { "Lebih tajam" }, &t, 1300.0, 0.0);
            }
            "KeyC" => Main::film(me, m),
            "KeyX" if m.l.bright(&m.tanya) && m.filming.is_none() => {
                m.hdr = !m.hdr;
                if let Ok(Some(s)) = window().local_storage() {
                    let _ = s.set_item(HDR_KEY, if m.hdr { "1" } else { "0" });
                }
                let on = m.lit();
                let b = if m.hdr { "sorot matahari lebih terang" } else { "" };
                m.pop(if on { "HDR aktif" } else { "HDR mati" }, b, 1300.0, 0.0);
            }
            "Enter" => {
                if m.ended > 0.0 {
                    m.restart();
                } else if document().fullscreen_element().is_some() {
                    document().exit_fullscreen();
                } else if let Some(d) = document().document_element()
                    && let Ok(p) = web::call(&d, "requestFullscreen", &[])
                {
                    spawn_local(async move {
                        let _ = tunggu(p).await;
                    });
                }
            }
            _ => {}
        }
    }
    fn touch(&mut self) {
        for k in PEDAL_JARI {
            self.down.remove(k);
        }
        for (_, x) in &self.pts {
            self.down.insert(PEDAL_JARI[clamp(x * 4.0, 0.0, 3.0) as usize].into());
        }
        for k in PEDAL_JARI {
            if let Some(e) = document().get_element_by_id(k) {
                let _ = e.class_list().toggle_with_force("on", self.down.contains(k));
            }
        }
    }
    /// Hands and feet: gas, brake (reverse once the car stands), handbrake, steering. A pad gives all of them by degrees. On a touch screen the car drives by itself unless it is braked.
    fn input(&mut self) -> Masukan {
        let on = |k: &str| self.down.contains(k);
        let one = |b: bool| if b { 1.0 } else { 0.0 };
        let mut m = Masukan {
            steer: one(on("r") || on("p_kanan")) - one(on("l") || on("p_kiri")),
            gas: one(on("u")),
            rem: one(on("b") || on("p_rem")),
            tangan: one(on("s") || on("p_tangan")),
        };
        if self.fingers && m.rem == 0.0 && m.tangan == 0.0 {
            m.gas = 1.0;
        }
        for p in window().navigator().get_gamepads().unwrap_or_default().iter().filter(|p| p.is_truthy()) {
            let axes: Array = web::get(&p, "axes").unchecked_into();
            let buttons: Array = web::get(&p, "buttons").unchecked_into();
            let axis = |i: u32| axes.get(i).as_f64().unwrap_or(0.0);
            let button = |i: u32| Some(buttons.get(i)).filter(|b| b.is_object()).and_then(|b| web::get(&b, "value").as_f64()).unwrap_or(0.0);
            let a = clamp((axis(0).abs() - 0.1) / 0.88, 0.0, 1.0) * sign(axis(0));
            if a != 0.0 {
                // finer around the middle than at the end of the stick
                m.steer = a * mix(0.55, 1.0, a.abs());
                self.take(true, "");
            }
            for (i, to) in [(7, &mut m.gas), (6, &mut m.rem), (0, &mut m.tangan)] {
                let v = button(i);
                if v > 0.06 {
                    *to = max(*to, v);
                    self.take(true, "");
                }
            }
            let go = button(0) > 0.5 || button(9) > 0.5;
            if go {
                self.take(web::get(&p, "was").is_truthy(), "s");
            }
            web::set(&p, "was", go);
        }
        m
    }

    // ---------- the words at the top. their layer is there all the time, at least a trace of it, and only its opacity changes with the pictures: an animation that ends, or a layer that comes and goes over an HDR canvas, cost one picture of 65 ms each time
    fn show(&mut self, now: f64) {
        if let Some(q) = self.queue.take_if(|q| now >= q.due) {
            self.pop(&q.a, &q.b, q.ms, 2.0);
        }
        let Some(w) = &self.word else { return };
        let k = (now - w.at) / w.ms;
        if k >= 1.0 {
            self.told = (format!("end of {}", self.told.0), now);
            self.word = None;
            style(&self.e.kabar, "opacity", &TRACE.to_string());
            return;
        }
        let p = 1.0 - pow(1.0 - max(0.0, k), 1.7);
        let a = min(1.0, p / 0.12);
        let b = max(0.0, (p - 0.7) / 0.3);
        style(&self.e.kabar, "opacity", &clamp(a * (1.0 - b), TRACE, 0.996).to_string());
        style(&self.e.kabar, "transform", &format!("translateY({}px)", tetap(-18.0 * (1.0 - a), 2)));
    }
    fn pop(&mut self, a: &str, b: &str, ms: f64, firm: f64) {
        let n = kini();
        if firm == 0.0 && n < self.stays {
            return;
        }
        // a word that counts can be read before the next one takes its place
        let due = match &self.word {
            Some(w) if firm > 0.0 && firm < 2.0 && w.firm > 0.0 => w.at + if firm > 1.0 { 450.0 } else { 900.0 },
            _ => 0.0,
        };
        if due > n {
            self.queue = Some(Antre { a: a.into(), b: b.into(), ms, due });
            return;
        }
        if firm > 0.0 {
            self.queue = None;
        }
        self.stays = if firm > 0.0 { n + ms * 0.9 } else { 0.0 };
        self.told = (a.into(), n);
        if self.silent {
            return;
        }
        text(&self.e.kata[0], a);
        text(&self.e.kata[1], b);
        self.word = Some(Kata { at: n, ms, firm });
        self.show(n);
    }

    // ---------- a ride begins and ends
    /// What a new ride clears away.
    fn fresh(&mut self) {
        self.snd.stop_driver_sounds();
        self.ended = 0.0;
        self.seen_at = self.g.s;
        self.word = None;
        self.queue = None;
        self.stays = 0.0;
        style(&self.e.kabar, "opacity", &TRACE.to_string());
        self.panel = false;
        class(&self.e.hasil, "off", true);
        class(&body(), "usai", false);
        self.whole = true;
        if self.mine && self.rides > 0 {
            self.pop(if self.next { "Balapan berikutnya" } else { "Balapan ulang" }, "", 1300.0, 0.0);
        }
        self.next = false;
    }
    /// His time belongs to the road: found when the road comes up, kept until he is beaten there.
    fn meet(&mut self) {
        self.top.put("g", goal_for(if self.road > 1 { self.top.get("t") } else { None }));
        self.top.put("l", 0.0);
        self.top.put("r", self.road as f64);
    }
    fn begin(&mut self) {
        let g = &mut self.g;
        g.ride = if self.mine || self.demos < 2 { self.road } else { self.demos };
        g.salt = self.salt;
        // A fresh bank on each attempt. Scripted rides keep the seeded draw.
        g.rock_roll = if hands().is_some() || self.tanya.has("slow") { None } else { Some(random()) };
        self.g.goal = if self.mine { Some(self.goal()) } else { None };
        self.g.start(0.0);
        if self.mine {
            self.g.ease();
        }
    }
    /// Whether he was beaten, the time and by how much. Then in one line the points, one thing to tell others (the closest pass, or the top speed if no car came close) and the best time.
    fn finish(&mut self) {
        let g = &self.g;
        let t = g.done.unwrap_or(g.time);
        let lawan = selisih(g);
        let first = lawan.is_none_or(|l| l.0);
        let sum = round(g.slides) + g.passes + time_worth(t) + if lawan.is_some() && first { 500.0 } else { 0.0 };
        let rec = self.mine && self.whole;
        let (old_t, old_p) = (self.top.get("t"), self.top.get("p"));
        let new_t = rec && old_t.is_none_or(|o| !(o <= t));
        let new_p = rec && old_p.is_none_or(|o| !(o >= sum));
        let cm = max(1.0, round(g.close * 100.0));
        let fast = g.top;
        self.ended = 1e-6;
        self.g.score = sum;
        if rec {
            if new_t {
                self.top.put("t", t);
            }
            if new_p {
                self.top.put("p", sum);
            }
            if first {
                self.road += 1;
                self.next = true;
                self.meet();
            } else {
                self.top.put("l", self.top.get("l").unwrap_or(0.0) + 1.0);
            }
            self.top.keep();
        }
        text(
            &el("h_kata"),
            match lawan {
                None => "Sampai.",
                Some((true, _)) => "Menang.",
                _ => "Kalah.",
            },
        );
        class(&self.e.hasil, "menang", first);
        text(&el("h_waktu"), &waktu(t));
        el("h_lawan").set_hidden(lawan.is_none());
        let d = lawan.map_or(0.0, |l| l.1);
        text(&el("h_selisih"), &format!("{} dtk", if d < 0.1 { koma(max(0.01, d), 2) } else { koma(d, 1) }));
        text(&el("h_letak"), if first { "Di depan Supri" } else { "Di belakang Supri" });
        let poin = match old_p.filter(|_| rec) {
            Some(_) if new_p => "poin, rekor baru",
            _ => "poin",
        };
        let cerita = if cm <= 60.0 { format!("Paling mepet {cm} cm") } else { format!("Laju tertinggi {} km/jam", round(fast * 3.6)) };
        let rekor = match old_t.filter(|_| rec) {
            None => String::new(),
            Some(_) if new_t => " Rekor waktu baru.".into(),
            Some(o) => format!(" Rekor waktu {}.", waktu(o)),
        };
        text(&el("h_ket"), &format!("{} {poin}. {cerita}.{rekor}", num(sum)));
        style(&el("lagi"), "visibility", if self.mine { "" } else { "hidden" });
    }

    // ---------- pacing: every picture is shown for the same number of screen refreshes. 60 a second when the slowest place allows it, else 40 on a 120 Hz screen, else 30
    fn rates(&self) -> &'static [f64] {
        if self.filming.is_none() && self.period < 0.0105 { &[60.0, 40.0, 30.0] } else { &[60.0, 30.0] }
    }
    /// What the warm-up measures wavers by a few milliseconds from one loading to the next. Close calls go to 30, or the ride would feel different each time.
    fn fits(&self) -> f64 {
        let most = |r: f64| match r {
            60.0 if self.filming.is_some() => 12.5,
            60.0 => 15.4,
            40.0 if self.way == SMOOTH => 23.0,
            40.0 => 18.5,
            _ => 1e9,
        };
        self.rates().iter().copied().find(|&r| self.cost < most(r)).unwrap_or(30.0)
    }
    /// After a ride from top to bottom at 30: 19 of 20 pictures done by the graphics card in 20 ms, and the script quick enough, is room for 40.
    fn rise(&mut self) {
        let mut l = std::mem::take(&mut self.load);
        if self.force != 0.0
            || self.filming.is_some()
            || self.risen
            || self.rate != 30.0
            || self.period >= 0.0105
            || self.way != SHARP
            || l.len() < 700
        {
            return;
        }
        l.sort_by(f64::total_cmp);
        if l[0] > 0.0 && l[(l.len() as f64 * 0.95) as usize] < 20.0 {
            self.risen = true;
            self.best = 40.0;
            self.rate = 40.0;
            self.slow = 0.0;
            self.tries = 9;
        }
    }
    /// From here on the size of the picture follows what the graphics card needs.
    fn follow(&mut self) {
        let low = if self.l.mutu == PENUH { 0.72 } else { 0.55 };
        self.res = (!self.tanya.on("scale")).then(|| Resolusi::new(self.scale, low));
    }
    /// Tells it how the last picture went. Whether it still can make them smaller, and that would help.
    fn adapt(&mut self, late: bool) -> bool {
        if self.filming.is_some() || !self.live || self.g.time < 1.0 {
            return false;
        }
        let gpu = self.l.stats.borrow().gpu;
        let boleh = 1000.0 / self.rate;
        let Some(r) = &mut self.res else { return false };
        // when the script is what takes long, a smaller picture is no help
        let card = self.work < 0.6 * boleh && (gpu == 0.0 || gpu > 0.8 * boleh);
        self.umur += boleh / 1000.0;
        if let Some(k) = r.catat(Gambar { t: self.umur, boleh, gpu, lambat: late && card }) {
            self.scale = k;
            self.fit();
        }
        card && self.res.as_ref().is_some_and(Resolusi::sisa)
    }
    fn pace(&mut self, now: f64) {
        let d = (now - self.last) / 1000.0;
        self.last = now;
        if d > 0.0 && d < 0.1 {
            self.times.push_back(d);
            if self.times.len() > 40 {
                self.times.pop_front();
            }
            if self.times.len() > 12 {
                let mut a: Vec<f64> = self.times.iter().copied().collect();
                a.sort_by(f64::total_cmp);
                self.period = a[a.len() >> 2];
                if self.best == 0.0 && self.force == 0.0 && self.times.len() > 20 {
                    self.best = self.fits();
                    self.rate = self.best;
                }
            }
        }
    }
    /// The first second and a half is drawn behind the sheet, at the real pace, so that the graphics card is up to speed. Then the button comes up, and nothing is drawn until somebody presses it.
    fn ready(&mut self) {
        self.muat.phase("Siap jalan", 1.0);
        self.siap = true;
        class(&self.e.muat, "siap", true);
        self.e.gas.set_disabled(false);
    }
    /// Somebody wants to drive.
    fn berangkat(&mut self) {
        if self.siap && !self.live && !body().class_list().contains("di-ruang") {
            self.snd.rest(false);
            self.snd.wake();
            self.mine = true;
            self.open();
        }
    }
    /// The sheet goes aside, and the race is on.
    fn open(&mut self) {
        if !self.siap {
            self.ready();
        }
        self.live = true;
        if !self.g.online {
            self.begin();
        }
        self.g.events.clear();
        self.l.cut();
        self.fresh();
        self.last_near = -9.0;
        self.slow = 0.0;
        self.seen.clear();
        self.fade = 0.0;
        self.fade_to = 0.0;
        let _ = self.e.gas.blur();
        minggir();
    }
    fn happens(&mut self, q: Kejadian) {
        let live = self.live;
        match q {
            Kejadian::Near(q) => {
                let g = &self.g;
                let two = g.time - self.last_near < 0.5;
                self.last_near = g.time;
                let pts = g.near.map_or(0.0, |n| n.pts);
                self.snd.horn(if q.u < g.u { -1.0 } else { 1.0 }, pts / 300.0, q.jenis);
                let kata = if two { "Lewat di tengah" } else { "Nyalip tipis" };
                let b = if self.g.chain > 1.0 { format!("{kata}, {} beruntun", self.g.chain) } else { kata.into() };
                self.pop(&format!("+{pts}"), &b, 1300.0, 0.0);
            }
            Kejadian::Mate(pts) => {
                if self.mine {
                    self.pop(&format!("+{pts}"), "Supri tersalip", 1300.0, 1.0);
                }
            }
            Kejadian::Finish if !self.g.online => {
                self.finish();
                if self.mine {
                    self.rides += 1;
                    self.downs += 1;
                }
            }
            Kejadian::Clear(what, pts) => {
                if self.mine {
                    let b = if what == crate::game::Acara::Works { "Lewat perbaikan jalan" } else { "Lolos dari longsoran" };
                    self.pop(&format!("+{pts}"), b, 1300.0, 0.0);
                }
            }
            Kejadian::Stone(q) if live => self.snd.stone(&q, &self.g),
            Kejadian::Birds if live => self.snd.birds(),
            Kejadian::Cone if live => self.snd.cone(),
            Kejadian::Knock(q) if live && self.g.crash == 0.0 => self.snd.knock(q),
            Kejadian::Crash if live && self.g.online => self.pop("Tabrakan!", "Kembali ke jalan dalam 3 detik", 2400.0, 2.0),
            Kejadian::Crash if live => self.falls(),
            Kejadian::Supri if self.mine => self.pop("Supri celaka", "", 1700.0, 1.0),
            _ => {}
        }
    }
    fn falls(&mut self) {
        let g = &self.g;
        let Some(f) = &g.fall else { return };
        self.hurry = false;
        // what he fell over. until the first ride to the end, a fall off the road says what to do about it
        let learn = match g.why() {
            "fast" if self.mine && self.downs == 0 => Some(["Terlalu cepat", "Rem lebih awal. "]),
            "cut" if self.mine && self.downs == 0 => Some(["Terlalu mepet", "Ambil tikungan lebih lebar. "]),
            _ => None,
        };
        let [why, learn] = learn.unwrap_or([
            if f.by.is_some() {
                "Menabrak mobil"
            } else if f.rock.is_some() {
                "Menabrak batu"
            } else {
                match f.apa {
                    "supri" => "Menabrak Supri",
                    "tepi" => "Menabrak pembatas",
                    _ => "Keluar jalan",
                }
            },
            "",
        ]);
        let new = self.mine && self.rides < 4;
        let again = match (new, self.fingers) {
            (false, _) => "",
            (_, true) => "Ketuk untuk ulang",
            _ => "Spasi untuk ulang",
        };
        self.pop(why, format!("{learn}{again}").trim_end(), if new { 2600.0 } else { 1900.0 }, 2.0);
        if self.mine {
            self.rides += 1;
        }
    }
    fn past(&self, x: f64) -> bool {
        self.seen_at <= x && self.g.s > x
    }
    /// Hints for whoever has not come down yet.
    fn hints(&mut self) {
        if !self.mine || self.downs > 0 {
            return;
        }
        let f = self.fingers;
        let crash = self.g.crash != 0.0;
        if !self.gased && !crash {
            if f || self.own.gas > 0.5 {
                self.gased = true;
            } else if self.past(run().tips[0]) {
                self.pop("Tahan panah atas", "untuk gas", 1300.0, 0.0);
            }
        }
        if !self.braked && !crash {
            if self.own.rem > 0.5 || self.own.tangan > 0.5 {
                self.braked = true;
            } else if self.past(run().tips[1]) {
                self.pop(
                    if f { "Rem di kanan" } else { "Tahan panah bawah" },
                    if f { "gas jalan sendiri" } else { "untuk mengerem, spasi untuk rem tangan" },
                    1600.0,
                    0.0,
                );
            }
        }
        // sharp bends, until they are round them, and too fast for them
        let s = self.g.s;
        for i in 0..self.bends.len() {
            let ([at, end, v], new) = self.bends[i];
            if crash {
                if s > at && s < end {
                    self.bends[i].1 = true;
                }
            } else if s > end {
                if self.seen_at <= end && self.fade_to == 0.0 {
                    self.bends[i].1 = false;
                }
            } else if new && self.past(at) && self.g.v > v {
                self.pop("Tikungan tajam", if f { "tahan rem di kanan" } else { "tahan panah bawah untuk mengerem" }, 1700.0, 1.0);
            }
        }
    }
    fn tick(me: &M, now: f64) {
        if putus() && !me.borrow().pulih {
            me.borrow_mut().pulih = true;
            spawn_local(pulihkan(me.clone()));
        }
        let m = &mut *me.borrow_mut();
        if m.pulih {
            return;
        }
        m.pace(now);
        if now - m.last_draw < (1.0 / m.rate - m.period * 0.5) * 1000.0 {
            return; // by the clock, not by counting refreshes: the browser leaves some out while the graphics card is busy
        }
        // Avoid queuing extra pictures of old steering while the GPU is busy.
        let in_flight = if m.g.online { m.line_max.min(2) } else { m.line_max };
        if m.line.get() >= in_flight {
            m.penuh.set(nz(m.penuh.get(), now));
            // where the word that they are done never comes, the browser alone sets the pace, until one does come
            if now - m.penuh.get() < BISU {
                return;
            }
        }
        let real = (now - m.last_draw) / 1000.0;
        m.last_draw = now;
        m.show(now);
        if !m.live {
            if m.siap {
                m.input();
                return;
            }
            m.born += min(real, 0.5);
            if m.born > 1.5 {
                if hands().is_some() {
                    m.open();
                } else {
                    m.ready();
                    return;
                }
            }
        }
        if (real > 0.25 && !m.g.online && !m.tanya.has("slow")) || m.paused || m.testing || m.prep || document().hidden() {
            return;
        }
        let dt = if m.g.online {
            real.min(0.1)
        } else if m.filming.is_some() && now - m.rolled < 1200.0 {
            1.0 / m.rate
        } else {
            min(1.0, max(1.0, round(real / m.period)) * m.period)
        };
        m.ema += (real - m.ema) * 0.05;
        if m.live {
            let st = m.l.stats.borrow();
            let after = if now - m.told.1 < 250.0 { m.told.0.clone() } else { String::new() };
            m.log.push(Catat {
                s: m.g.s,
                ms: real * 1e3,
                work: m.work,
                parts: std::mem::take(&mut m.parts),
                gpu: st.gpu,
                six: st.parts.clone(),
                after,
            });
            m.load.push(st.gpu);
        }
        let begun = kini();
        m.seen.push_back(real);
        if m.seen.len() > 120 {
            m.seen.pop_front();
        }
        let late = real > 1.0 / m.rate + m.period * 0.6;
        let shrinks = m.adapt(late);
        if m.force == 0.0 && m.best != 0.0 && m.rate > 30.0 {
            m.slow = match late {
                // a smaller picture is tried before a slower pace
                true if shrinks => m.slow,
                true => m.slow + 1.0,
                _ => max(0.0, m.slow - 0.12),
            };
            if m.slow > 14.0 {
                let l = m.rates();
                let i = l.iter().position(|r| *r == m.rate).map_or(0, |i| i + 1);
                m.rate = l[i.min(l.len() - 1)];
                m.slow = 0.0;
            }
        }
        // the end of a ride: the world slows down while he rolls on into the sun, then the result comes over it and stays until a key starts the next one
        let calm = if m.ended > 0.0 { (1.0 - 0.76 * sst(0.0, 0.9, m.ended)) * clamp((run().stop - m.g.s) / 14.0, 0.0, 1.0) } else { 1.0 };
        let n = max(1.0, (dt * 120.0 - 0.01).ceil());
        let h = (dt / n) * calm;
        if m.ended > 0.0 {
            m.ended += dt;
        }
        // Room packets advance the simulation, even when the graphics card skips a frame.
        if !m.g.online {
            for _ in 0..n as i32 {
                let q = if m.mine { m.input() } else { autopilot(&m.g) };
                m.own = q;
                m.g.step(h, q);
            }
        }
        for q in std::mem::take(&mut m.g.events) {
            m.happens(q);
        }
        // a crash is watched until the car lies still, or until it has gone far down the bank. the space bar ends it
        let long = if m.hurry {
            TONTON
        } else if m.g.gone() {
            2.2
        } else {
            5.2
        };
        if !m.g.online && (m.g.crash > long || m.g.fall.as_ref().is_some_and(|f| f.still > 2.4)) && m.fade_to == 0.0 {
            m.fade_to = 1.0;
        }
        m.hints();
        m.seen_at = m.g.s;
        if m.ended > 0.0 {
            if !m.panel && m.ended > LEWAT_GARIS {
                m.panel = true;
                class(&m.e.hasil, "off", false);
                class(&body(), "usai", true);
            }
            if m.filming.is_some() {
                if m.ended > 3.2 {
                    Main::film(me, m);
                }
            } else if !m.mine && m.ended > 5.0 {
                m.fade_to = 1.0;
            }
        }
        let speed = match (m.fade_to != 0.0, m.g.crash != 0.0 || m.ended > 0.0) {
            (true, true) => 11.0,
            (true, _) => 5.0,
            _ if m.rides > 0 => 4.5,
            _ => 2.6,
        };
        m.fade += (m.fade_to - m.fade) * (1.0 - exp(-dt * speed));
        if m.fade_to != 0.0 && m.fade > 0.97 {
            m.demos += 1;
            m.begin();
            m.l.cut();
            m.fade_to = 0.0;
            m.last_near = -9.0;
            m.fresh();
            let log = std::mem::take(&mut m.log);
            m.logs.push(log);
            m.rise();
            if m.rate < m.best && m.tries < 3 {
                m.rate = m.best;
                m.tries += 1;
                m.slow = 0.0;
            }
        }
        style(&m.e.tirai, "opacity", &if m.fade < 0.004 { 0.0 } else { m.fade }.to_string());
        let picture = if m.g.online {
            // Read the pad on the draw boundary as well as on the network
            // timer. A late packet or a delayed poll must not gate steering.
            m.own = m.input();
            m.prediction.present(&mut m.g, m.own, dt)
        } else {
            &mut m.g
        };
        let v = picture.view_facing(m.rear);
        m.look = arah(v.c.f[0], v.c.f[1]);
        m.papan.gerak(picture);
        let ridden = kini() - begun;
        let t = picture.time;
        let motor = picture.b;
        let mata = [v.c.c, v.c.f];
        m.frame(v, dt, t, calm);
        m.line.set((m.line.get() + 1).min(m.line_max));
        let _ = web::call(&m.l.done(), "then", &[m.done.as_ref().clone(), m.done.as_ref().clone()]);
        if let Some(Rekam::Klip(k)) = &m.filming
            && let Err(e) = k.grab(dt)
        {
            web_sys::console::error_1(&e);
        }
        m.snd.set(&mut m.g, motor, mata, dt, calm);
        m.work = kini() - begun;
        if m.work > 30.0 {
            let sp = m.l.stats.borrow().split;
            let f = |x: f64| tetap(x, 0);
            m.parts = format!(
                " (ride {}, body {}, shadows {}, picture {}, sending {}, sound {})",
                f(ridden),
                f(sp[0]),
                f(sp[1]),
                f(sp[2]),
                f(sp[3]),
                f(m.work - ridden - sp[0] - sp[1] - sp[2] - sp[3])
            );
        }
        m.shown += 1;
        if m.shown % 6 == 0 {
            m.numbers(now);
        }
    }
    /// The numbers on the picture.
    fn numbers(&mut self, now: f64) {
        let (g, e) = (&self.g, &self.e);
        self.papan.tulis(g, self.look);
        // while he slides it counts up. what it came to stays for a second and a bit after the car is straight again
        let on = g.slide_run > 0.0;
        let run = if on { Some([g.slide_run, g.run_pts]) } else { g.last_run };
        if on {
            self.slide_at = now;
        }
        style(&e.ngepot, "opacity", if run.is_some_and(|r| r[0] > 3.0) && now - self.slide_at < 1300.0 { "1" } else { "0" });
        if let Some(r) = run {
            let more = if r[1] >= 10.0 { format!(", +{}", num(r[1])) } else { String::new() };
            text(&e.ngepot_isi, &format!("Ngepot {} m{more}", tetap(r[0], 0)));
        }
        if !e.ukur.hidden() && !self.tested {
            let on = self.l.light(self.hdr && self.filming.is_none(), &self.tanya);
            text(&self.e.ukur, &self.report(on));
        }
    }
    /// What the F key shows.
    fn report(&self, hdr: bool) -> String {
        let mut a: Vec<f64> = self.seen.iter().copied().collect();
        a.sort_by(f64::total_cmp);
        let st = self.l.stats.borrow();
        let [rw, rh, cw, ch] = self.l.size();
        let load = self.muat.log.borrow();
        let steps: Vec<String> = load.windows(2).map(|w| format!("{} {} s", w[0].0, tetap(w[1].1 - w[0].1, 1))).collect();
        let mut long: Vec<&Catat> = self.log.iter().collect();
        long.sort_by(|x, y| y.ms.total_cmp(&x.ms));
        let waits: Vec<String> = long
            .iter()
            .take(4)
            .map(|x| {
                let after = if x.after.is_empty() { String::new() } else { format!(", just after \"{}\"", x.after) };
                format!("{} ms at {} m, script {}{}{after}", tetap(x.ms, 0), tetap(x.s, 0), tetap(x.work, 0), x.parts)
            })
            .collect();
        format!(
            "{} fps, aiming for {} on a {} Hz screen\ndrawn {rw} x {rh}, shown {cw} x {ch}{}\nslowest 1 in 20: {} ms\ngraphics card: {} ms\n{}\n{}k triangles, {}% size\nwarm-up {} ms\nloading: {}, in all {} s\nlongest waits: {}",
            tetap(1.0 / self.ema, 0),
            self.rate,
            tetap(1.0 / self.period, 0),
            if hdr { ", HDR" } else { "" },
            tetap(a.get((a.len() as f64 * 0.95) as usize).map_or(0.0, |x| x * 1000.0), 1),
            tetap(st.gpu, 1),
            st.parts.iter().map(|x| tetap(*x, 1)).collect::<Vec<_>>().join(" "),
            round(st.tris / 1000.0),
            round(self.scale * 100.0),
            tetap(self.cost, 1),
            steps.join(", "),
            tetap(load.last().map_or(0.0, |l| l.1), 1),
            waits.join("\n  ")
        )
    }

    // ---------- film a clip: C starts the ride over and records the live picture and sound at 1920 x 1080. C again, or the end of the road, stops it
    fn film(me: &M, m: &mut Main) {
        match m.filming.clone() {
            Some(Rekam::Bakal) => {}
            Some(Rekam::Lama(r)) => {
                let _ = web::call(&r, "stop", &[]);
            }
            Some(Rekam::Klip(k)) => {
                let sec = k.seconds();
                m.filmed();
                text(&m.e.klip_isi, "Menyusun klip");
                m.e.simpan.set_disabled(true);
                m.e.klip.set_hidden(false);
                let me = me.clone();
                spawn_local(async move {
                    match k.stop().await {
                        Ok(b) => Main::offer(&me, b, "mp4", sec),
                        Err(e) => text(&me.borrow().e.klip_isi, &format!("Perekaman gagal. {}", pesan(&e))),
                    }
                });
            }
            None => {
                if m.testing || m.prep {
                    return;
                }
                m.snd.wake();
                m.filming = Some(Rekam::Bakal);
                m.prep = true;
                m.lit();
                if m.force == 0.0 {
                    m.best = m.fits();
                    m.rate = m.best;
                }
                m.fit();
                style(&m.l.cv, "object-fit", "contain");
                m.g.start(0.0);
                m.l.cut();
                m.fade = 0.0;
                m.fade_to = 0.0;
                m.last_near = -9.0;
                m.fresh();
                m.e.klip.set_hidden(false);
                text(&m.e.klip_isi, "Menyiapkan rekaman");
                m.e.simpan.set_disabled(true);
                text(&m.e.simpan, "Simpan");
                let au = m.snd.stream();
                spawn_local(roll(me.clone(), au));
            }
        }
    }
    fn filmed(&mut self) {
        self.filming = None;
        self.lit();
        if self.force == 0.0 {
            self.best = self.fits();
            self.rate = self.best;
        }
        style(&self.l.cv, "object-fit", "");
        self.fit();
        self.l.cut();
    }
    fn offer(me: &M, b: Blob, ext: &'static str, sec: f64) {
        web::set(&js_sys::global(), "CLIP", &b);
        let mut m = me.borrow_mut();
        text(&m.e.klip_isi, &format!("Klip siap, {} detik, {} MB", tetap(sec, 0), round(b.size() / 1e6)));
        text(&m.e.simpan, "Simpan");
        m.e.simpan.set_disabled(false);
        m.e.klip.set_hidden(false);
        let (dl, card, btn) = (m.dl.clone(), m.e.klip.clone(), m.e.simpan.clone());
        let f = Closure::<dyn FnMut()>::new(move || {
            let at: String = js_sys::Date::new_0().to_iso_string().into();
            let at: String = at[..16].chars().filter(|c| !matches!(c, '-' | ':' | 'T')).collect();
            let filename = format!("gass-nyalip-{at}.{ext}");
            let d = dl.borrow().clone();
            if d.is_undefined() {
                let go = || -> Hasil<()> {
                    let a: HtmlAnchorElement = document().create_element("a")?.unchecked_into();
                    let url = Url::create_object_url_with_blob(&b)?;
                    a.set_href(&url);
                    a.set_download(&filename);
                    a.click();
                    spawn_local(async move {
                        jeda(60_000).await;
                        let _ = Url::revoke_object_url(&url);
                    });
                    Ok(())
                };
                let _ = go();
                card.set_hidden(true);
                return;
            }
            btn.set_disabled(true);
            let (card, btn, b) = (card.clone(), btn.clone(), b.clone());
            spawn_local(async move {
                let save = async { tunggu(web::call(&d, "save", &[js!(filename: filename, data: b).into()])?).await };
                match save.await {
                    Ok(_) => card.set_hidden(true),
                    Err(e) => {
                        btn.set_disabled(false);
                        let no = e.is_object() && web::get(&e, "code").as_string().as_deref() == Some("declined");
                        text(&btn, if no { "Simpan" } else { "Coba lagi" });
                    }
                }
            });
        });
        m.e.simpan.set_onclick(Some(f.as_ref().unchecked_ref()));
        m.save = Some(f);
    }
    /// Begins to draw on at the real pace after something else had the picture.
    fn resume(&mut self) {
        let t = kini();
        self.last = t;
        self.last_draw = t;
    }
}

// ---------- what goes on for longer than one picture. nobody holds on to the ride while waiting
/// The graphics card is gone and everything on it: the sheet comes back, all of it is made anew, and the ride waits where it was until somebody goes on.
async fn pulihkan(me: M) {
    let (bengkel, muat) = (me.borrow().bengkel.clone(), Rc::new(Muat::default()));
    let (gl, mutu) = {
        let m = &mut *me.borrow_mut();
        m.pulihan.retain(|t| kini() - t < 180e3);
        m.pulihan.push(kini());
        m.muat = muat.clone();
        m.snd.rest(true);
        for k in ["lewat", "siap"] {
            class(&m.e.muat, k, false);
        }
        (m.l.kartu.gl.is_some(), m.l.mutu)
    };
    say("Memulihkan grafis", false);
    // a card that goes again and again will not be better for being asked once more
    let baru = if me.borrow().pulihan.len() > 3 { Err(salah(TERPUTUS)) } else { bengkel.ulang(gl, mutu, &muat).await };
    let (l, ts) = match baru {
        Ok(q) => q,
        Err(e) => {
            web_sys::console::error_1(&e);
            return say(TERPUTUS, true);
        }
    };
    {
        let m = &mut *me.borrow_mut();
        (m.l, m.ts) = (l, ts);
        // pictures that were under way may be told to be done much later, or never
        m.line = Rc::new(Cell::new(0));
        m.penuh = Rc::default();
        let baru = selesai(m.line.clone(), m.penuh.clone());
        std::mem::replace(&mut m.done, baru).forget();
        m.lit();
        m.fit();
        m.l.cut();
        // nothing moves meanwhile
        (0..12).for_each(|_| m.draw(0.0));
    }
    card_done(&me).await;
    pinjamkan(&me, ts);
    hook(&me);
    let m = &mut *me.borrow_mut();
    m.pulih = false;
    m.times.clear();
    m.last_draw = kini();
    m.down.clear();
    m.snd.rest(false);
    if m.live {
        m.hold(!m.g.online && !m.testing && !m.prep && m.filming.is_none());
        minggir();
    } else if m.siap {
        m.ready();
    }
}
fn pinjamkan(me: &M, ts: bool) {
    let me = me.clone();
    crate::mulai::game(Rc::new(move |f| f(&mut me.borrow_mut().l)), ts);
}
/// One picture less under way.
fn selesai(line: Rc<Cell<i32>>, penuh: Rc<Cell<f64>>) -> Closure<dyn FnMut(JsValue)> {
    Closure::new(move |_| {
        line.set((line.get() - 1).max(0));
        penuh.set(0.0);
    })
}
/// Waits for the card, but not for ever.
async fn card_done(me: &M) {
    if jaga::bisu() || me.borrow().macet {
        return;
    }
    let mut p = Box::pin(tunggu(me.borrow().l.done()));
    if jaga::dalam(&mut p, jaga::SABAR).await.is_none() {
        me.borrow_mut().macet = true;
        // a slow card answers yet, one that hangs or a word that got lost does not
        if jaga::dalam(&mut p, jaga::LAGI).await.is_none() {
            jaga::anggap_bisu(true);
        }
    }
}
/// The card does not keep up, or does not say so: the lightest way that still looks right, without any further timing.
fn aman(m: &mut Main, muat: &Muat) {
    muat.mark("aman");
    if !m.tanya.on("mutu") {
        m.l.mutu = m.l.mutu.turun();
    }
    let out = min(m.out, keluar(&m.l.mutu) * 1e6);
    let way = Cara { scale: if m.tanya.on("scale") { m.scale } else { 0.75 }, cost: AMAN, out };
    m.ways = [way; 2];
    (m.scale, m.cost, m.out) = (way.scale, way.cost, way.out);
    m.fit();
}
/// kasar: only roughly, to find the place that is worth timing well.
async fn time(me: &M, s0: f64, kasar: bool) -> f64 {
    if me.borrow().macet || jaga::bisu() {
        return AMAN;
    }
    let warm = {
        let m = &mut *me.borrow_mut();
        if s0 != 0.0 {
            m.at(s0)
        } else {
            m.g.start(0.0)
        }
        m.l.cut();
        m.warm != 0
    };
    let n = if !warm {
        1
    } else if kasar {
        2
    } else {
        4
    };
    let t0 = kini();
    me.borrow_mut().go(n);
    card_done(me).await;
    let ms = (kini() - t0) / n as f64;
    let t0 = kini();
    // a slow card is timed just as well with fewer pictures
    let n = if warm { clamp(140.0 / ms, 3.0, if kasar { 4.0 } else { 9.0 }) as i32 } else { 1 };
    me.borrow_mut().go(n);
    card_done(me).await;
    me.borrow().muat.langkah();
    (kini() - t0) / n as f64
}
/// Other programs and a chip that has not sped up yet only ever make a place look slower than it is, so the slowest one is timed again until it stops getting faster, and its best time counts.
/// Once all of them have been timed, only the slowest one is timed again at another size.
async fn survey(me: &M) -> f64 {
    let (hard, warm) = {
        let m = me.borrow();
        (m.hard, m.warm != 0)
    };
    if let Some(s) = hard {
        let a = time(me, s, false).await;
        return min(a, time(me, s, false).await);
    }
    if warm {
        time(me, 0.0, true).await;
    }
    let q: &[f64] = if warm { run().survey } else { &[0.0] };
    let mut t = vec![];
    for s in q {
        t.push(time(me, *s, warm).await);
    }
    let slowest = |t: &[f64]| {
        let m = max_of(t);
        (m, t.iter().position(|x| *x == m).unwrap_or(0))
    };
    if warm {
        for _ in 0..5 {
            let (m, i) = slowest(&t);
            t[i] = min(m, time(me, q[i], false).await);
            if t[i] > m * 0.97 {
                break;
            }
        }
    }
    let (m, i) = slowest(&t);
    me.borrow_mut().hard = Some(q[i]);
    m
}
/// Draws smaller and smaller until a picture takes no longer than ms.
async fn shrink(me: &M, ms: f64, low: f64, full: f64) -> Cara {
    let mut k = 1.0;
    let mut c = full;
    for i in 0..3 {
        if !(c > ms * 1.04 && k > low) {
            break;
        }
        k = if i > 0 { max(low, k * 0.94) } else { size_for(ms, full, low) };
        {
            let mut m = me.borrow_mut();
            m.scale = k;
            m.fit();
        }
        c = survey(me).await;
    }
    Cara { scale: k, cost: c, out: 0.0 }
}
/// Speed test: times the same places at several picture sizes, as fast as the graphics card can go.
async fn test(me: M) {
    {
        let mut m = me.borrow_mut();
        if m.testing {
            return;
        }
        m.testing = true;
        m.e.ukur.set_hidden(false);
    }
    let places = run().test;
    let mut rows: Vec<String> = vec![];
    let show = |rows: &[String], t: &str| {
        let head: String = places.iter().map(|p| format!("{:>6}", format!("{p} m"))).collect();
        let mut l = vec!["Speed test, 1920 x 1080 window, ms a frame".to_string(), format!("drawn at  {head}   worst  even rate")];
        l.extend(rows.iter().cloned());
        l.push(t.into());
        text(&me.borrow().e.ukur, &l.join("\n"));
    };
    show(&rows, "running");
    for k in [0.6, 0.75, 0.85, 1.0] {
        {
            let m = &mut *me.borrow_mut();
            let _ = m.l.set_size(1920, 1080, k);
            m.l.cut();
        }
        let (w, h) = (round(1920.0 * k), round(1080.0 * k));
        let mut ms = vec![];
        for s in places {
            {
                let m = &mut *me.borrow_mut();
                m.at(*s);
                m.go(5);
            }
            card_done(&me).await;
            let t0 = kini();
            me.borrow_mut().go(24);
            card_done(&me).await;
            ms.push((kini() - t0) / 24.0);
            show(&rows, &format!("running {w} x {h}"));
        }
        let worst = max_of(&ms);
        let rate = if worst < 15.8 {
            "60"
        } else if worst < 32.0 {
            "30"
        } else {
            "under 30"
        };
        let each: String = ms.iter().map(|x| format!("{:>6}", tetap(*x, 1))).collect();
        let parts = me.borrow().l.stats.borrow().parts.iter().map(|x| tetap(*x, 1)).collect::<Vec<_>>().join(" ");
        rows.push(format!("{:<10}{each}  {:>5}   {rate}   {parts}", format!("{w}x{h}"), tetap(worst, 1)));
    }
    show(&rows, "done. columns at the end: rider, rider shadow, scene, steadying, blur, final");
    web::set(&js_sys::global(), "SPEED", larik(rows.iter()));
    let m = &mut *me.borrow_mut();
    m.fit();
    m.g.start(0.0);
    m.l.cut();
    m.resume();
    m.testing = false;
    m.tested = true;
}
/// The recording gets under way.
async fn roll(me: M, au: Option<MediaStream>) {
    let cv = me.borrow().l.cv.clone();
    let rec = clip(&cv, 1920, 1080, au.as_ref()).await.ok().flatten().map(Rc::new);
    let mut old = None;
    if rec.is_none() {
        old = recorder(&me, au.as_ref()).await.ok().flatten();
        if old.is_none() {
            let m = &mut *me.borrow_mut();
            m.filmed();
            m.prep = false;
            text(&m.e.klip_isi, "Peramban ini tidak bisa merekam");
            return;
        }
    }
    // the frames just before the opening are drawn but not kept: the first one of the clip is already steady, and the encoder is up to speed
    let lead = if rec.is_some() { me.borrow().tanya.num("lead", 24.0) } else { 8.0 };
    {
        let m = &mut *me.borrow_mut();
        m.g.start(lead / 30.0);
        m.l.cut();
    }
    let n = lead as i32;
    for i in 0..n {
        {
            let m = &mut *me.borrow_mut();
            for _ in 0..2 {
                let a = autopilot(&m.g);
                m.g.step(1.0 / 60.0, a);
            }
            if i == n - 1 {
                rec.iter().for_each(|r| r.roll());
            }
            m.draw(1.0 / 30.0);
            if let Some(r) = &rec {
                let _ = r.grab(1.0 / 30.0);
            }
        }
        card_done(&me).await;
    }
    let m = &mut *me.borrow_mut();
    m.g.events.clear();
    if let Some(r) = rec {
        m.filming = Some(Rekam::Klip(r));
    } else if let Some(r) = old {
        let _ = web::call(&r, "start", &[1000.into()]);
        m.filming = Some(Rekam::Lama(r));
    }
    m.resume();
    m.rolled = m.last;
    m.prep = false;
    text(&m.e.klip_isi, "Merekam. Tekan C untuk berhenti");
}
async fn recorder(me: &M, au: Option<&MediaStream>) -> Hasil<Option<JsValue>> {
    let kind = global("MediaRecorder");
    let cv = me.borrow().l.cv.clone();
    if kind.is_undefined() || web::get(&cv, "captureStream").is_undefined() {
        return Ok(None);
    }
    let good = |t: &&str| web::call(&kind, "isTypeSupported", &[(*t).into()]).is_ok_and(|v| v.is_truthy());
    let kinds =
        ["video/mp4;codecs=avc1.640033,mp4a.40.2", "video/mp4;codecs=avc1.640033,opus", "video/mp4", "video/webm;codecs=vp9,opus", "video/webm"];
    let Some(kind_) = kinds.into_iter().find(good) else { return Ok(None) };
    let st: MediaStream = web::call(&cv, "captureStream", &[60.into()])?.unchecked_into();
    if let Some(au) = au {
        for t in au.get_audio_tracks().iter() {
            web::call(&st, "addTrack", &[t.into()])?;
        }
    }
    let new = || {
        let opt = js!(mimeType: kind_, videoBitsPerSecond: 42e6, audioBitsPerSecond: 192e3);
        js_sys::Reflect::construct(kind.unchecked_ref::<Function>(), &larik([JsValue::from(&st), opt.into()]))
    };
    // a new picture size and a starting encoder both stall for a moment: let that happen on a recording that is thrown away
    let dry = async {
        let dry = new()?;
        web::call(&dry, "start", &[])?;
        for _ in 0..16 {
            me.borrow_mut().draw(1.0 / 60.0);
            card_done(me).await;
            gambar_berikut().await;
        }
        web::call(&dry, "stop", &[])
    };
    let _ = dry.await;
    let r = new()?;
    let t0 = Rc::new(Cell::new(0.0));
    let parts = Array::new();
    let on = |k: &str, f: Closure<dyn FnMut(JsValue)>| {
        web::set(&r, k, f.as_ref());
        f.forget();
    };
    on("onstart", {
        let t0 = t0.clone();
        Closure::new(move |_| t0.set(kini()))
    });
    on("ondataavailable", {
        let parts = parts.clone();
        Closure::new(move |e: JsValue| {
            let d = web::get(&e, "data");
            if web::get(&d, "size").is_truthy() {
                parts.push(&d);
            }
        })
    });
    on("onstop", {
        let me = me.clone();
        Closure::new(move |_| {
            me.borrow_mut().filmed();
            for t in st.get_video_tracks().iter() {
                let _ = web::call(&t, "stop", &[]);
            }
            let kind = kind_.split(';').next().unwrap_or_default();
            if let Ok(b) = Blob::new_with_blob_sequence_and_options(&parts, &sebagai(js!(type: kind))) {
                Main::offer(&me, b, if kind.contains("mp4") { "mp4" } else { "webm" }, (kini() - t0.get()) / 1000.0);
            }
        })
    });
    Ok(Some(r))
}

/// Up to how many million pixels a picture is built up from several smaller ones.
fn keluar(m: &Mutu) -> f64 {
    if *m == PENUH { 5.4 } else { m.luas / 1e6 }
}
/// How often the screen is refreshed, listened to while the world is being built.
#[derive(Clone, Default)]
pub struct Detak(Rc<RefCell<Vec<f64>>>);
impl Detak {
    pub fn dengar(&self) {
        let t = self.0.clone();
        spawn_local(async move {
            while t.borrow().len() < 60 {
                let n = gambar_berikut().await;
                t.borrow_mut().push(n);
            }
        });
    }
    /// Seconds from one picture to the next. Those that came late are not listened to.
    fn baca(&self) -> Option<f64> {
        let t = self.0.borrow();
        let mut d: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
        d.sort_by(f64::total_cmp);
        (t.len() > 12).then(|| d[t.len() >> 2] / 1000.0)
    }
}
pub async fn play(tanya: Rc<Tanya>, muat: Rc<Muat>, l: Perender, g: Ride, ts: bool, bengkel: Bengkel, detak: Detak) -> Hasil<()> {
    let store = || window().local_storage().ok()?;
    let hdr = !tanya.is("hdr", "0") && store().and_then(|s| s.get_item(HDR_KEY).ok()?).as_deref() != Some("0");
    let (scale, out) = (tanya.num("scale", 1.0), tanya.num("out", keluar(&l.mutu)) * 1e6);
    let line = Rc::new(Cell::new(0));
    let penuh = Rc::new(Cell::new(0.0));
    let done = selesai(line.clone(), penuh.clone());
    let way = Cara { scale, cost: 0.0, out };
    let force = tanya.num("fps", 0.0);
    let me: M = Rc::new(RefCell::new(Main {
        snd: Sound::default(),
        e: Rupa::baca(),
        papan: Papan::baca(),
        ts,
        rupa: [0.0; 2],
        force,
        scale,
        res: None,
        out,
        hdr,
        filming: None,
        period: 1.0 / 60.0,
        cost: 0.0,
        hard: None,
        warm: tanya.num0("warm", 6.0) as i32,
        ways: [way; 2],
        way: SHARP,
        down: HashSet::new(),
        mine: false,
        paused: false,
        rides: 0,
        downs: 0,
        hurry: false,
        fingers: false,
        pts: vec![],
        fade: 0.0,
        fade_to: 0.0,
        last_near: -9.0,
        braked: false,
        gased: false,
        whole: true,
        bends: run().bends.iter().map(|b| (*b, true)).collect(),
        seen_at: 0.0,
        look: 0.0,
        rear: false,
        next: false,
        told: (String::new(), -1e9),
        word: None,
        stays: 0.0,
        queue: None,
        silent: tanya.has("nopop"),
        top: Rekor::baca(),
        road: 1,
        salt: 0.0,
        own: Masukan::default(),
        prediction: Prediction::default(),
        ended: 0.0,
        panel: false,
        prep: false,
        rolled: 0.0,
        testing: false,
        tested: false,
        save: None,
        dl: Rc::default(),
        slide_at: -1e9,
        last: 0.0,
        times: VecDeque::new(),
        rate: nz(force, 60.0),
        best: 0.0,
        umur: 0.0,
        slow: 0.0,
        tries: 0,
        shown: 0,
        ema: 0.0,
        last_draw: 0.0,
        seen: VecDeque::new(),
        log: vec![],
        logs: vec![],
        work: 0.0,
        parts: String::new(),
        load: vec![],
        risen: false,
        siap: false,
        live: tanya.has("slow"),
        born: 0.0,
        demos: 1,
        line,
        penuh,
        macet: false,
        line_max: nz(tanya.num0("line", 3.0), 99.0) as i32,
        done,
        l,
        g,
        bengkel: Rc::new(bengkel),
        pulihan: vec![],
        pulih: false,
        tanya: tanya.clone(),
        muat: muat.clone(),
    }));
    pinjamkan(&me, ts);
    {
        let m = &mut *me.borrow_mut();
        m.lit();
        m.fit();
        m.g.start(0.0);
    }
    if let Ok(Some(q)) = window().match_media("(dynamic-range: high)") {
        let me = me.clone();
        dengar(&q, "change", move |_: JsValue| {
            me.borrow_mut().lit();
        });
    }
    {
        let me = me.clone();
        let turn = Rc::new(Cell::new(0));
        dengar(&window(), "resize", move |_: JsValue| {
            // on a phone the address bar slides in and out and changes the height a little. making every picture anew for that flickers and takes memory twice over, so the page crops this one meanwhile
            if me.try_borrow().is_ok_and(|m| m.l.mutu.nama == PONSEL.nama && m.nyaris_sama()) {
                return;
            }
            turn.set(turn.get() + 1);
            let (me, turn, mine) = (me.clone(), turn.clone(), turn.get());
            spawn_local(async move {
                jeda(180).await;
                if turn.get() == mine {
                    {
                        let m = &mut *me.borrow_mut();
                        m.fit();
                        m.l.cut();
                    }
                    // a game that is held draws nothing by itself, and the old picture would stay, stretched to the new shape
                    for _ in 0..8 {
                        gambar_berikut().await;
                        let m = &mut *me.borrow_mut();
                        if !m.paused || turn.get() != mine {
                            break;
                        }
                        m.draw(0.0);
                    }
                }
            });
        });
    }
    // ---------- draw every kind of place once behind the loading text, so nothing stalls later, and time it
    if let Some(p) = detak.baca() {
        me.borrow_mut().period = p;
    }
    muat.phase("Memanaskan mesin", DISIAPKAN);
    me.borrow_mut().l.sembunyi(true);
    muat.tiap.set((0.97 - DISIAPKAN) / (run().places.len() + run().survey.len() + 5) as f64);
    let warm = me.borrow().warm;
    // which place is the slowest does not change from one visit to the next. how slow it is is timed each time
    let known = store().and_then(|s| s.get_item(BERAT_KEY).ok()?);
    if warm != 0 {
        // that everything has been drawn once is what counts here, not how large
        if let Err(e) = me.borrow_mut().l.set_size(640, 360, 1.0) {
            web_sys::console::error_1(&e);
        }
    }
    for &s in run().places {
        {
            let m = &mut *me.borrow_mut();
            m.g.ride = if run().twice.contains(&s) { 2 } else { 1 };
            m.at(s);
            // the browser and the driver remember what they have drawn on a visit before
            m.go(if known.is_some() { min(warm as f64, 3.0) as i32 } else { warm });
        }
        card_done(&me).await;
        muat.langkah();
        if me.borrow().macet || jaga::bisu() {
            break;
        }
    }
    me.borrow_mut().fit();
    // one place first: a card that needs that long for it gets less to draw, before all the others are timed
    if warm != 0 && !tanya.on("mutu") && time(&me, run().survey[1], false).await > 45.0 {
        let m = &mut *me.borrow_mut();
        m.l.mutu = m.l.mutu.turun();
        m.out = min(m.out, keluar(&m.l.mutu) * 1e6);
        m.fit();
    }
    let out = me.borrow().out;
    let low = if me.borrow().l.mutu == PENUH { [0.86, 0.72] } else { [0.75, 0.55] };
    let kunci = me.borrow().l.mutu.nama;
    if warm != 0 {
        let known = known.as_deref().and_then(|k| k.strip_prefix(kunci)?.trim().parse::<f64>().ok());
        me.borrow_mut().hard = known.filter(|s| run().survey.contains(s));
    }
    // then time each place with nothing in the way: the slowest one decides how many pictures a second to promise
    let mut cost = survey(&me).await;
    me.borrow_mut().cost = cost;
    let macet = me.borrow().macet || jaga::bisu();
    if macet {
        // WebGPU that never says it is done has nothing more to show. WebGL goes on, the browser sets its pace
        if jaga::bisu() && me.borrow().l.kartu.gl.is_none() && jaga::pindah(&tanya) {
            return Ok(());
        }
        aman(&mut me.borrow_mut(), &muat);
    }
    if warm != 0
        && !macet
        && let (Some(s), Some(h)) = (store(), me.borrow().hard)
    {
        let _ = s.set_item(BERAT_KEY, &format!("{kunci} {h}"));
    }
    // two ways to spend the graphics card, Q changes between them. smooth: drawn smaller where that is what 60 a second takes, the steadying pass fills in the rest. sharp, how the page starts: full size at an even 30, and at 40 on a 120 Hz screen once a whole ride has shown that there is room
    if !macet {
        me.borrow_mut().ways = [Cara { scale, cost, out }; 2];
    }
    if warm != 0 && !macet && !tanya.on("scale") {
        let full = cost;
        // the smooth one is only worked out, not timed: timing it as well made up half of the loading time
        let guess = |ms: f64| {
            let k = size_for(ms, full, 0.6);
            Cara { scale: k, cost: full * (0.39 + 0.61 * k * k), out: 0.0 }
        };
        let mut smooth = guess(14.0);
        if smooth.cost > 15.2 {
            smooth = guess(if me.borrow().period < 0.0105 { 21.0 } else { 27.0 });
        }
        smooth.out = min(out, 3.7e6);
        me.borrow_mut().ways[SMOOTH] = smooth;
        // Keep a native-sized TAA history through 1440p, even when shading fewer pixels.
        if full > 27.5 {
            let [w, h] = Main::jendela();
            let pixels = w * h * sq(nz(window().device_pixel_ratio(), 1.0));
            for o in [4.5e6, me.borrow().l.mutu.luas] {
                if cost > 27.5 && min(me.borrow().out, pixels) > o {
                    {
                        let mut m = me.borrow_mut();
                        m.out = o;
                        m.fit();
                    }
                    cost = survey(&me).await;
                }
            }
            let out = me.borrow().out;
            let mut sharp = Cara { scale: me.borrow().scale, cost, out };
            if cost > 27.5 {
                sharp = shrink(&me, 28.0, low[0], full).await;
                if sharp.cost > 33.0 {
                    sharp = shrink(&me, 28.0, low[1], full).await;
                }
                sharp.out = out;
            }
            me.borrow_mut().ways[SHARP] = sharp;
        }
        let m = &mut *me.borrow_mut();
        let w = m.ways[m.way];
        (m.scale, m.cost, m.out) = (w.scale, w.cost, w.out);
        m.fit();
    }
    me.borrow_mut().follow();
    listen(&me);
    {
        let m = &mut *me.borrow_mut();
        // the road is kept too, with the number its cars come from
        m.road = m.top.some("r").map_or(if m.top.some("t").is_some() { 2 } else { 1 }, |r| r as usize);
        if !tanya.has("slow") {
            m.salt = m.top.get("s").unwrap_or_else(|| {
                let s = (random() * 1e5).floor();
                m.top.put("s", s);
                s
            });
        }
        if m.top.some("t").is_some() {
            m.downs = 1;
        }
        // Migrate the slower targets without resetting scores or road progress.
        let same = m.top.get("r") == Some(m.road as f64) && m.top.some("g").is_some();
        if !same || m.top.get("g").is_some_and(|g| g > run().supri.slowest) {
            m.meet();
        }
        // where the page has a place of its own to save files to
        let claude = global("claude");
        if claude.is_truthy()
            && !web::get(&claude, "use").is_undefined()
            && let Ok(p) = web::call(&claude, "use", &["downloads".into()])
            && p.is_truthy()
            && !web::get(&p, "then").is_undefined()
        {
            let dl = m.dl.clone();
            spawn_local(async move {
                if let Ok(d) = tunggu(p).await {
                    *dl.borrow_mut() = d;
                }
            });
        }
        m.g.start(0.0);
        m.l.cut();
        if m.live {
            m.open();
        }
    }
    hook(&me);
    muat.sabar.set(jaga::PERTAMA);
    let first = jaga::dalam(&mut Box::pin(gambar_berikut()), 1000.0).await.unwrap_or_else(kini);
    {
        let mut m = me.borrow_mut();
        m.l.sembunyi(false);
        m.macet = false;
        m.last = first;
        m.last_draw = first;
    }
    let turn: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::default();
    let again = turn.clone();
    let next = move || {
        if let Some(f) = &*again.borrow() {
            let _ = window().request_animation_frame(f.as_ref().unchecked_ref());
        }
    };
    let go = next.clone();
    *turn.borrow_mut() = Some(Closure::new(move |now: f64| {
        next();
        Main::tick(&me, now);
    }));
    go();
    Ok(())
}
/// How far from the left edge of the page a finger is, 0 to 1.
fn across(e: &PointerEvent) -> f64 {
    e.client_x() as f64 / window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1.0)
}
/// Whether a button was pressed with a finger. Then the car drives by itself (input).
fn jari(e: &JsValue) -> bool {
    match web::get(e, "pointerType").as_string().as_deref() {
        Some("touch" | "pen") => true,
        Some("mouse") => false,
        _ => window().match_media("(pointer: coarse)").ok().flatten().is_some_and(|q| q.matches()),
    }
}
/// Keys, gamepad, touch, buttons.
fn listen(me: &M) {
    let on = |to: &EventTarget, what: &str, f: fn(&M, JsValue)| {
        let me = me.clone();
        dengar(to, what, move |e: JsValue| f(&me, e));
    };
    let w = window();
    on(&w, "keydown", |me, e| Main::key(me, e.unchecked_ref()));
    on(&w, "keyup", |me, e| {
        if let Some(k) = key_of(&e.unchecked_ref::<KeyboardEvent>().code()) {
            me.borrow_mut().down.remove(k);
        }
    });
    on(&w, "blur", |me, _| me.borrow_mut().down.clear());
    on(&document(), "visibilitychange", |me, _| me.borrow().snd.leave(document().hidden()));
    let cv = me.borrow().l.cv.clone();
    on(&cv, "pointerdown", |me, e| {
        let e: &PointerEvent = e.unchecked_ref();
        let m = &mut *me.borrow_mut();
        if m.paused {
            m.hold(false);
        }
        if e.pointer_type() == "mouse" {
            m.snd.wake();
            return;
        }
        m.fingers = true;
        let x = across(e);
        match m.pts.iter_mut().find(|p| p.0 == e.pointer_id()) {
            Some(p) => p.1 = x,
            None => m.pts.push((e.pointer_id(), x)),
        }
        m.touch();
        m.take(false, "s");
    });
    // a thumb that slides from left to right steers the other way without being lifted
    on(&cv, "pointermove", |me, e| {
        let e: &PointerEvent = e.unchecked_ref();
        let m = &mut *me.borrow_mut();
        let id = e.pointer_id();
        if let Some(p) = m.pts.iter_mut().find(|p| p.0 == id) {
            // but never from steering to the pedals
            let x = across(e);
            p.1 = if p.1 < 0.5 { min(x, 0.49) } else { max(x, 0.5) };
            m.touch();
        }
    });
    for n in ["pointerup", "pointercancel"] {
        on(&w, n, |me, e| {
            let id = e.unchecked_ref::<PointerEvent>().pointer_id();
            let m = &mut *me.borrow_mut();
            m.pts.retain(|p| p.0 != id);
            m.touch();
        });
    }
    on(&el("tutup"), "click", |me, _| me.borrow().e.klip.set_hidden(true));
    on(&el("gas"), "click", |me, e| {
        let m = &mut *me.borrow_mut();
        m.fingers |= jari(&e);
        m.berangkat();
    });
    on(&el("lagi"), "click", |me, _| {
        let m = &mut *me.borrow_mut();
        if m.ended > 0.0 {
            m.restart();
        }
    });
    on(&el("lanjut"), "click", |me, _| me.borrow_mut().hold(false));
    on(&el("ulang"), "click", |me, _| {
        let m = &mut *me.borrow_mut();
        m.hold(false);
        m.restart();
    });
}

// ---------- window.RIDE: what a test can see and set
/// A ride as a page sees it, at this moment.
pub fn potret(g: &Ride) -> Object {
    let f =
        g.fall.as_ref().map(|f| js!(apa: f.apa, pukul: f.pukul, s: f.s, u: f.u, still: f.still, off: f.off, by: f.by.is_some(), rock: f.rock.is_some(), blown: f.sim.is_some()));
    let m = g.mate.as_ref().map(|m| js!(gap: g.mate_gap(), s: m.r.s, u: m.r.u, v: m.r.v, psi: m.r.psi, slideW: m.r.slide_w, crash: m.r.crash));
    let cars = larik(
        g.traffic.list.iter().map(|q| js!(id: q.id, s: q.s, u: q.u, v: q.v, dir: q.dir, parked: q.parked, stop: q.stop, jenis: q.jenis as u32)),
    );
    let o = js!(
        s: g.s, u: g.u, v: g.v, vu: g.vu, lean: g.lean, slideW: g.slide_w, slip: g.slip, psi: g.psi, gas: g.gas, rpm: g.b.rpm, gigi: g.b.gigi, steer: g.b.delta, grit: g.grit, penyok: g.penyok.len() as u32, time: g.time, ride: g.ride as u32, salt: g.salt, goal: g.goal,
        score: g.score, slides: g.slides, passes: g.passes, chain: g.chain, close: g.close, top: g.top, crash: g.crash, done: g.done, strain: g.strain(),
        fall: f, mate: m, traffic: js!(list: cars), rocks: g.rocks.list.len() as u32, len: g.path.len,
    );
    o
}
/// A field of an object that is worked out each time it is asked for, and perhaps one that can be set.
pub fn jendela(o: &Object, k: &str, get: impl Fn() -> JsValue + 'static, set: Option<Box<dyn Fn(JsValue)>>) {
    let d = js!(configurable: true, enumerable: true, get: Closure::<dyn Fn() -> JsValue>::new(get).into_js_value());
    if let Some(f) = set {
        web::set(&d, "set", Closure::<dyn Fn(JsValue)>::new(f).into_js_value());
    }
    let _ = js_sys::Reflect::define_property(o, &k.into(), &d);
}
fn hook(me: &M) {
    let o = Object::new();
    let grid = me.clone();
    web::set(
        &o,
        "grid",
        Closure::<dyn Fn(u32, u8, u32)>::new(move |slot: u32, seats: u8, seed: u32| {
            let m = &mut *grid.borrow_mut();
            if !m.siap || slot >= 3 || seats & (1 << slot) == 0 {
                return;
            }
            m.g = Ride::grid(slot as usize, seats, seed);
            m.prediction = Prediction::default();
            m.down.clear();
            m.pts.clear();
            m.mine = true;
            m.fingers |= window().match_media("(pointer: coarse)").ok().flatten().is_some_and(|q| q.matches());
            m.snd.rest(false);
            m.snd.wake();
            m.open();
            m.papan.tulis(&m.g, m.look);
            m.whole = false;
        })
        .into_js_value(),
    );
    let start = me.clone();
    web::set(
        &o,
        "predictStart",
        Closure::<dyn Fn(u8, f64)>::new(move |seats: u8, rtt: f64| {
            let m = &mut *start.borrow_mut();
            if m.g.online {
                m.prediction.start(seats, rtt);
            }
        })
        .into_js_value(),
    );
    let input = me.clone();
    web::set(
        &o,
        "controls",
        Closure::<dyn Fn() -> js_sys::Uint8Array>::new(move || {
            let m = &mut *input.borrow_mut();
            let q = if document().hidden() { Masukan::default() } else { m.input() };
            m.own = q;
            js_sys::Uint8Array::from(&q.packet()[..])
        })
        .into_js_value(),
    );
    let peer = me.clone();
    web::set(
        &o,
        "peerControls",
        Closure::<dyn Fn(u8, js_sys::Uint8Array)>::new(move |slot: u8, data: js_sys::Uint8Array| {
            let m = &mut *peer.borrow_mut();
            if m.g.online && data.length() == 4 && m.g.rivals.iter().any(|r| r.slot == slot as usize) {
                let mut packet = [0; 4];
                data.copy_to(&mut packet);
                m.prediction.peer(slot as usize, packet);
            }
        })
        .into_js_value(),
    );
    let drive = me.clone();
    web::set(
        &o,
        "drive",
        Closure::<dyn Fn(js_sys::Uint8Array, f64)>::new(move |packet: js_sys::Uint8Array, rtt: f64| {
            let m = &mut *drive.borrow_mut();
            if !m.g.online || packet.length() != 13 {
                return;
            }
            let mut frame = [0; 13];
            packet.copy_to(&mut frame);
            let crash = m.g.crash;
            let count = m.g.rivals.len();
            m.g.drive(&frame);
            m.prediction.confirm(frame, rtt);
            if crash > 0.0 && m.g.crash == 0.0 || count != m.g.rivals.len() {
                m.l.cut();
            }
        })
        .into_js_value(),
    );
    let exit = me.clone();
    web::set(
        &o,
        "exitRoom",
        Closure::<dyn Fn()>::new(move || {
            let m = &mut *exit.borrow_mut();
            if !m.g.online {
                return;
            }
            m.live = false;
            m.log.clear();
            m.down.clear();
            m.pts.clear();
            m.touch();
            m.snd.rest(true);
            m.g = Ride::new(m.g.path.clone());
            m.prediction = Prediction::default();
            m.g.pasang(m.l.tepi.clone());
            m.l.cut();
            m.fresh();
            class(&m.e.muat, "lewat", false);
        })
        .into_js_value(),
    );
    let talk = me.clone();
    web::set(
        &o,
        "say",
        Closure::<dyn Fn(u8, String)>::new(move |slot: u8, line: String| {
            let m = talk.borrow();
            if m.live && !m.paused && slot < 3 && (m.g.online || slot == 0) {
                if slot as usize == m.g.slot {
                    m.snd.wake();
                }
                m.snd.say(&line);
            }
        })
        .into_js_value(),
    );
    let wake = me.clone();
    web::set(&o, "wake", Closure::<dyn Fn()>::new(move || wake.borrow().snd.wake()).into_js_value());
    let see = |k: &str, f: fn(&Main) -> JsValue| {
        let me = me.clone();
        jendela(&o, k, move || f(&me.borrow()), None);
    };
    see("g", |m| potret(&m.g).into());
    see("standings", |m| larik(m.g.standings()).into());
    see("snd", |m| js!(mode: m.snd.mode() as u32).into());
    see("log", |m| larik(m.log.iter().map(Catat::js)).into());
    see("rate", |m| m.rate.into());
    see("seen", |m| larik(m.seen.iter().copied()).into());
    see("cost", |m| m.cost.into());
    see("ts", |m| m.ts.into());
    let with = |k: &str, get: fn(&Main) -> JsValue, put: fn(&mut Main, JsValue)| {
        let (a, b) = (me.clone(), me.clone());
        jendela(&o, k, move || get(&a.borrow()), Some(Box::new(move |v| put(&mut b.borrow_mut(), v))));
    };

    with("line", |m| m.line_max.into(), |m, n| m.line_max = nz(n.as_f64().unwrap_or(0.0), 99.0) as i32);
    with(
        "scale",
        |m| m.scale.into(),
        |m, v| {
            m.scale = v.as_f64().unwrap_or(1.0);
            m.fit();
        },
    );
    with("mine", |m| m.mine.into(), |m, v| m.mine = v.is_truthy());
    with("rear", |m| m.rear.into(), |m, v| m.rear = v.is_truthy() && m.live && !m.paused);
    web::set(&o, "stats", web::get(&global("GAME"), "stats"));
    let me2 = me.clone();
    web::set(
        &o,
        "go",
        Closure::<dyn Fn(f64)>::new(move |s: f64| {
            let m = &mut *me2.borrow_mut();
            m.at(s);
            crate::mulai::dari(&mut m.g);
            m.l.cut();
            m.fresh();
            m.whole = false;
        })
        .into_js_value(),
    );
    // where a ride costs what: for each 100 m the usual time of the graphics card and of its six steps (rider, shade maps, scene, steadying, blur, final), in ms. n: which ride, the last one if left out
    let me2 = me.clone();
    web::set(
        &o,
        "where",
        Closure::<dyn Fn(Option<u32>) -> String>::new(move |n: Option<u32>| {
            let m = me2.borrow();
            let l = n.map(|n| n as usize).or(m.logs.len().checked_sub(1)).and_then(|n| m.logs.get(n)).unwrap_or(&m.log);
            let mid = |mut a: Vec<f64>| {
                a.sort_by(f64::total_cmp);
                a.get(a.len() >> 1).copied().unwrap_or(0.0)
            };
            let mut o: std::collections::BTreeMap<i64, Vec<&Catat>> = Default::default();
            for q in l.iter().filter(|q| q.gpu != 0.0) {
                o.entry((q.s / 100.0).floor() as i64).or_default().push(q);
            }
            let row = |(k, a): (&i64, &Vec<&Catat>)| {
                let six: Vec<String> = (0..a[0].six.len()).map(|i| tetap(mid(a.iter().filter_map(|q| q.six.get(i).copied()).collect()), 1)).collect();
                format!("{} m  {}  =  {}", k * 100, tetap(mid(a.iter().map(|q| q.gpu).collect()), 1), six.join("  "))
            };
            o.iter().map(row).collect::<Vec<_>>().join("\n")
        })
        .into_js_value(),
    );
    let w = js_sys::global().unchecked_into::<Object>();
    web::set(&w, "RIDE", &o);
    let me = me.clone();
    jendela(&w, "RIDES", move || larik(me.borrow().logs.iter().map(|l| larik(l.iter().map(Catat::js)))).into(), None);
}
