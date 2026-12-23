//! Films the canvas and the sound straight into an MP4, using the computer's own video encoder. The recorder built into the browser starves the first second of a clip:
//! here the encoder is already running when the ride opens, and the frames before that are thrown away.
pub mod mp4;

use crate::js;
use crate::math::*;
use crate::web::*;
use js_sys::{Array, Function, Object, Reflect, Uint8Array};
use mp4::{Bunyi, Cuplik, Gambar, Isi};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Blob, HtmlCanvasElement, MediaStream, VideoFrame};

/// What an encoder gave: the pieces, kept on the browser's side, and what a player has to know first.
#[derive(Default)]
struct Pita {
    codec: String,
    desc: Option<Vec<u8>>,
    list: Vec<(Uint8Array, Cuplik)>,
}
impl Pita {
    fn terima(&mut self, c: &JsValue, m: &JsValue, t: f64) {
        self.tahu(m);
        let d = Uint8Array::new_with_length(get(c, "byteLength").as_f64().unwrap_or(0.0) as u32);
        let _ = call(c, "copyTo", &[(&d).into()]);
        let key = get(c, "type").as_string().as_deref() == Some("key");
        self.list.push((d.clone(), Cuplik { len: d.length() as usize, t, key }));
    }
    fn tahu(&mut self, m: &JsValue) {
        let d = get(&get(m, "decoderConfig"), "description");
        if d.is_truthy() {
            self.desc = Some(isi(&d));
        }
    }
}
fn isi(b: &JsValue) -> Vec<u8> {
    if js_sys::ArrayBuffer::is_view(b) {
        let n = |k: &str| get(b, k).as_f64().unwrap_or(0.0) as u32;
        return Uint8Array::new_with_byte_offset_and_length(&get(b, "buffer"), n("byteOffset"), n("byteLength")).to_vec();
    }
    Uint8Array::new(b).to_vec()
}
/// Field of undefined is undefined, too.
fn get(o: &JsValue, k: &str) -> JsValue {
    if o.is_object() || o.is_function() { crate::web::get(o, k) } else { JsValue::UNDEFINED }
}
fn global(k: &str) -> Option<JsValue> {
    Some(get(&js_sys::global(), k)).filter(|v| !v.is_undefined())
}
fn baru(kind: &JsValue, o: Object) -> Hasil<JsValue> {
    Reflect::construct(kind.unchecked_ref::<Function>(), &larik([o]))
}
/// The first of these settings that the encoder can do.
async fn first(kind: &JsValue, l: Vec<Object>) -> Option<Object> {
    for c in l {
        let go = async { tunggu(call(kind, "isConfigSupported", &[(&c).into()])?).await };
        if go.await.is_ok_and(|q| get(&q, "supported").is_truthy()) {
            return Some(c);
        }
    }
    None
}
fn siap(e: &JsValue) -> bool {
    get(e, "state").as_string().as_deref() == Some("configured")
}
struct Suara {
    rate: u32,
    per: u32,
    p: Rc<RefCell<Option<Pita>>>,
    e: JsValue,
    reader: JsValue,
    _kept: [Closure<dyn FnMut(JsValue, JsValue)>; 2],
}
pub struct Klip {
    cv: HtmlCanvasElement,
    w: u32,
    h: u32,
    video: Rc<RefCell<Pita>>,
    ve: JsValue,
    audio: Option<Suara>,
    clock: Cell<f64>,
    /// When the clip begins, by the encoder's clock.
    from: Rc<Cell<f64>>,
    n: Cell<u32>,
    bad: Rc<RefCell<Option<JsValue>>>,
    /// Sound is kept from here on.
    open: Rc<Cell<bool>>,
    key: Cell<bool>,
    _kept: [Closure<dyn FnMut(JsValue, JsValue)>; 2],
}
/// Ready to film, or nothing where the browser can't. grab(dt) right after drawing a frame; roll() makes the next grabbed frame the first of the clip; stop() gives the finished file.
pub async fn clip(cv: &HtmlCanvasElement, w: u32, h: u32, stream: Option<&MediaStream>) -> Hasil<Option<Klip>> {
    let Some(kind) = global("VideoEncoder") else { return Ok(None) };
    let base = |codec: &str| js!(codec: codec, width: w, height: h, bitrate: 48e6, framerate: 30);
    let mut l = vec![];
    for codec in ["avc1.640033", "avc1.64002a", "avc1.640028"] {
        let best = base(codec);
        for (k, v) in [("latencyMode", "quality"), ("bitrateMode", "variable"), ("hardwareAcceleration", "prefer-hardware")] {
            set(&best, k, v);
        }
        set(&best, "avc", js!(format: "avc"));
        let plain = base(codec);
        set(&plain, "avc", js!(format: "avc"));
        l.extend([best, plain]);
    }
    l.push(base("vp09.00.40.08"));
    let Some(vc) = first(&kind, l).await else { return Ok(None) };
    let video = Rc::new(RefCell::new(Pita { codec: get(&vc, "codec").as_string().unwrap_or_default(), ..Pita::default() }));
    let from = Rc::new(Cell::new(f64::INFINITY));
    let bad = Rc::<RefCell<Option<JsValue>>>::default();
    let open = Rc::new(Cell::new(false));
    let output = {
        let (video, from) = (video.clone(), from.clone());
        Closure::<dyn FnMut(JsValue, JsValue)>::new(move |c: JsValue, m: JsValue| {
            let mut v = video.borrow_mut();
            let t = get(&c, "timestamp").as_f64().unwrap_or(0.0) / 1e6;
            if t > from.get() - 1e-4 {
                v.terima(&c, &m, t - from.get());
            } else {
                v.tahu(&m);
            }
        })
    };
    let error = {
        let bad = bad.clone();
        Closure::<dyn FnMut(JsValue, JsValue)>::new(move |e: JsValue, _| *bad.borrow_mut() = Some(e))
    };
    let ve = baru(&kind, js!(output: output.as_ref(), error: error.as_ref()))?;
    call(&ve, "configure", &[vc.into()])?;
    let track = stream.map(|s| s.get_audio_tracks().get(0)).filter(|t| !AsRef::<JsValue>::as_ref(t).is_undefined());
    let audio = match (track, global("AudioEncoder"), global("MediaStreamTrackProcessor")) {
        (Some(track), Some(kind), Some(proc)) => suara(&track, &kind, &proc, &open).await?,
        _ => None,
    };
    Ok(Some(Klip {
        cv: cv.clone(),
        w,
        h,
        video,
        ve,
        audio,
        clock: Cell::new(0.0),
        from,
        n: Cell::new(0),
        bad,
        open,
        key: Cell::new(false),
        _kept: [output, error],
    }))
}
async fn suara(track: &JsValue, kind: &JsValue, proc: &JsValue, open: &Rc<Cell<bool>>) -> Hasil<Option<Suara>> {
    let rate = nz(get(&call(track, "getSettings", &[])?, "sampleRate").as_f64().unwrap_or(0.0), 48000.0);
    let how = |codec: &str| js!(codec: codec, sampleRate: rate, numberOfChannels: 2, bitrate: 192e3);
    let Some(ac) = first(kind, vec![how("mp4a.40.2"), how("opus")]).await else { return Ok(None) };
    let codec = get(&ac, "codec").as_string().unwrap_or_default();
    let per = if codec == "opus" { rate / 50.0 } else { 1024.0 } as u32;
    let p = Rc::new(RefCell::new(Some(Pita { codec, ..Pita::default() })));
    let output = {
        let p = p.clone();
        Closure::<dyn FnMut(JsValue, JsValue)>::new(move |c: JsValue, m: JsValue| {
            if let Some(p) = &mut *p.borrow_mut() {
                p.terima(&c, &m, 0.0);
            }
        })
    };
    let error = {
        let p = p.clone();
        Closure::<dyn FnMut(JsValue, JsValue)>::new(move |_, _| *p.borrow_mut() = None)
    };
    let e = baru(kind, js!(output: output.as_ref(), error: error.as_ref()))?;
    call(&e, "configure", &[ac.into()])?;
    let reader = call(&get(&baru(proc, js!(track: track))?, "readable"), "getReader", &[])?;
    {
        let (p, e, reader, open) = (p.clone(), e.clone(), reader.clone(), open.clone());
        spawn_local(async move {
            let go = async {
                loop {
                    let q = tunggu(call(&reader, "read", &[])?).await?;
                    if get(&q, "done").is_truthy() {
                        return Ok(());
                    }
                    let v = get(&q, "value");
                    if open.get() && p.borrow().is_some() && siap(&e) {
                        call(&e, "encode", &[v.clone()])?;
                    }
                    call(&v, "close", &[])?;
                }
            };
            let _: Hasil<()> = go.await;
        });
    }
    Ok(Some(Suara { rate: rate as u32, per, p, e, reader, _kept: [output, error] }))
}
impl Klip {
    pub fn grab(&self, dt: f64) -> Hasil<()> {
        if self.bad.borrow().is_some() || !siap(&self.ve) {
            return Ok(());
        }
        if self.n.get() > 0 {
            self.clock.set(self.clock.get() + max(1.0, round(dt * 120.0)) / 120.0); // whole screen refreshes, so the clip runs at an even 30 or 60
        }
        let t = self.clock.get();
        let f = VideoFrame::new_with_html_canvas_element_and_video_frame_init(&self.cv, &sebagai(js!(timestamp: round(t * 1e6))))?;
        let key = self.key.replace(false);
        if key {
            self.from.set(t);
            self.open.set(true);
        }
        call(&self.ve, "encode", &[(&f).into(), js!(keyFrame: key || self.n.get() % 60 == 0).into()])?;
        self.n.set(self.n.get() + 1);
        f.close();
        Ok(())
    }
    pub fn roll(&self) {
        self.key.set(true);
    }
    pub fn seconds(&self) -> f64 {
        self.clock.get() - self.from.get()
    }
    pub async fn stop(&self) -> Hasil<Blob> {
        self.open.set(false);
        let flush = async {
            tunggu(call(&self.ve, "flush", &[])?).await?;
            if let Some(a) = self.audio.as_ref().filter(|a| siap(&a.e)) {
                tunggu(call(&a.e, "flush", &[])?).await?;
            }
            Ok(())
        };
        if let Err(e) = flush.await {
            self.bad.borrow_mut().get_or_insert(e);
        }
        if let Some(a) = &self.audio
            && let Ok(p) = call(&a.reader, "cancel", &[])
        {
            spawn_local(async move {
                let _ = tunggu(p).await;
            });
        }
        for e in [Some(&self.ve), self.audio.as_ref().map(|a| &a.e)].into_iter().flatten() {
            if get(e, "state").as_string().as_deref() != Some("closed") {
                call(e, "close", &[])?;
            }
        }
        let v = self.video.borrow();
        if v.list.is_empty() {
            return Err(self.bad.borrow_mut().take().unwrap_or_else(|| salah("nothing was filmed")));
        }
        let cut = |p: &Pita| p.list.iter().map(|q| q.1).collect::<Vec<_>>();
        let list = cut(&v);
        let film = Gambar { codec: &v.codec, w: self.w, h: self.h, desc: v.desc.as_deref().unwrap_or_default(), list: &list };
        let sound = self.audio.as_ref().map(|a| (a, a.p.borrow()));
        let sound = sound.as_ref().and_then(|(a, p)| Some((*a, (**p).as_ref()?))).filter(|(_, p)| p.desc.is_some() || p.codec == "opus");
        let pieces = sound.map(|(_, p)| cut(p)).unwrap_or_default();
        let s = sound.map(|(a, p)| Bunyi {
            codec: &p.codec,
            rate: a.rate,
            channels: 2,
            desc: p.desc.as_deref().unwrap_or_default(),
            list: &pieces,
            per: a.per,
        });
        let parts: Array = mp4::mp4(&film, s.as_ref())
            .into_iter()
            .map(|q| match q {
                Isi::Bytes(b) => Uint8Array::from(&b[..]),
                Isi::Gambar(i) => v.list[i].0.clone(),
                Isi::Bunyi(i) => sound.map(|(_, p)| p.list[i].0.clone()).unwrap_or_default(),
            })
            .collect();
        Blob::new_with_u8_array_sequence_and_options(&parts, &sebagai(js!(type: "video/mp4")))
    }
}
