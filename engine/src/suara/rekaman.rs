//! The recordings in public/drive (see public/drive/credits.json), brought to one level.
use super::telinga::{BLOWS, KNOCKS};
use crate::math::*;
use crate::web::{Hasil, Kerja, salah, semua, tunggu, window};
use std::collections::HashMap;
use wasm_bindgen::JsCast;
use web_sys::{AudioBuffer, OfflineAudioContext, Response};

const RATE: f32 = 48000.0;
#[derive(Clone, Copy)]
enum Cara {
    /// Played round and round, the seam faded over x seconds, and the level it is brought to.
    Putar { x: f64, rms: f64 },
    /// Played once, up to this level.
    Sekali(f64),
    /// One blow, which begins at once.
    Pukul,
}
use Cara::*;
/// If one of those marked true does not load, the whole sound is made from filtered noise instead.
const FILES: [(&str, bool, Cara); 17] = [
    ("roll_a", true, Putar { x: 0.6, rms: 0.12 }),
    ("roll_b", true, Putar { x: 0.6, rms: 0.12 }), // tyres on coarse asphalt
    ("wind_a", true, Putar { x: 1.5, rms: 0.12 }),
    ("wind_b", true, Putar { x: 1.5, rms: 0.12 }), // wind over a microphone
    ("slide_a", true, Putar { x: 0.15, rms: 0.14 }),
    ("slide_b", true, Putar { x: 0.15, rms: 0.14 }), // wheels sliding sideways
    ("puck", false, Putar { x: 0.15, rms: 0.1 }),
    ("cloth", false, Putar { x: 0.5, rms: 0.08 }),
    ("sea", false, Putar { x: 2.0, rms: 0.08 }),
    ("pass_a", true, Sekali(0.7)),
    ("pass_b", false, Sekali(0.7)),
    ("pass_c", false, Sekali(0.7)), // one car going by, loudest moment found by itself
    ("horn", false, Sekali(0.6)),
    ("gull_a", false, Sekali(0.6)),
    ("gull_b", false, Sekali(0.6)),
    ("drag_a", false, Putar { x: 0.3, rms: 0.12 }),
    ("drag_b", false, Putar { x: 0.3, rms: 0.12 }),
];
/// The tyres of a car that brakes hard.
const BRAKE: (&str, bool, Cara) = ("brake", false, Putar { x: 0.3, rms: 0.12 });

/// One file, ready to play.
pub struct Rekaman {
    pub b: AudioBuffer,
    /// Where it is loudest, in seconds.
    pub at: f64,
    pub len: f64,
}
pub type Kaset = HashMap<&'static str, Rekaman>;
/// Everything there is, fetched and decoded before the first key, so that nothing arrives late in a clip. Makes no sound.
pub async fn semua_rekaman() -> Hasil<Kaset> {
    let mut l = FILES.to_vec();
    l.push(BRAKE);
    for f in KNOCKS.iter().flat_map(|q| q.1).chain(BLOWS.iter().flat_map(|q| q.2)) {
        if !l.iter().any(|q| q.0 == *f) {
            l.push((f, false, Pukul));
        }
    }
    let l = l.into_iter().map(|(k, need, how)| {
        Box::pin(async move {
            match muat(k, how).await {
                Ok(r) => Ok(Some((k, r))),
                Err(e) if need => Err(e),
                Err(_) => Ok(None),
            }
        }) as Kerja<_>
    });
    Ok(semua(l).await?.into_iter().flatten().collect())
}
/// One file brought to its level, and for a loop with its end faded into its start at equal power.
async fn muat(k: &str, how: Cara) -> Hasil<Rekaman> {
    let r: Response = tunggu(window().fetch_with_str(&format!("/drive/{k}.mp3"))).await?.unchecked_into();
    if !r.ok() {
        return Err(salah(&format!("{k}.mp3 {}", r.status())));
    }
    let c = OfflineAudioContext::new_with_number_of_channels_and_length_and_sample_rate(2, 1, RATE)?;
    let d: js_sys::ArrayBuffer = tunggu(r.array_buffer()?).await?.unchecked_into();
    let b: AudioBuffer = tunggu(c.decode_audio_data(&d)?).await?.unchecked_into();
    let sr = b.sample_rate() as f64;
    let ch: Vec<Vec<f32>> = (0..2).map(|i| b.get_channel_data(u32::min(i, b.number_of_channels() - 1))).collect::<Hasil<_>>()?;
    let mut a = 0;
    let hit = matches!(how, Pukul);
    if hit {
        let s = &ch[0];
        let m = s.iter().fold(0.0, |m, v| max(m, v.abs() as f64));
        while a < s.len() && (s[a].abs() as f64) < m * 0.02 {
            a += 1;
        }
        a = a.saturating_sub(round(0.001 * sr) as usize);
    } // decoders leave a little silence before the first sound, each its own
    let e = b.length() as usize;
    let x = if let Putar { x, .. } = how { usize::min((x * sr).floor() as usize, (e - a) >> 2) } else { 0 };
    let n = e - a - x;
    let out = c.create_buffer(2, n as u32, sr as f32)?;
    let (mut sum, mut top) = (0.0, 0.0);
    let mut q: Vec<Vec<f32>> = ch
        .iter()
        .map(|s| {
            (0..n)
                .map(|i| {
                    let mut v = s[a + i] as f64;
                    if i < x {
                        let t = ((i as f64 / x as f64) * PI) / 2.0;
                        v = v * sin(t) + s[a + n + i] as f64 * cos(t);
                    }
                    sum += v * v;
                    top = max(top, v.abs());
                    v as f32
                })
                .collect()
        })
        .collect();
    let g = match how {
        Putar { rms, .. } => rms / nz(sum / (2.0 * n as f64), 1.0).sqrt(),
        Sekali(peak) => peak / nz(top, 1.0),
        Pukul => 0.8 / nz(top, 1.0),
    };
    let (r0, r1) = if hit { (round(0.001 * sr) as usize, round(0.008 * sr) as usize) } else { (0, 0) };
    for (ch, q) in q.iter_mut().enumerate() {
        for (i, v) in q.iter_mut().enumerate() {
            let a = if i < r0 { i as f64 / r0 as f64 } else { 1.0 };
            let b = if n - 1 - i < r1 { (n - 1 - i) as f64 / r1 as f64 } else { 1.0 };
            *v = (*v as f64 * (g * a * b)) as f32;
        }
        out.copy_to_channel(q, ch as i32)?;
    }
    // where a passing car is loudest: the middle of the loudest 80 ms
    let (mut at, mut best) = (0.0, 0.0);
    if !matches!(how, Putar { .. }) {
        let w = (0.08 * sr).floor() as usize;
        let e = |i: usize| sq(q[0][i] as f64) + sq(q[1][i] as f64);
        let mut p = 0.0;
        for i in 0..n {
            p += e(i);
            if i >= w {
                p -= e(i - w);
            }
            if p > best {
                best = p;
                at = (i as f64 - w as f64 / 2.0) / sr;
            }
        }
    }
    Ok(Rekaman { b: out, at: max(0.0, at), len: n as f64 / sr })
}
