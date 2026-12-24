//! The two people who drive: their shapes, which scripts/orang builds from MakeHuman and packs into public/drive/orang.bin, and how their bones follow the joints (tubuh.rs).
//! They are packed the way they sit with the wheel straight, in the frame of the car. So a bone that has not moved is the car itself.
use crate::chassis::{ID, M4, about, mm, xp};
use crate::math::*;
use crate::mobil::{Potong, Ukuran};
use crate::tubuh::{self, A, B, D, E, HL, K, N, SL, T, TITIK, W};

/// The bones, in the order of scripts/orang/duduk.py. Of two the left one is named.
pub mod tulang {
    pub const PINGGUL: usize = 0;
    pub const DADA: usize = 1;
    pub const KEPALA: usize = 2;
    pub const LENGAN: usize = 3;
    pub const HASTA: usize = 5;
    pub const TANGAN: usize = 7;
    pub const PAHA: usize = 9;
    pub const BETIS: usize = 11;
    pub const KAKI: usize = 13;
    /// The upper eyelids.
    pub const KELOPAK: usize = 15;
    /// What hangs on the car: the end of the belt.
    pub const KURSI: usize = 16;
}
pub const TULANG: usize = 17;
/// What the shader reads of one of them.
pub const FLOATS: usize = TULANG * 2 * 16 + 4;
/// Bytes of one corner.
pub const SUDUT: usize = 28;

/// For each of them the fine and the plain form, and the points he was laid on with the middle of each eye after them.
#[derive(Clone, Debug, Default)]
pub struct Isi {
    pub bentuk: [[Potong; 2]; 2],
    pub titik: [[V3; TITIK + 2]; 2],
}
/// None if this is not such a file.
pub fn kepala(b: &[u8]) -> Option<Isi> {
    let (tanda, rest) = b.split_at_checked(4)?;
    if tanda != b"GNO1" {
        return None;
    }
    let (n, rest) = rest.split_at_checked(64)?;
    let kata = |b: &[u8]| -> Vec<[u8; 4]> { b.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect() };
    let n: Vec<usize> = kata(n).into_iter().map(|c| u32::from_le_bytes(c) as usize).collect();
    let f: Vec<f64> = kata(rest.get(..(TITIK + 2) * 24)?).into_iter().map(|c| f32::from_le_bytes(c) as f64).collect();
    let mut isi = Isi::default();
    for (q, c) in isi.bentuk.iter_mut().flatten().zip(n.chunks_exact(4)) {
        *q = Potong { off: c[0], n: c[1], ioff: c[2], ni: c[3] };
        if q.off + q.n * SUDUT > b.len() || q.ioff + q.ni * 2 > b.len() {
            return None;
        }
    }
    for (q, c) in isi.titik.iter_mut().flatten().zip(f.chunks_exact(3)) {
        *q = [c[0], c[1], c[2]];
    }
    Some(isi)
}

fn arah(m: &M4, d: V3) -> V3 {
    [0, 1, 2].map(|i| m[i] * d[0] + m[4 + i] * d[1] + m[8 + i] * d[2])
}
/// The frame m turned by the shortest way until what pointed from p along d points along e, with p brought to q.
fn tuju(m: &M4, p: V3, d: V3, q: V3, e: V3) -> M4 {
    let (u, v) = (nrm(arah(m, d)), nrm(e));
    let n = cross(u, v);
    let s = hypot(&n);
    let mut o = if s < 1e-9 { *m } else { mm(&about([0.0; 3], mul(n, 1.0 / s), atan2(s, dot(u, v))), m) };
    let a = arah(&o, p);
    for i in 0..3 {
        o[12 + i] = q[i] - a[i];
    }
    o
}
/// How every bone has moved since the joints were at a, now that they are at b. A limb turns with what it hangs on, and from there by the shortest way to where its joints are.
fn gerak(a: &[V3; TITIK], b: &[V3; TITIK]) -> [M4; TULANG] {
    use tulang::*;
    let mut m = [ID; TULANG];
    m[PINGGUL] = tubuh::pindah_pinggul(a, b);
    m[DADA] = tubuh::pindah(a, b);
    m[KEPALA] = tubuh::pindah_kepala(a, b);
    let ruas = |m: &M4, p: usize, q: usize| tuju(m, a[p], sub(a[q], a[p]), b[p], sub(b[q], b[p]));
    for k in 0..2 {
        m[LENGAN + k] = ruas(&m[DADA], SL + k, E + k);
        m[HASTA + k] = ruas(&m[LENGAN + k], E + k, W + k);
        m[TANGAN + k] = ruas(&m[HASTA + k], W + k, T + k);
        m[PAHA + k] = ruas(&m[PINGGUL], HL + k, K + k);
        m[BETIS + k] = ruas(&m[PAHA + k], K + k, A + k);
        m[KAKI + k] = ruas(&m[BETIS + k], A + k, B + k);
    }
    m
}
/// The other way round. Only turns and shifts.
fn balik(m: &M4) -> M4 {
    let mut o = ID;
    for i in 0..3 {
        for j in 0..3 {
            o[i * 4 + j] = m[j * 4 + i];
        }
    }
    let p = arah(&o, [m[12], m[13], m[14]]);
    for i in 0..3 {
        o[12 + i] = -p[i];
    }
    o
}

