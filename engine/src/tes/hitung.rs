//! What the world is made of, in numbers. Run by hand: it builds everything once.
use crate::build::model::{daftar, models, nama};
use crate::build::raise::raise;
use crate::math::hypot;
use std::collections::HashMap;

#[test]
#[ignore = "prints a table"]
fn table() {
    let sky = std::fs::read(format!("{}/../public/drive/sky.bin", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let h = raise(&sky, |_| {});
    let (wb, pb) = (h.WB.concat(), h.PB.concat());
    let f = |b: &[u8], o: usize| f32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as f64;
    let mut m: HashMap<String, (usize, usize, f64)> = HashMap::new();
    let rad = |b: &[u8], off: usize, n: usize, st: usize| (0..n).map(|i| hypot(&[0, 1, 2].map(|k| f(b, off + i * st + k * 4)))).fold(0.0, f64::max);
    let mut parts = vec![];
    std::thread::scope(|s| {
        let l: Vec<_> = (0..4).map(|p| s.spawn(move || models(p, |_| {}))).collect();
        parts.extend(l.into_iter().map(|t| t.join().unwrap()));
    });
    for (l, b) in &parts {
        for (k, q) in l {
            m.insert(k.clone(), (q.ni / 3, q.n, rad(b, q.off, q.n, 40)));
        }
    }
    for (k, q) in &h.P {
        m.insert(k.clone(), (q.ni / 3, q.n, rad(&pb, q.off, q.n, 40)));
    }
    for (k, q) in &h.W.mesh {
        m.insert(k.clone(), (q.ni / 3, q.n, rad(&wb, q.off, q.n, q.stride as usize)));
        println!("mesh {k:10} tris {:7} corners {:7} grid {:?}", q.ni / 3, q.n, q.grid);
    }
    let sifat: HashMap<String, _> = daftar().into_iter().map(|q| (q.nama, q.sifat)).collect();
    let mut rows: Vec<(f64, String)> = vec![];
    for (k, q) in &h.W.inst {
        let t: Vec<usize> = (0..3).filter_map(|l| m.get(&nama(k, l)).map(|q| q.0)).collect();
        let r = m.get(k).map_or(0.0, |q| q.2);
        let size: f64 = (0..q.n).map(|i| f(&wb, q.off + i * 28 + 12)).sum::<f64>() / q.n.max(1) as f64;
        let s = sifat.get(k).map(|s| format!("{:?} {}", s.lod, s.jauh)).unwrap_or_default();
        rows.push((
            q.n as f64 * t.last().copied().unwrap_or(0) as f64,
            format!("{k:10} n {:6} all {:5} tris {t:?} r {r:.2} size {size:.2} {s}", q.n, q.all),
        ));
    }
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (c, r) in rows {
        println!("{:9.0}k {r}", c / 1000.0);
    }
    for (k, q) in &h.W.cliff {
        println!("cliff {k} n {} w {} tris {:?} {:?}", q.n, q.w, m.get(k).map(|q| q.0), m.get(&nama(k, 1)).map(|q| q.0));
    }
}

/// How much memory building the world takes, and at which point.
struct Timbangan;
static KINI: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static PUNCAK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
unsafe impl std::alloc::GlobalAlloc for Timbangan {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        let n = KINI.fetch_add(l.size(), std::sync::atomic::Ordering::Relaxed) + l.size();
        PUNCAK.fetch_max(n, std::sync::atomic::Ordering::Relaxed);
        unsafe { std::alloc::System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        KINI.fetch_sub(l.size(), std::sync::atomic::Ordering::Relaxed);
        unsafe { std::alloc::System.dealloc(p, l) }
    }
}
#[global_allocator]
static TIMBANG: Timbangan = Timbangan;
#[test]
#[ignore = "prints numbers, checks nothing"]
fn memory_of_the_world() {
    let sky = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../public/drive/sky.bin")).unwrap();
    let mb = |a: &std::sync::atomic::AtomicUsize| a.load(std::sync::atomic::Ordering::Relaxed) >> 20;
    raise(&sky, |t| {
        println!("{t:24} now {:4} MB, most since the last {:4} MB", mb(&KINI), mb(&PUNCAK));
        PUNCAK.store(0, std::sync::atomic::Ordering::Relaxed);
    });
}
