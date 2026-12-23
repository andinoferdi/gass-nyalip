//! Everything along the road that is built from code, by name. The parts are made side by side, each in a worker of its own, so that all of it is there before the first metre is driven.
//! jauh: how far it is drawn. lod: where the plainer copies take over. tabrak: what a sliding car strikes [radius, height, half width]
use crate::build::bentuk::cat;
use crate::build::kebun::*;
use crate::build::kendaraan::*;
use crate::build::kit::{Letak, Mesh, Store};
use crate::build::orang::warga;
use crate::build::rambu::{marka, rambu};
use crate::build::rumah::*;

/// Makes the mesh of a thing, `l` 0 the finest.
pub type Buat = Box<dyn Fn(usize) -> Mesh>;
/// How the page has to treat a thing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sifat {
    pub jauh: f64,
    pub lod: &'static [f64],
    pub back: f64,
    pub sun: Option<f64>,
    pub tabrak: Option<&'static [f64]>,
}
pub struct Model {
    pub nama: String,
    pub f: Buat,
    pub sifat: Sifat,
    pub part: usize,
}
const KOSONG: Sifat = Sifat { jauh: 0.0, lod: &[], back: 0.0, sun: None, tabrak: None };
/// buildings: never seen to appear
const G: Sifat = Sifat { jauh: 2600.0, lod: &[55.0, 170.0], back: 14.0, ..KOSONG };
/// people
const O: Sifat = Sifat { jauh: 330.0, lod: &[20.0], back: 3.0, sun: Some(0.0), ..KOSONG };
/// vehicles
const K: Sifat = Sifat { jauh: 900.0, lod: &[46.0, 126.0], back: 6.0, ..KOSONG };
/// trees
const T: Sifat = Sifat { jauh: 900.0, lod: &[44.0, 144.0], back: 11.0, ..KOSONG };

