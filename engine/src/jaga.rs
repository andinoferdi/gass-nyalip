//! Keeps the page from waiting for ever. A browser may never say that the graphics card is done, or never ask for the next picture (Safari and Chrome on a Mac have both been seen to), and then the sheet of the start would stay up without a word. Whatever is waited for here has a limit, and behind it there is another way on: less to draw, WebGL in place of WebGPU, and at last a message that can be passed on.
use crate::web::*;
use std::cell::{Cell, RefCell};
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::rc::Rc;
use std::task::Poll;
use wasm_bindgen_futures::spawn_local;

/// So long the card may take for one lot of pictures, and so much longer until it counts as gone. In milliseconds.
pub const SABAR: f64 = 12e3;
pub const LAGI: f64 = 8e3;
/// Seconds without a step forward: while the renderer is made and tried out, and then until the first pictures are there.
pub const MENATA: f64 = 75.0;
pub const PERTAMA: f64 = 12.0;
const WEBGL_KEY: &str = "gass-nyalip-webgl";
/// Then WebGPU gets another chance: the browser may have been mended meanwhile.
const LUPA: f64 = 7.0 * 86400e3;

thread_local! {
    static BISU: Cell<bool> = const { Cell::new(false) };
    static GAGAL: Cell<bool> = const { Cell::new(false) };
    static KARTU: RefCell<String> = const { RefCell::new(String::new()) };
}
/// Whether the card has stopped answering.
pub fn bisu() -> bool {
    BISU.get()
}
pub fn anggap_bisu(ya: bool) {
    BISU.set(ya);
}
/// The start has given up and said why: nothing is left to watch.
pub fn gagal() {
    GAGAL.set(true);
}
/// The card by name, for whoever is told about a fault.
pub fn kenalkan(kartu: &str) {
    KARTU.set(kartu.into());
}

/// Waits for something, but no longer than so many milliseconds. Time does not count while nobody looks at the page, because the browser holds everything back then, nor while the computer sleeps.
pub async fn dalam<F: Future + Unpin>(f: &mut F, ms: f64) -> Option<F::Output> {
    let mut sisa = ms;
    while sisa > 0.0 {
        let t = kini();
        let mut bunyi = Box::pin(jeda(f64::min(sisa, 500.0) as i32));
        let o = poll_fn(|cx| match Pin::new(&mut *f).poll(cx) {
            Poll::Ready(v) => Poll::Ready(Some(v)),
            Poll::Pending => bunyi.as_mut().poll(cx).map(|_| None),
        })
        .await;
        if o.is_some() {
            return o;
        }
        if !document().hidden() {
            sisa -= (kini() - t).clamp(1.0, 1000.0);
        }
    }
    None
}

/// Whether WebGPU got stuck here not long ago.
pub fn pernah_macet() -> bool {
    let t = simpanan().and_then(|s| s.get_item(WEBGL_KEY).ok()?).and_then(|t| t.parse::<f64>().ok());
    t.is_some_and(|t| (js_sys::Date::now() - t).abs() < LUPA)
}
pub fn lupakan() {
    if let Some(s) = simpanan() {
        let _ = s.remove_item(WEBGL_KEY);
    }
}
fn simpanan() -> Option<web_sys::Storage> {
    window().local_storage().ok()?
}
/// Opens the page once more with WebGL. A canvas cannot change from one to the other. False: the address asks for a way of drawing, and that is what counts.
pub fn pindah(tanya: &Tanya) -> bool {
    if tanya.has("renderer") {
        return false;
    }
    say("Beralih ke mode grafis cadangan", false);
    web_sys::console::warn_1(&format!("WebGPU macet, beralih ke WebGL. {}", info()).into());
    if let Some(s) = simpanan() {
        let _ = s.set_item(WEBGL_KEY, &js_sys::Date::now().to_string());
    }
    let l = window().location();
    if pernah_macet() {
        return l.reload().is_ok();
    }
    // nothing can be kept here, so the address has to say it
    let q = l.search().unwrap_or_default();
    l.set_search(&format!("{q}{}renderer=webgl", if q.is_empty() { "?" } else { "&" })).is_ok()
}

/// What the page is running on and how far it came, in one line.
pub fn info() -> String {
    let d = document();
    let of = |id: &str| d.get_element_by_id(id).and_then(|e| e.text_content()).unwrap_or_default();
    let kartu = KARTU.with_borrow(|k| if k.is_empty() { "kartu grafis belum dikenal".into() } else { k.clone() });
    let agent = window().navigator().user_agent().unwrap_or_default();
    format!("{kartu}; {agent}; {} {}, {} detik", of("persen").trim(), of("tahap").trim(), tetap(kini() / 1e3, 0))
}

/// Watches the bar on the sheet until the button is up. gl: whether it is WebGL that draws, once that is known.
pub fn awasi(muat: Rc<Muat>, tanya: Rc<Tanya>, gl: impl Fn() -> Option<bool> + 'static) {
    spawn_local(async move {
        let (mut dulu, mut diam) = ((0.0, 0.0), 0.0);
        loop {
            jeda(1000).await;
            if GAGAL.get() {
                return;
            }
            let kini = (muat.sejauh(), muat.sabar.get());
            if kini.0 >= 1.0 || rusak() {
                return;
            }
            diam = if kini != dulu || document().hidden() { 0.0 } else { diam + 1.0 };
            dulu = kini;
            if diam < kini.1 {
                continue;
            }
            if gl() == Some(true) || !pindah(&tanya) {
                say("Kartu grafis tidak menjawab. Tutup tab lain lalu muat ulang halaman, atau coba peramban lain.", true);
            }
            return;
        }
    });
}
fn rusak() -> bool {
    document().get_element_by_id("muat").is_some_and(|e| e.class_list().contains("rusak"))
}
