//! The three cars of the race: how big they are, and their shapes, which scripts/mobil builds in Blender and packs into public/drive/mobil.bin.
//! Measures in metres. x to the right, y forward, z up, the origin on the road halfway between the axles.
use crate::kendali::{KELUARGA, Lembar, MUNGIL};
use crate::math::*;

/// What moves on its own, in the order of the shader (shader/mobil.wgsl) and of scripts/mobil/alat.py.
pub mod bagian {
    pub const FL: usize = 1;
    pub const RR: usize = 4;
    pub const STIR: usize = 5;
    pub const KAP: usize = 6;
    /// The doors: left and right in front, left and right behind.
    pub const PINTU: usize = 7;
    pub const BAGASI: usize = 11;
    pub const BUMPER_D: usize = 12;
    pub const BUMPER_B: usize = 13;
    pub const SPION: usize = 14;
}
pub const BAGIAN: usize = 16;

/// The measures of a car, the same as in its table (scripts/mobil/mpv.py, hatch.py, sedan.py).
#[derive(Debug)]
pub struct Ukuran {
    pub lembar: Lembar,
    /// Half the wheelbase and half the track, radius of a tyre and of its rim.
    pub sumbu: f64,
    pub jejak: f64,
    pub roda: f64,
    pub velg: f64,
    /// Half as wide and half as long as the body, and how high the roof is.
    pub setengah: V2,
    pub atap: f64,
    /// The steering wheel: its middle, how far it leans back.
    pub stir: V3,
    pub rebah: f64,
    /// Where the hip of the driver is.
    pub pinggul: V3,
    /// The axle of the wipers at the foot of the windscreen, ahead and up.
    pub kaca: V2,
    pub cat: V3,
    /// The box round each part that can move, open or come off: its lowest and its highest corner.
    pub kotak: [[V3; 2]; BAGIAN],
}
/// The player's: a family car with three rows.
pub const MPV: Ukuran = Ukuran {
    lembar: KELUARGA,
    sumbu: 1.375,
    jejak: 0.752,
    roda: 0.32,
    velg: 0.2032,
    setengah: [0.866, 2.198],
    atap: 1.665,
    stir: [0.36, 0.425, 0.995],
    rebah: 0.42,
    pinggul: [0.36, 0.0, 0.655],
    kaca: [1.1, 1.1],
    cat: [0.40, 0.42, 0.385],
    kotak: [
        [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]],
        [[-0.856, 1.055, 0.0], [-0.649, 1.695, 0.640]],
        [[0.649, 1.055, 0.0], [0.856, 1.695, 0.640]],
        [[-0.856, -1.695, 0.0], [-0.649, -1.055, 0.640]],
        [[0.649, -1.695, 0.0], [0.856, -1.055, 0.640]],
        [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]],
        [[-0.758, 1.169, 0.857], [0.758, 2.065, 1.06]],
        [[-0.894, -0.128, 0.327], [-0.605, 0.905, 1.56]],
        [[0.605, -0.128, 0.327], [0.894, 0.905, 1.56]],
        [[-0.893, -1.092, 0.327], [-0.605, -0.112, 1.56]],
        [[0.605, -1.092, 0.327], [0.893, -0.112, 1.56]],
        [[-0.657, -2.148, 0.655], [0.657, -1.611, 1.604]],
        [[-0.841, 1.676, 0.237], [0.841, 2.198, 0.801]],
        [[-0.848, -2.202, 0.237], [0.848, -1.648, 0.665]],
        [[-1.063, 0.713, 0.992], [-0.793, 0.848, 1.156]],
        [[0.793, 0.713, 0.992], [1.063, 0.848, 1.156]],
    ],
};
/// Supri's: a small five-door hatchback.
pub const HATCH: Ukuran = Ukuran {
    lembar: MUNGIL,
    sumbu: 1.2025,
    jejak: 0.735,
    roda: 0.2916,
    velg: 0.1778,
    setengah: [0.84, 1.9],
    atap: 1.485,
    stir: [0.345, 0.29, 0.91],
    rebah: 0.42,
    pinggul: [0.345, -0.12, 0.565],
    kaca: [0.93, 0.965],
    cat: [0.46, 0.022, 0.014],
    kotak: [
        [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]],
        [[-0.829, 0.911, 0.0], [-0.641, 1.494, 0.583]],
        [[0.641, 0.911, 0.0], [0.829, 1.494, 0.583]],
        [[-0.829, -1.494, 0.0], [-0.641, -0.911, 0.583]],
        [[0.641, -1.494, 0.0], [0.829, -0.911, 0.583]],
        [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]],
        [[-0.699, 0.974, 0.765], [0.699, 1.788, 0.944]],
        [[-0.86, -0.309, 0.302], [-0.615, 0.733, 1.386]],
        [[0.615, -0.309, 0.302], [0.86, 0.733, 1.386]],
        [[-0.862, -1.069, 0.302], [-0.615, -0.29, 1.386]],
        [[0.615, -1.069, 0.302], [0.862, -0.29, 1.386]],
        [[-0.622, -1.784, 0.624], [0.622, -1.328, 1.432]],
        [[-0.807, 1.478, 0.217], [0.807, 1.966, 0.703]],
        [[-0.811, -1.837, 0.215], [0.811, -1.453, 0.635]],
        [[-1.032, 0.548, 0.917], [-0.762, 0.683, 1.081]],
        [[0.762, 0.548, 0.917], [1.032, 0.683, 1.081]],
    ],
};
/// Short-boot sedan on the hatchback platform. All three have the same power per kg.
pub const SEDAN: Ukuran = Ukuran {
    lembar: Lembar { massa: 1040.0, putar: 1.28, gerak: 0.58, ..MUNGIL },
    setengah: [0.84, 1.995],
    atap: 1.505,
    cat: [0.012, 0.21, 0.70],
    kotak: [
        [[0.0; 3]; 2],
        [[-0.829, 0.911, 0.0], [-0.641, 1.494, 0.583]],
        [[0.641, 0.911, 0.0], [0.829, 1.494, 0.583]],
        [[-0.829, -1.494, 0.0], [-0.641, -0.911, 0.583]],
        [[0.641, -1.494, 0.0], [0.829, -0.911, 0.583]],
        [[0.0; 3]; 2],
        [[-0.699, 0.974, 0.765], [0.699, 1.789, 0.944]],
        [[-0.86, -0.309, 0.302], [-0.616, 0.733, 1.386]],
        [[0.616, -0.309, 0.302], [0.86, 0.733, 1.386]],
        [[-0.861, -1.069, 0.302], [-0.616, -0.29, 1.386]],
        [[0.616, -1.069, 0.302], [0.861, -0.29, 1.386]],
        [[-0.56, -1.994, 0.664], [0.56, -1.213, 1.105]],
        [[-0.807, 1.478, 0.217], [0.807, 1.966, 0.72]],
        [[-0.825, -2.025, 0.217], [0.825, -1.453, 0.664]],
        [[-1.032, 0.548, 0.917], [-0.762, 0.683, 1.081]],
        [[0.762, 0.548, 0.917], [1.032, 0.683, 1.081]],
    ],
    ..HATCH
};
pub const MOBIL: [&Ukuran; 3] = [&MPV, &HATCH, &SEDAN];

