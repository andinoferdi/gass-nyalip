//! What the engine asks of the page and of the browser: elements, waiting, files, and workers of its own.
use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, HtmlElement, MessageEvent, ReadableStreamDefaultReader, Response, Window};

pub type Hasil<T> = Result<T, JsValue>;

/// An object for the browser, written down as in its own language. A None leaves its field undefined, as if it were not there.
#[macro_export]
macro_rules! js {
    ($($k:ident : $v:expr),* $(,)?) => { $crate::web::objek(&[$((stringify!($k), wasm_bindgen::JsValue::from($v))),*]) };
}
pub fn objek(l: &[(&str, JsValue)]) -> Object {
    let o = Object::new();
    for (k, v) in l {
        set(&o, k, v);
    }
    o
}
pub fn set(o: &JsValue, k: &str, v: impl Into<JsValue>) {
    let _ = Reflect::set(o, &k.into(), &v.into());
}
pub fn get(o: &JsValue, k: &str) -> JsValue {
    Reflect::get(o, &k.into()).unwrap_or(JsValue::UNDEFINED)
}
/// Calls a method of an object by its name.
pub fn call(o: &JsValue, k: &str, a: &[JsValue]) -> Hasil<JsValue> {
    get(o, k).dyn_into::<Function>()?.apply(o, &a.iter().collect::<Array>())
}
pub fn larik(l: impl IntoIterator<Item = impl Into<JsValue>>) -> Array {
    l.into_iter().map(Into::into).collect()
}
/// An object taken for what the browser's own description of the call says it is.
pub fn sebagai<T: JsCast>(o: Object) -> T {
    o.unchecked_into()
}
pub fn salah(t: &str) -> JsValue {
    js_sys::Error::new(t).into()
}
/// What a failure has to say for itself.
pub fn pesan(e: &JsValue) -> String {
    let m = get(e, "message");
    let e = if m.is_undefined() || m.is_null() { e } else { &m };
    e.as_string().unwrap_or_else(|| js_sys::JsString::from(e.clone()).into())
}

pub fn window() -> Window {
    web_sys::window().unwrap_throw()
}
pub fn document() -> Document {
    window().document().unwrap_throw()
}
pub fn el(id: &str) -> HtmlElement {
    document().get_element_by_id(id).unwrap_throw().unchecked_into()
}
/// Milliseconds since the page was opened.
pub fn kini() -> f64 {
    window().performance().unwrap_throw().now()
}
/// A number the way the page writes it, with so many places behind the point.
pub fn tetap(x: f64, n: u8) -> String {
    js_sys::Number::from(x).to_fixed(n).map_or_else(|_| x.to_string(), Into::into)
}
/// The line on the sheet while things are loading, and whatever goes wrong. What went wrong stays.
pub fn say(t: &str, bad: bool) {
    let d = document();
    let Some(e) = d.get_element_by_id(if bad { "galat" } else { "tahap" }) else { return };
    e.set_text_content(Some(t));
    if bad && let Some(q) = d.get_element_by_id("muat") {
        // whoever is told about it needs to know what it ran on
        e.set_text_content(Some(&format!("{t}\n\n{}", crate::jaga::info())));
        let _ = q.class_list().add_1("rusak");
    }
}
struct Pekerja(web_sys::Worker);
impl Drop for Pekerja {
    fn drop(&mut self) {
        self.0.set_onmessage(None);
        self.0.set_onerror(None);
        self.0.terminate();
    }
}
/// The sheet of the start goes aside.
pub fn minggir() {
    let _ = el("muat").class_list().add_1("lewat");
}
/// Calls f each time something happens there, for as long as the page is open.
pub fn dengar<E: wasm_bindgen::convert::FromWasmAbi + 'static>(to: &web_sys::EventTarget, what: &str, f: impl FnMut(E) + 'static) {
    let f = Closure::<dyn FnMut(E)>::new(f);
    let _ = to.add_event_listener_with_callback(what, f.as_ref().unchecked_ref());
    f.forget();
}

