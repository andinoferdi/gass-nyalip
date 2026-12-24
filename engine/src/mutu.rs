//! How much this machine is asked to draw. Which things stand by the road and how they change on the way is the same everywhere: only the sizes, the distances and how closely the grass stands differ.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mutu {
    pub nama: &'static str,
    /// How often the pictures on things are halved.
    pub paruh: u32,
    /// The distances at which things get plainer, and at which small ones end, times this.
    pub halus: f64,
    pub jauh: f64,
    /// How many of a hundred blades and pebbles stand there, as a part of one.
    pub rapat: f64,
    /// The cheaper way to shade a pixel: `HEMAT` in common.wgsl.
    pub hemat: bool,
    /// The soft shade in corners.
    pub sudut: bool,
    /// How wide the shadow maps are, in pixels.
    pub peta: u32,
    /// The most pixels that are drawn.
    pub luas: f64,
    /// The most detailed form of the two cars that race: 0 the fine one, 1 the plain one.
    pub mobil: usize,
    /// So many builders at work besides the one that makes the world.
    pub tukang: usize,
}
pub const PENUH: Mutu = Mutu {
    nama: "penuh",
    paruh: 0,
    halus: 1.0,
    jauh: 1.0,
    rapat: 1.0,
    hemat: false,
    sudut: true,
    peta: 2048,
    luas: 2560.0 * 1440.0,
    mobil: 0,
    tukang: 2,
};
/// For a card that is built into the processor.
pub const RINGAN: Mutu =
    Mutu { nama: "ringan", halus: 0.5, jauh: 0.7, rapat: 0.5, hemat: true, sudut: false, luas: 1280.0 * 720.0, mobil: 1, ..PENUH };
pub const PONSEL: Mutu = Mutu { nama: "ponsel", paruh: 1, peta: 1024, tukang: 1, luas: 1.0e6, halus: 0.35, ..RINGAN };

impl Mutu {
    /// asked: by name in the address. touch: a finger is the main way to point. arch: what the card calls its make.
    pub fn pilih(asked: Option<&str>, touch: bool, vendor: &str, arch: &str) -> Mutu {
        let built_in = vendor == "intel" && arch.starts_with("gen");
        let named = asked.and_then(|n| [PENUH, RINGAN, PONSEL].into_iter().find(|m| m.nama == n));
        named.unwrap_or(if touch {
            PONSEL
        } else if built_in {
            RINGAN
        } else {
            PENUH
        })
    }
    /// The next one down for a machine that turns out to be slow. The pictures are already on the card and stay as they are.
    pub fn turun(self) -> Mutu {
        if self == PENUH { RINGAN } else { self }
    }
}
