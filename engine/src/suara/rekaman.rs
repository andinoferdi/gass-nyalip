//! Driver reactions from public/soundboard and other sounds from public/drive.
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
impl Cara {
    pub fn file(self, id: &str) -> String {
        match self {
            Driver(_) if id != "klakson" => format!("soundboard/{id}.mp3"),
            _ => format!("{id}.mp3"),
        }
    }
}
use Cara::*;
/// File id, playback mode and trim in dB before distance, speed or impact strength.
/// Match variants by ear level (stereo playback), keeping attack and room for
/// overlapping blows. Speech sits around -17 LUFS, with room for Nyocot's bursts.
#[rustfmt::skip]
pub const BERKAS: [(&str, Cara, f64); 65] = [
    // Seven shared reactions and the player's independent horn.
    ("minggir", Driver(144123), -1.4), ("ngakak", Driver(65077), -1.7), ("gak-respect", Driver(78018), 0.0),
    ("nyocot", Driver(139621), 4.2), ("pujian", Driver(209162), 0.0), ("takutnye", Driver(47500), -3.1),
    ("hihuu", Driver(18714), -2.9), ("klakson", Driver(25509), -6.0),
    // the engine: idling, let go, pulling, and pulling through Supri's exhaust (mesin.rs)
    ("diam", Putar(188856), 1.5), ("lepas_0", Putar(118580), -2.0), ("lepas_1", Putar(120192), -2.0), ("lepas_2", Putar(120770), -2.0), ("lepas_3", Putar(120648), -2.0),
    ("gas_0", Putar(143310), 2.5), ("gas_1", Putar(145044), 2.0), ("gas_2", Putar(144848), 2.0), ("gas_3", Putar(143990), 0.0), ("gas_4", Putar(144045), -0.5), ("gas_5", Putar(144000), -1.5),
    ("supri_0", Putar(143310), -0.5), ("supri_1", Putar(145044), -1.0), ("supri_2", Putar(144848), -1.0), ("supri_3", Putar(143990), -1.5), ("supri_4", Putar(144045), -2.0), ("supri_5", Putar(144000), -2.0),
    ("oper_a", Sekali, -2.0), ("oper_b", Sekali, 0.0),
    // tyres on asphalt, the drumming of the body, gravel, tyres that sing and tyres that rub
    ("aspal", Putar(288000), -2.5), ("gemuruh", Putar(287999), -1.5), ("kerikil", Putar(331200), -2.5),
    ("decit_a", Putar(82579), -4.0), ("decit_b", Putar(69222), 0.5), ("gesek", Putar(144000), -2.5),
    ("angin", Putar(384000), -4.0), ("laut", Putar(921600), -4.0), ("tonggeret", Putar(691200), -7.0),
    // a wreck that slides over asphalt and over earth
    ("seret_aspal", Putar(153600), -2.0), ("seret_tanah", Putar(168000), -1.5),
    // the others: a motorbike, a truck
    ("motor", Putar(96000), -1.5), ("diesel", Putar(96000), 3.5),
    ("tabrak_a", Sekali, -1.5), ("tabrak_b", Sekali, -4.5), ("tabrak_c", Sekali, 1.0), ("pelat_a", Sekali, -1.0), ("pelat_b", Sekali, -9.0), ("pelat_c", Sekali, -5.5),
    ("kaca_a", Sekali, -5.0), ("kaca_b", Sekali, -1.5), ("gedebuk_a", Sekali, -3.0), ("gedebuk_b", Sekali, -3.0), ("mati", Sekali, -2.0), ("decit_jauh", Sekali, -1.0),
    ("sambungan_a", Sekali, -2.0), ("sambungan_b", Sekali, -2.0), ("batu_a", Sekali, 0.5), ("batu_b", Sekali, 1.5), ("batu_c", Sekali, 4.0), ("batu_d", Sekali, -1.5),
    ("kerucut_a", Sekali, -1.5), ("kerucut_b", Sekali, -1.5), ("sayap", Sekali, 0.0),
    ("klakson_mobil", Sekali, -3.5), ("klakson_motor", Sekali, -5.5), ("klakson_truk", Sekali, -1.0), ("telolet", Sekali, -5.5),
];
/// One file, ready to play.
pub struct Rekaman {
    pub b: AudioBuffer,
    pub gain: f64,
    /// Seconds: where the loop begins and ends, or the whole of it.
    pub dari: f64,
    pub sampai: f64,
}
pub type Kaset = HashMap<&'static str, Rekaman>;
/// Decode on a shared offline context. A missing file must not silence the other sounds or block the game.
pub async fn semua_rekaman(loader: Rc<Muat>) -> Kaset {
    let Ok(c) = OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(2, 1, RATE) else { return Kaset::default() };
    let l = BERKAS.map(|(k, cara, db)| {
        let (loader, c) = (loader.clone(), c.clone());
        Box::pin(async move {
            let clip = match muat(&loader, &c, k, cara, db).await {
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
async fn muat(loader: &Muat, c: &OfflineAudioContext, k: &str, cara: Cara, db: f64) -> Hasil<Rekaman> {
    let name = cara.file(k);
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
    Ok(Rekaman { b, dari, sampai, gain: crate::math::pow(10.0, db / 20.0) })
}