// ---------- what the address asks for: ?step=1&exp=2, or #cam2 where nothing with = gets through
pub struct Tanya(web_sys::UrlSearchParams);
impl Tanya {
    pub fn baca() -> Tanya {
        let l = window().location();
        let (a, b) = (l.search().unwrap_or_default(), l.hash().unwrap_or_default());
        let q = format!("{}&{}", a.get(1..).unwrap_or(""), b.get(1..).unwrap_or(""));
        Tanya(web_sys::UrlSearchParams::new_with_str(&q).unwrap_throw())
    }
    pub fn has(&self, k: &str) -> bool {
        self.0.has(k)
    }
    pub fn get(&self, k: &str) -> Option<String> {
        self.0.get(k)
    }
    /// Asked for with anything at all behind it.
    pub fn on(&self, k: &str) -> bool {
        self.get(k).is_some_and(|v| !v.is_empty())
    }
    pub fn is(&self, k: &str, v: &str) -> bool {
        self.get(k).as_deref() == Some(v)
    }
    fn angka(v: &str) -> f64 {
        let v = v.trim();
        if v.is_empty() { 0.0 } else { v.parse().unwrap_or(f64::NAN) }
    }
    /// The number behind it, or the usual one where nothing stands there.
    pub fn num(&self, k: &str, usual: f64) -> f64 {
        self.get(k).filter(|v| !v.is_empty()).map_or(usual, |v| Self::angka(&v))
    }
    /// The same, but an empty one counts as nought.
    pub fn num0(&self, k: &str, usual: f64) -> f64 {
        self.get(k).map_or(usual, |v| Self::angka(&v))
    }
}

