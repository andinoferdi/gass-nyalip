//! Driver reactions and vehicle and environmental sounds from public/drive.
//! See public/drive/credits.json for sources. Here they are only fetched and decoded.
use crate::web::{Hasil, Kerja, salah, semua, tunggu, window};
use std::collections::HashMap;
use wasm_bindgen::JsCast;
use web_sys::{AudioBuffer, OfflineAudioContext, Response};

const RATE: f32 = 48000.0;
/// What a loop has more at both ends, seconds. A decoder may shift a sound by a few hundredths, and the loop is still whole.
const TEPI: f64 = 0.1;
#[derive(Clone, Copy)]
pub enum Cara {
    /// Played round and round, that many samples long.
    Putar(u32),
    Sekali,
}
use Cara::*;
#[rustfmt::skip]
pub const BERKAS: [(&str, Cara); 65] = [
    // Seven shared reactions and the player's independent horn.
    ("minggir", Sekali), ("ngakak", Sekali), ("gak-respect", Sekali),
    ("nyocot", Sekali), ("pujian", Sekali), ("takutnye", Sekali),
    ("hihuu", Sekali), ("klakson", Sekali),
    // the engine: idling, let go, pulling, and pulling through Supri's exhaust (mesin.rs)
    ("diam", Putar(188856)), ("lepas_0", Putar(118580)), ("lepas_1", Putar(120192)), ("lepas_2", Putar(120770)), ("lepas_3", Putar(120648)),
    ("gas_0", Putar(143310)), ("gas_1", Putar(145044)), ("gas_2", Putar(144848)), ("gas_3", Putar(143990)), ("gas_4", Putar(144045)), ("gas_5", Putar(144000)),
    ("supri_0", Putar(143310)), ("supri_1", Putar(145044)), ("supri_2", Putar(144848)), ("supri_3", Putar(143990)), ("supri_4", Putar(144045)), ("supri_5", Putar(144000)),
    ("oper_a", Sekali), ("oper_b", Sekali),
    // tyres on asphalt, the drumming of the body, gravel, tyres that sing and tyres that rub
    ("aspal", Putar(288000)), ("gemuruh", Putar(287999)), ("kerikil", Putar(331200)),
    ("decit_a", Putar(82579)), ("decit_b", Putar(69222)), ("gesek", Putar(144000)),
    ("angin", Putar(384000)), ("laut", Putar(921600)), ("tonggeret", Putar(691200)),
    // a wreck that slides over asphalt and over earth
    ("seret_aspal", Putar(153600)), ("seret_tanah", Putar(168000)),
    // the others: a motorbike, a truck
    ("motor", Putar(96000)), ("diesel", Putar(96000)),
    ("tabrak_a", Sekali), ("tabrak_b", Sekali), ("tabrak_c", Sekali), ("pelat_a", Sekali), ("pelat_b", Sekali), ("pelat_c", Sekali),
    ("kaca_a", Sekali), ("kaca_b", Sekali), ("gedebuk_a", Sekali), ("gedebuk_b", Sekali), ("mati", Sekali), ("decit_jauh", Sekali),
    ("sambungan_a", Sekali), ("sambungan_b", Sekali), ("batu_a", Sekali), ("batu_b", Sekali), ("batu_c", Sekali), ("batu_d", Sekali),
    ("kerucut_a", Sekali), ("kerucut_b", Sekali), ("sayap", Sekali),
    ("klakson_mobil", Sekali), ("klakson_motor", Sekali), ("klakson_truk", Sekali), ("telolet", Sekali),
];
/// One file, ready to play.
pub struct Rekaman {
    pub b: AudioBuffer,
    /// Seconds: where the loop begins and ends, or the whole of it.
    pub dari: f64,
    pub sampai: f64,
}
pub type Kaset = HashMap<&'static str, Rekaman>;
/// Everything there is, fetched and decoded before the first key, so that nothing arrives late. Makes no sound. What does not load stays silent.
pub async fn semua_rekaman() -> Kaset {
    let l = BERKAS.map(|(k, cara)| Box::pin(async move { Ok(muat(k, cara).await.ok().map(|r| (k, r))) }) as Kerja<_>);
    semua(l).await.unwrap_or_default().into_iter().flatten().collect()
}
async fn muat(k: &str, cara: Cara) -> Hasil<Rekaman> {
    let r: Response = tunggu(window().fetch_with_str(&crate::web::alamat(&format!("{k}.mp3")))).await?.unchecked_into();
    if !r.ok() {
        return Err(salah(&format!("{k}.mp3 {}", r.status())));
    }
    let c = OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(2, 1, RATE)?;
    let d: js_sys::ArrayBuffer = tunggu(r.array_buffer()?).await?.unchecked_into();
    let b: AudioBuffer = tunggu(c.decode_audio_data(&d)?).await?.unchecked_into();
    let (dari, sampai) = match cara {
        Putar(n) => (TEPI, TEPI + n as f64 / RATE as f64),
        Sekali => (0.0, b.duration()),
    };
    Ok(Rekaman { b, dari, sampai })
}
