//! Builds the world or the car away from the page, so the loading line keeps moving. Runs in a worker of its own (src/engine/worker.ts starts it).
use crate::build::{hero, model, raise};
use crate::bungkus::bungkus;
use crate::js;
use crate::web::{Hasil, larik};
use js_sys::{Array, Uint8Array};
use wasm_bindgen::prelude::*;
use web_sys::DedicatedWorkerGlobalScope;

/// Does one job and hands back what came of it: the tables first, then each store as it lies.
#[wasm_bindgen]
pub fn kerja(job: &str, sky: Option<Vec<u8>>, part: usize) -> Hasil<()> {
    crate::mulai::lapor();
    let me: DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
    let say = |t: &str| {
        let _ = me.post_message(&js!(say: t));
    };
    let sky = sky.unwrap_or_default();
    let o: Vec<Uint8Array> = match job {
        "world" => {
            let h = raise::raise(&sky, say);
            vec![bungkus(&(h.W, h.P))[..].into(), h.WB[..].into(), h.PB[..].into()]
        }
        "mirrors" => {
            let (ns, d) = raise::mirrors(&sky);
            vec![bungkus(&ns)[..].into(), bungkus_u32(&d)]
        }
        "models" => {
            let (mesh, b) = model::models(part, say);
            vec![bungkus(&mesh)[..].into(), b[..].into()]
        }
        _ => {
            let (h, b) = hero::hero();
            vec![bungkus(&h)[..].into(), b[..].into()]
        }
    };
    let give = o.iter().map(|b| JsValue::from(b.buffer())).collect::<Array>();
    me.post_message_with_transfer(&js!(hasil: larik(o)), &give)
}
fn bungkus_u32(d: &[u32]) -> Uint8Array {
    Uint8Array::new(&js_sys::Uint32Array::from(d).buffer())
}
