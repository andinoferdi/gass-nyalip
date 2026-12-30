//! Driver reactions and vehicle and environmental sounds from public/drive.
//! See public/drive/credits.json for sources. Here they are only fetched and decoded.
use crate::web::{Hasil, Kerja, Muat, salah, semua, tunggu};
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{AudioBuffer, OfflineAudioContext};

const RATE: f32 = 48000.0;
/// What a loop has more at both ends, seconds. A decoder may shift a sound by a few hundredths, and the loop is still whole.
const TEPI: f64 = 0.1;
#[derive(Clone, Copy)]
pub enum Cara {
    /// Played round and round, that many samples long.
    Putar(u32),
    Sekali,
    /// One-shot driver audio, with the expected file size in bytes.
    Driver(usize),
}
use Cara::*;
#[rustfmt::skip]
pub const BERKAS: [(&str, Cara); 65] = [
    // Seven shared reactions and the player's independent horn.
    ("minggir", Driver(122005)), ("ngakak", Driver(58233)), ("gak-respect", Driver(82603)),
    ("nyocot", Driver(145492)), ("pujian", Driver(162453)), ("takutnye", Driver(35509)),
    ("hihuu", Driver(13753)), ("klakson", Driver(25509)),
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
/// Decode on a shared offline context. A missing file must not silence the other sounds or block the game.
pub async fn semua_rekaman(loader: Rc<Muat>) -> Kaset {
    let Ok(c) = OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(2, 1, RATE) else { return Kaset::default() };
    let l = BERKAS.map(|(k, cara)| {
        let (loader, c) = (loader.clone(), c.clone());
        Box::pin(async move {
            let clip = match muat(&loader, &c, k, cara).await {
                Ok(r) => Some((k, r)),
                Err(e) => {
                    web_sys::console::warn_2(&k.into(), &e);
                    None
                }
            };
            Ok(clip)
        }) as Kerja<_>
    });
    semua(l).await.unwrap_or_default().into_iter().flatten().collect()
}
async fn muat(loader: &Muat, c: &OfflineAudioContext, k: &str, cara: Cara) -> Hasil<Rekaman> {
    let name = format!("{k}.mp3");
    let bytes = match cara {
        Driver(size) => loader.exact_bytes(&name, size).await?,
        _ => loader.bytes(&name).await?,
    };
    let mut decode = Box::pin(tunggu(c.decode_audio_data(&bytes.buffer())?));
    let b: AudioBuffer = crate::jaga::dalam(&mut decode, 15_000.0).await.ok_or_else(|| salah("audio decode timeout"))??.unchecked_into();
    let (dari, sampai) = match cara {
        Putar(n) => (TEPI, TEPI + n as f64 / RATE as f64),
        Sekali | Driver(_) => (0.0, b.duration()),
    };
    Ok(Rekaman { b, dari, sampai })
}