// ---------- waiting
pub async fn tunggu(p: impl JsCast) -> Hasil<JsValue> {
    let p: js_sys::Promise = p.unchecked_into();
    wasm_bindgen_futures::JsFuture::from(p).await
}
/// Lets so many milliseconds pass.
pub async fn jeda(ms: i32) {
    let p = Promise::new(&mut |ok, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&ok, ms);
    });
    let _ = tunggu(p).await;
}
/// The time of the next picture.
pub async fn gambar_berikut() -> f64 {
    let p = Promise::new(&mut |ok, _| {
        let _ = window().request_animation_frame(&ok);
    });
    tunggu(p).await.ok().and_then(|t| t.as_f64()).unwrap_or_else(kini)
}
pub type Kerja<T> = Pin<Box<dyn Future<Output = T>>>;
/// Several things under way at the same time, until all of them are there or the first one fails.
pub struct Semua<T> {
    l: Vec<Result<T, Kerja<Hasil<T>>>>,
}
pub fn semua<T: Unpin>(l: impl IntoIterator<Item = Kerja<Hasil<T>>>) -> Semua<T> {
    Semua { l: l.into_iter().map(Err).collect() }
}
impl<T: Unpin> Future for Semua<T> {
    type Output = Hasil<Vec<T>>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        let mut all = true;
        for q in &mut self.l {
            if let Err(f) = q {
                match f.as_mut().poll(cx) {
                    Poll::Ready(Ok(v)) => *q = Ok(v),
                    Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
                    Poll::Pending => all = false,
                }
            }
        }
        if !all {
            return Poll::Pending;
        }
        Poll::Ready(Ok(std::mem::take(&mut self.l).into_iter().filter_map(Result::ok).collect()))
    }
}
/// One thing that is handed over later, once, from a callback to whoever waits for it.
pub struct Titipan<T>(Rc<(RefCell<Option<T>>, RefCell<Option<Waker>>)>);
impl<T> Clone for Titipan<T> {
    fn clone(&self) -> Self {
        Titipan(self.0.clone())
    }
}
impl<T> Default for Titipan<T> {
    fn default() -> Self {
        Titipan(Rc::new((RefCell::new(None), RefCell::new(None))))
    }
}
impl<T> Titipan<T> {
    pub fn beri(&self, v: T) {
        *self.0.0.borrow_mut() = Some(v);
        if let Some(w) = self.0.1.borrow_mut().take() {
            w.wake();
        }
    }
}
impl<T> Future for Titipan<T> {
    type Output = T;
    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<T> {
        match self.0.0.borrow_mut().take() {
            Some(v) => Poll::Ready(v),
            None => {
                *self.0.1.borrow_mut() = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// The same for several who wait: each gets a copy, also those who ask later.
pub struct Bersama<T>(Rc<(RefCell<Option<T>>, RefCell<Vec<Waker>>)>);
impl<T> Clone for Bersama<T> {
    fn clone(&self) -> Self {
        Bersama(self.0.clone())
    }
}
impl<T> Default for Bersama<T> {
    fn default() -> Self {
        Bersama(Rc::new((RefCell::new(None), RefCell::default())))
    }
}
impl<T> Bersama<T> {
    pub fn beri(&self, v: T) {
        *self.0.0.borrow_mut() = Some(v);
        for w in self.0.1.take() {
            w.wake();
        }
    }
}
impl<T: Clone> Future for Bersama<T> {
    type Output = T;
    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<T> {
        match &*self.0.0.borrow() {
            Some(v) => Poll::Ready(v.clone()),
            None => {
                self.0.1.borrow_mut().push(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Only so many at a time: whoever comes later waits until one of them is done.
#[derive(Clone)]
pub struct Giliran(Rc<(Cell<usize>, RefCell<VecDeque<Titipan<()>>>)>);
/// So many files are fetched at once. On a slow line more of them would only starve each other until they count as stuck.
impl Default for Giliran {
    fn default() -> Giliran {
        Giliran::new(10)
    }
}
pub struct Tempat(Giliran);
impl Giliran {
    pub fn new(n: usize) -> Giliran {
        Giliran(Rc::new((Cell::new(n), RefCell::default())))
    }
    pub async fn masuk(&self) -> Tempat {
        match self.0.0.get() {
            0 => {
                let q = Titipan::default();
                self.0.1.borrow_mut().push_back(q.clone());
                // the place is handed on, never put back in between
                q.await;
            }
            n => self.0.0.set(n - 1),
        }
        Tempat(self.clone())
    }
}
impl Drop for Tempat {
    fn drop(&mut self) {
        let next = self.0.0.1.borrow_mut().pop_front();
        match next {
            Some(q) => q.beri(()),
            None => self.0.0.0.set(self.0.0.0.get() + 1),
        }
    }
}
/// Empties the memory under some bytes now. Left alone it stays until the browser tidies up, which can be half a minute later.
pub fn lepas(b: &Uint8Array) {
    let _ = call(&b.buffer(), "transfer", &[0.into()]);
}

/// Pieces that belong together as one. Each is emptied as soon as it has been copied.
fn satukan(l: Vec<Uint8Array>) -> Uint8Array {
    if let [one] = &l[..] {
        return one.clone();
    }
    let o = Uint8Array::new_with_length(l.iter().map(|p| p.length()).sum());
    let mut at = 0;
    for p in l {
        o.set(&p, at);
        at += p.length();
        lepas(&p);
    }
    o
}

// ---------- everything the page needs, with a percentage on screen. a file that stops arriving is asked for again, and only the third failure is an error
const FILES: f64 = 32.85e6;
/// How far the bar on the sheet has come when the world is built, when it lies on the card, and when all is ready to draw. The rest is the warm-up, which takes longest on a slow card.
pub const DIBANGUN: f64 = 0.35;
pub const DITATA: f64 = 0.4;
pub const DISIAPKAN: f64 = 0.5;
thread_local!(static VERSI: RefCell<String> = const { RefCell::new(String::new()) });
/// Which edition of the files belongs to this engine. With it in the address the browser may keep them without asking again.
pub fn edisi(v: &str) {
    VERSI.with(|q| *q.borrow_mut() = if v.is_empty() { String::new() } else { format!("?v={v}") });
}
/// Where a file of the game lies.
pub fn alamat(n: &str) -> String {
    let root = if n.starts_with("soundboard/") { "/" } else { "/drive/" };
    VERSI.with(|q| format!("{root}{n}{}", q.borrow()))
}
pub struct Muat {
    antre: Giliran,
    come: Cell<f64>,
    made: [Cell<f64>; 7],
    /// How much of all of it is done, 0 to 1, and how much one step of the warm-up adds.
    bagian: Cell<f64>,
    pub tiap: Cell<f64>,
    /// So many seconds the bar may stand still before that counts as stuck (jaga.rs).
    pub sabar: Cell<f64>,
    /// What was begun when, in seconds.
    pub log: RefCell<Vec<(String, f64)>>,
}
impl Default for Muat {
    fn default() -> Muat {
        // while the files come and the world is built, downloads and workers have limits of their own
        Muat {
            antre: Giliran::default(),
            come: Cell::default(),
            made: Default::default(),
            bagian: Cell::default(),
            tiap: Cell::default(),
            sabar: Cell::new(f64::INFINITY),
            log: RefCell::default(),
        }
    }
}
/// Gives up a download when nothing has come for twenty seconds, and at once when nobody waits for it any more.
struct Batas {
    ac: web_sys::AbortController,
    stop: Closure<dyn FnMut()>,
    clock: Cell<i32>,
}
impl Batas {
    fn new() -> Hasil<Batas> {
        let ac = web_sys::AbortController::new()?;
        let q = ac.clone();
        Ok(Batas { ac, stop: Closure::new(move || q.abort()), clock: Cell::new(0) })
    }
    /// Something came: twenty seconds more.
    fn lagi(&self) {
        window().clear_timeout_with_handle(self.clock.get());
        let f = self.stop.as_ref().unchecked_ref();
        self.clock.set(window().set_timeout_with_callback_and_timeout_and_arguments_0(f, 20_000).unwrap_or(0));
    }
}
impl Drop for Batas {
    fn drop(&mut self) {
        window().clear_timeout_with_handle(self.clock.get());
        // does nothing to a download that is through
        self.ac.abort();
    }
}
impl Muat {
    pub fn progress(&self, n: f64) {
        self.come.set(self.come.get() + n);
        let m = |i: usize| self.made[i].get();
        let all = 0.45 * f64::min(1.0, self.come.get() / FILES) + 0.27 * m(0) + 0.12 * m(1) + 0.16 * ((m(2) + m(3) + m(4) + m(5) + m(6)) / 5.0);
        self.sampai(DIBANGUN * all);
    }
    /// How far the bar has come, 0 to 1.
    pub fn sejauh(&self) -> f64 {
        self.bagian.get()
    }
    /// Moves the bar on the sheet. It never goes back.
    pub fn sampai(&self, x: f64) {
        if x <= self.bagian.get() {
            return;
        }
        self.bagian.set(x);
        let d = document();
        if let (Some(m), Some(p)) = (d.get_element_by_id("muat"), d.get_element_by_id("persen")) {
            let _ = m.unchecked_into::<HtmlElement>().style().set_property("--p", &tetap(x, 3));
            p.set_text_content(Some(&format!("{}%", (100.0 * x).floor())));
        }
    }
    /// One more step of the warm-up. How many it takes shows on the way, so the last ones get smaller and smaller.
    pub fn langkah(&self) {
        let x = self.bagian.get();
        self.sampai(f64::min(x + self.tiap.get(), x + (0.99 - x) * 0.2));
    }
    pub fn mark(&self, t: &str) {
        let s = kini() / 1e3;
        self.log.borrow_mut().push((t.into(), s));
        if let Ok(l) = get(&js_sys::global(), "LOAD").dyn_into::<Array>() {
            l.push(&larik([JsValue::from(t), s.into()]));
        }
    }
    pub fn phase(&self, t: &str, x: f64) {
        say(t, false);
        self.sampai(x);
        self.mark(t);
    }
    async fn once(&self, n: &str, again: bool, got: &Cell<f64>) -> Hasil<Vec<Uint8Array>> {
        let batas = Batas::new()?;
        let go = async {
            batas.lagi();
            let o = js!(signal: batas.ac.signal(), cache: if again { "reload" } else { "default" });
            let r: Response = tunggu(window().fetch_with_str_and_init(&alamat(n), &sebagai(o))).await?.unchecked_into();
            if !r.ok() {
                return Err(salah(&format!("answer {}", r.status())));
            }
            let mut parts: Vec<Uint8Array> = vec![];
            let body = r.body().ok_or_else(|| salah("no body"))?;
            let r: ReadableStreamDefaultReader = body.get_reader().unchecked_into();
            loop {
                let q = tunggu(r.read()).await?;
                if get(&q, "done").is_truthy() {
                    break;
                }
                batas.lagi();
                let v: Uint8Array = get(&q, "value").unchecked_into();
                let n = v.length() as f64;
                got.set(got.get() + n);
                parts.push(v);
                self.progress(n);
            }
            Ok(parts)
        };
        go.await
    }
    pub async fn bytes(&self, n: &str) -> Hasil<Uint8Array> {
        Ok(satukan(self.parts(n, None).await?))
    }
    /// A truncated MP3 can still decode successfully. Retry before handing it to the decoder.
    pub async fn exact_bytes(&self, n: &str, length: usize) -> Hasil<Uint8Array> {
        Ok(satukan(self.parts(n, Some(length)).await?))
    }
    /// A file as it arrived, in pieces.
    async fn parts(&self, n: &str, length: Option<usize>) -> Hasil<Vec<Uint8Array>> {
        let _giliran = self.antre.masuk().await;
        let mut t = 1;
        loop {
            let got = Cell::new(0.0);
            let e = match self.once(n, t > 1, &got).await {
                Ok(o) if length.is_none_or(|size| size as f64 == got.get()) => return Ok(o),
                Ok(_) => salah("unexpected file size"),
                Err(e) => e,
            };
            self.progress(-got.get());
            web_sys::console::warn_4(&n.into(), &"try".into(), &t.into(), &e);
            if t > 2 {
                return Err(salah(&format!("\"{n}\" gagal dimuat setelah tiga percobaan. Periksa koneksi lalu muat ulang halaman.")));
            }
            jeda(700 * t).await;
            t += 1;
        }
    }
    pub async fn blob(&self, n: &str) -> Hasil<JsValue> {
        let b = self.parts(n, None).await?;
        let t = if n.ends_with("png") {
            "image/png"
        } else if n.ends_with("webp") {
            "image/webp"
        } else {
            "image/jpeg"
        };
        let o = web_sys::Blob::new_with_u8_array_sequence_and_options(&larik(b.iter().cloned()), &sebagai(js!(type: t)))?.into();
        b.iter().for_each(lepas);
        Ok(o)
    }
    /// The world and the two cars are worked out here, from code alone, each in a worker of its own (pekerja.rs). spawn: how the page starts one. steps: how often it says something on the way. What it made: the tables, then the stores.
    pub async fn make(&self, i: usize, spawn: &Function, job: &str, steps: f64, sky: Option<&Uint8Array>, part: usize) -> Hasil<Vec<Uint8Array>> {
        // it also goes when nobody waits for it any more, because something else failed
        let w = Pekerja(spawn.call0(&JsValue::NULL)?.dyn_into()?);
        let w = &w.0;
        let mail = Titipan::<Option<Hasil<Vec<Uint8Array>>>>::default();
        let took = Rc::new(Cell::new(0.0));
        let hear = {
            let (mail, took) = (mail.clone(), took.clone());
            Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
                let q = e.data();
                mail.beri(if !get(&q, "say").is_undefined() {
                    None
                } else if get(&q, "bad").is_truthy() {
                    Some(Err(salah(&pesan(&get(&q, "bad")))))
                } else {
                    took.set(get(&q, "took").as_f64().unwrap_or(0.0) / 1048576.0);
                    Some(Ok(get(&q, "hasil")
                        .unchecked_into::<Array>()
                        .iter()
                        .map(|q| satukan(q.unchecked_into::<Array>().iter().map(JsCast::unchecked_into).collect()))
                        .collect()))
                });
            })
        };
        let fail = {
            let mail = mail.clone();
            Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
                let m = get(&e, "message").as_string().filter(|m| !m.is_empty());
                mail.beri(Some(Err(salah(&m.unwrap_or("Proses pembuatan dunia gagal dimulai.".into())))));
            })
        };
        w.set_onmessage(Some(hear.as_ref().unchecked_ref()));
        w.set_onerror(Some(fail.as_ref().unchecked_ref()));
        w.post_message(&js!(module: wasm_bindgen::module(), job: job, sky: sky, part: part as u32))?;
        let mut n = 0.0;
        let o = loop {
            match mail.clone().await {
                Some(o) => break o,
                None => {
                    n += 1.0;
                    self.made[i].set(f64::min(0.95, n / steps));
                    self.progress(0.0);
                }
            }
        };
        self.mark(&format!("{job} {part}: {} MB", took.get()));
        self.made[i].set(1.0);
        self.progress(0.0);
        o
    }
}