pub fn daftar() -> Vec<Model> {
    let mut o: Vec<Model> = vec![];
    let mut put = |nama: &str, f: Buat, sifat: Sifat, part: usize| o.push(Model { nama: nama.into(), f, sifat, part });
    let g = |tabrak: &'static [f64]| Sifat { tabrak: Some(tabrak), ..G };
    let k = |tabrak: &'static [f64]| Sifat { tabrak: Some(tabrak), ..K };
    put("rumah", Box::new(|l| rumah(l, 0)), g(&[3.4, 4.0]), 0);
    put("rumahB", Box::new(|l| rumah(l, 1)), g(&[3.4, 4.0]), 0);
    put("rumahC", Box::new(|l| rumah(l, 2)), g(&[3.4, 4.0]), 0);
    put("limas", Box::new(limas), g(&[3.8, 4.0]), 0);
    put("musholla", Box::new(musholla), g(&[3.6, 4.5]), 0);
    put("warung", Box::new(warung), g(&[3.1, 4.0]), 1);
    put("ikan", Box::new(ikanBakar), g(&[3.1, 4.0]), 1);
    put("ronda", Box::new(ronda), g(&[1.6, 3.6]), 1);
    put("tpi", Box::new(tpi), g(&[3.2, 4.0]), 1);
    put("tenda", Box::new(tenda), g(&[1.6, 2.4]), 1);
    put("gapura", Box::new(gapura), G, 1);
    for (i, n) in
        ["petani", "mbok", "bakul", "santri", "ngopi", "pembeli", "nelayan", "siswa", "siswi", "pekerja", "foto", "teman"].into_iter().enumerate()
    {
        put(n, Box::new(move |l| warga(l, n)), O, if i < 5 { 1 } else { 2 });
    }
    put("truk0", Box::new(|l| truk(l, 0)), k(&[1.25, 2.4]), 2);
    put("truk1", Box::new(|l| truk(l, 1)), k(&[1.25, 2.4]), 2);
    put("dump", Box::new(dumptruk), k(&[1.25, 2.4]), 2);
    put("angkot", Box::new(|l| angkot(l, 0)), k(&[0.95, 1.9]), 2);
    put("angkotB", Box::new(|l| angkot(l, 1)), k(&[0.95, 1.9]), 2);
    put("pikapA", Box::new(|l| pikap(l, cat(0.62, 0.62, 0.6), "degan")), k(&[0.95, 1.7]), 2);
    put("pikapB", Box::new(|l| pikap(l, cat(0.03, 0.05, 0.09), "pisang")), k(&[0.95, 1.7]), 2);
    for v in 0..6 {
        put(&format!("motor{v}"), Box::new(move |l| motor(l, v)), k(&[0.46, 1.05]), 3);
    }
    put("gerobak", Box::new(gerobak), k(&[0.7, 1.9]), 3);
    put("ekska", Box::new(ekskavator), Sifat { jauh: 1400.0, ..k(&[1.7, 3.0]) }, 3);
    for v in 0..4 {
        put(&format!("jukung{v}"), Box::new(move |l| jukung(l, v, false)), Sifat { jauh: 2600.0, lod: &[60.0, 200.0], back: 6.0, ..KOSONG }, 3);
    }
    put("jukungD", Box::new(|l| jukung(l, 1, true)), Sifat { jauh: 1400.0, ..K }, 3);
    put("kelapa", Box::new(|l| kelapa(l, 0)), Sifat { jauh: 1300.0, tabrak: Some(&[0.2, 8.0]), ..T }, 3);
    put("kelapaB", Box::new(|l| kelapa(l, 1)), Sifat { jauh: 1300.0, tabrak: Some(&[0.2, 7.0]), ..T }, 3);
    put("kelapaC", Box::new(|l| kelapa(l, 2)), Sifat { jauh: 1300.0, tabrak: Some(&[0.2, 8.0]), ..T }, 3);
    put("jati", Box::new(|l| jati(l, 0)), Sifat { tabrak: Some(&[0.23, 5.0]), ..T }, 3);
    put("jatiB", Box::new(|l| jati(l, 1)), Sifat { tabrak: Some(&[0.23, 5.0]), ..T }, 3);
    put("bambu", Box::new(bambu), Sifat { lod: &[24.0, 80.0], tabrak: Some(&[0.9, 5.0]), ..T }, 3);
    put("cemara", Box::new(cemara), Sifat { lod: &[24.0, 80.0], tabrak: Some(&[0.25, 8.0]), ..T }, 3);
    put("pisang", Box::new(pisang), Sifat { jauh: 520.0, lod: &[26.0, 85.0], ..T }, 3);
    put("singkong", Box::new(singkong), Sifat { jauh: 300.0, lod: &[14.0, 45.0], ..T }, 3);
    put("jagung", Box::new(jagung), Sifat { jauh: 340.0, lod: &[14.0, 48.0], ..T }, 3);
    put("padi", Box::new(padi), Sifat { jauh: 420.0, lod: &[16.0, 46.0], ..T }, 3);
    put("ilalang", Box::new(ilalang), Sifat { jauh: 170.0, lod: &[11.0, 36.0], back: 3.0, ..T }, 3);
    for (n, f, s) in rambu().into_iter().chain(marka()) {
        put(&n, f, s, 1);
    }
    o
}
/// The name a plainer copy goes by: the finest has no number.
pub fn nama(n: &str, l: usize) -> String {
    if l == 0 { n.to_string() } else { format!("{n}{l}") }
}
pub fn models(part: usize, mut say: impl FnMut(&str)) -> (Vec<(String, Letak)>, Vec<u8>) {
    let mut s = Store::new(1 << 25);
    let mut mesh = vec![];
    for q in daftar() {
        if q.part != part {
            continue;
        }
        for l in 0..=q.sifat.lod.len() {
            mesh.push((nama(&q.nama, l), s.mesh(&(q.f)(l))));
        }
        say(&q.nama);
    }
    (mesh, s.b)
}