impl Ukuran {
    /// Where the four wheels stand: left and right in front, left and right behind.
    pub fn roda4(&self) -> [V2; 4] {
        [[-self.jejak, self.sumbu], [self.jejak, self.sumbu], [-self.jejak, -self.sumbu], [self.jejak, -self.sumbu]]
    }
}

/// A mesh in the file: where its corners start and how many there are, the same for its triangles' numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Potong {
    pub off: usize,
    pub n: usize,
    pub ioff: usize,
    pub ni: usize,
}
/// Bytes of one corner.
pub const SUDUT: usize = 16;
/// How far a corner can be from the origin.
#[cfg(test)]
pub const SKALA: f64 = 2.5;
/// For each car, fine and plain, body and glass. None if this is not such a file.
pub type Isi = [[[Potong; 2]; 2]; 3];
pub fn kepala(b: &[u8]) -> Option<Isi> {
    let (tanda, rest) = b.split_at_checked(4)?;
    if tanda != b"GNM2" {
        return None;
    }
    let n: Vec<usize> = rest.get(..192)?.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]) as usize).collect();
    let mut p = n.chunks_exact(4).map(|c| Potong { off: c[0], n: c[1], ioff: c[2], ni: c[3] });
    let mut isi = Isi::default();
    for q in isi.iter_mut().flatten().flatten() {
        *q = p.next().filter(|p| p.off + p.n * SUDUT <= b.len() && p.ioff + p.ni * 2 <= b.len())?;
    }
    Some(isi)
}
