//! Builds the world or the car away from the page, so the loading line keeps moving. Runs in a worker of its own (src/engine/worker.ts starts it).
use crate::build::{model, raise};
use crate::bungkus::bungkus;
use crate::js;
use crate::web::{Hasil, larik};
use js_sys::{Array, Function, Uint8Array};
use wasm_bindgen::prelude::*;
use web_sys::DedicatedWorkerGlobalScope;

/// Does one job and hands back what came of it: the tables first, then each store as it lies. simpan: gets to see it before it leaves, to keep it for the next time.
#[wasm_bindgen]
pub fn kerja(job: &str, sky: Option<Vec<u8>>, part: usize, simpan: Option<Function>) -> Hasil<()> {
    crate::mulai::lapor();
    let me: DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
    let say = |t: &str| {
        let _ = me.post_message(&js!(say: t));
    };
    let sky = sky.unwrap_or_default();
    // each thing comes in one piece or in several that belong together
    let satu = |b: &[u8]| vec![Uint8Array::from(b)];
    let o: Vec<Vec<Uint8Array>> = match job {
        "world" => {
            let h = raise::raise(&sky, say);
            vec![satu(&bungkus(&(h.W, h.P))), h.WB, h.PB]
        }
        "mirrors" => {
            let (ns, d) = raise::mirrors(&sky);
            vec![satu(&bungkus(&ns)), vec![bungkus_u32(&d)]]
        }
        _ => {
            let (mesh, b) = model::models(part, say);
            vec![satu(&bungkus(&mesh)), satu(&b)]
        }
    };
    let give = o.iter().flatten().map(|b| JsValue::from(b.buffer())).collect::<Array>();
    // how much memory it took, for the log
    let took = Uint8Array::new(&wasm_bindgen::memory().unchecked_into::<js_sys::WebAssembly::Memory>().buffer()).length();
    let hasil = larik(o.into_iter().map(larik));
    if let Some(f) = simpan {
        f.call1(&JsValue::NULL, &hasil)?;
    }
    me.post_message_with_transfer(&js!(hasil: hasil, took: took), &give)
}
/// The shaders by name as the page would write them, for whoever translates them beforehand (scripts/shader.mjs).
#[wasm_bindgen]
pub fn shader(hemat: bool) -> Hasil<js_sys::Object> {
    let o = js_sys::Object::new();
    for (l, c) in crate::layar::naskah(&raise::karang(), hemat)? {
        crate::web::set(&o, l, c);
    }
    crate::web::set(&o, "astc", include_str!("shader/kemas_astc.wgsl"));
    Ok(o)
}
fn bungkus_u32(d: &[u32]) -> Uint8Array {
    Uint8Array::new(&js_sys::Uint32Array::from(d).buffer())
}