/// What he does with himself while the car carries him.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gaya {
    /// How far the steering wheel is turned.
    pub setir: f64,
    /// How far he leans to the side, and forward.
    pub miring: f64,
    pub condong: f64,
    /// His head: turned to the side, tilted, nodding.
    pub toleh: f64,
    pub teleng: f64,
    pub angguk: f64,
    /// How far his eyes are shut.
    pub pejam: f64,
}
/// Shut for a moment every few seconds, never twice after the same time.
pub fn kedip(t: f64) -> f64 {
    const TIAP: f64 = 3.7;
    let i = (t / TIAP).floor();
    let mulai = 0.4 + 2.6 * (sin(i * 12.9898) * 43758.5453).rem_euclid(1.0);
    let x = t - i * TIAP - mulai;
    sst(0.0, 0.06, x) * sst(0.24, 0.10, x)
}
/// Where his bones are, seen from the car. jatuh: the joints in a crash and how long it has lasted.
pub fn pose(u: &Ukuran, mata: V3, g: &Gaya, jatuh: Option<(&[V3; TITIK], f64)>) -> [M4; TULANG] {
    use tulang::*;
    let diam = tubuh::duduk(u, 0.0);
    let kini = tubuh::duduk(u, g.setir);
    // what he did before a crash goes over into what the crash does with him
    let f = jatuh.map_or(1.0, |(_, t)| exp(-max(0.0, t) / 0.07));
    let h = u.pinggul;
    let lean = mm(&about(h, [0.0, 1.0, 0.0], -g.miring * f), &about(h, [1.0, 0.0, 0.0], -g.condong * f));
    let mut q = jatuh.map_or(kini, |j| *j.0);
    let bahu = [q[SL], q[SL + 1]];
    for i in [SL, SL + 1, N, D] {
        q[i] = xp(&lean, q[i]);
    }
    for k in 0..2 {
        let siku = |bahu: V3| tubuh::sikut(k, bahu, q[W + k]);
        q[E + k] = if jatuh.is_none() { siku(q[SL + k]) } else { add(q[E + k], mul(sub(siku(q[SL + k]), siku(bahu[k])), f)) };
    }
    let mut m = gerak(&diam, &q);
    // his hands go round with the rim. off it they keep the turn they had to the forearm
    let putar = tubuh::ikut(u, g.setir);
    let pegang = gerak(&diam, &kini);
    for k in 0..2 {
        m[TANGAN + k] = if jatuh.is_none() {
            putar
        } else {
            let o = mm(&m[HASTA + k], &mm(&balik(&pegang[HASTA + k]), &putar));
            tuju(&o, diam[W + k], sub(diam[T + k], diam[W + k]), q[W + k], sub(q[T + k], q[W + k]))
        };
    }
    let l = diam[N];
    let toleh = mm(
        &about(l, [0.0, 0.0, 1.0], -g.toleh * f),
        &mm(&about(l, [0.0, 1.0, 0.0], -g.teleng * f), &about(l, [1.0, 0.0, 0.0], -g.angguk * f)),
    );
    m[KEPALA] = mm(&m[KEPALA], &toleh);
    m[KELOPAK] = mm(&m[KEPALA], &about(mata, [1.0, 0.0, 0.0], -0.62 * clamp(g.pejam, 0.0, 1.0)));
    m[KURSI] = ID;
    m
}
