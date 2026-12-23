//! Puts pictures and sound into the shape of an MP4 file.

/// One piece of what an encoder gave: where it is kept (by its number in the list), how long it is, when it comes, and whether a film can begin there.
#[derive(Clone, Copy, Debug)]
pub struct Cuplik {
    pub len: usize,
    pub t: f64,
    pub key: bool,
}
pub struct Gambar<'a> {
    pub codec: &'a str,
    pub w: u32,
    pub h: u32,
    pub desc: &'a [u8],
    pub list: &'a [Cuplik],
}
pub struct Bunyi<'a> {
    pub codec: &'a str,
    pub rate: u32,
    pub channels: u32,
    pub desc: &'a [u8],
    pub list: &'a [Cuplik],
    /// Samples in one piece.
    pub per: u32,
}
/// What the file is made of, in order: bytes, or a piece of picture or sound by its number.
#[derive(Debug)]
pub enum Isi {
    Bytes(Vec<u8>),
    Gambar(usize),
    Bunyi(usize),
}

fn u16_(v: u32) -> [u8; 2] {
    (v as u16).to_be_bytes()
}
fn u32_(v: u32) -> [u8; 4] {
    v.to_be_bytes()
}
fn join(l: &[&[u8]]) -> Vec<u8> {
    l.concat()
}
fn boks(kind: &str, l: &[&[u8]]) -> Vec<u8> {
    let b = join(l);
    join(&[&u32_(b.len() as u32 + 8), kind.as_bytes(), &b])
}
fn full(kind: &str, version: u8, flags: u32, l: &[&[u8]]) -> Vec<u8> {
    let head = u32_(flags | (version as u32) << 24);
    boks(kind, &[&head, &join(l)])
}
fn table(kind: &str, n: usize, l: impl Iterator<Item = u32>) -> Vec<u8> {
    full(kind, 0, 0, &[&u32_(n as u32), &l.flat_map(u32_).collect::<Vec<_>>()])
}
const NOL: [u8; 32] = [0; 32];
fn matrix() -> Vec<u8> {
    join(&[&u32_(65536), &NOL[..12], &u32_(65536), &NOL[..12], &u32_(0x40000000)])
}

struct Potong {
    b: u32,
    track: usize,
    from: usize,
    n: usize,
    at: u32,
}
struct Jalur<'a> {
    scale: u32,
    dur: Vec<u32>,
    list: &'a [Cuplik],
    len: u64,
}
fn v_entry(v: &Gambar) -> Vec<u8> {
    let head = join(&[
        &NOL[..6],
        &u16_(1),
        &NOL[..16],
        &u16_(v.w),
        &u16_(v.h),
        &u32_(0x480000),
        &u32_(0x480000),
        &NOL[..4],
        &u16_(1),
        &NOL[..32],
        &u16_(24),
        &[255, 255],
    ]);
    let colr = boks("colr", &[b"nclx", &u16_(1), &u16_(1), &u16_(1), &[0]]);
    if v.codec.starts_with("avc1") {
        boks("avc1", &[&head, &boks("avcC", &[v.desc]), &colr])
    } else {
        boks("vp09", &[&head, &full("vpcC", 1, 0, &[&[0, 40, 0x82, 1, 1, 1, 0, 0]]), &colr])
    }
}
fn a_entry(a: &Bunyi) -> Vec<u8> {
    let head = join(&[&NOL[..6], &u16_(1), &NOL[..8], &u16_(a.channels), &u16_(16), &NOL[..4], &u32_(a.rate.wrapping_mul(65536))]);
    if !a.codec.starts_with("mp4a") {
        return boks("Opus", &[&head, &boks("dOps", &[&[0, a.channels as u8], &u16_(312), &u32_(a.rate), &[0, 0, 0]])]);
    }
    let d = |tag: u8, l: &[&[u8]]| {
        let b = join(l);
        join(&[&[tag, b.len() as u8], &b])
    };
    let asc = d(5, &[a.desc]);
    let how = d(4, &[&[0x40, 0x15, 0, 0, 0], &u32_(192000), &u32_(192000), &asc]);
    boks("mp4a", &[&head, &full("esds", 0, 0, &[&d(3, &[&[0, 0, 0], &how, &d(6, &[&[2]])])])])
}
/// What a film is made of, in order. t is in seconds.
pub fn mp4(video: &Gambar, audio: Option<&Bunyi>) -> Vec<Isi> {
    const V: u32 = 90000;
    let at: Vec<i64> = video.list.iter().map(|x| crate::math::round(x.t * V as f64) as i64).collect();
    let n = at.len();
    let dur: Vec<u32> = (0..n).map(|i| if i + 1 < n { at[i + 1] - at[i] } else if n > 1 { at[n - 1] - at[n - 2] } else { 3000 } as u32).collect();
    let total = dur.iter().map(|&d| d as f64).sum::<f64>() / V as f64;
    let mut tracks = vec![Jalur { scale: V, dur, list: video.list, len: 0 }];
    if let Some(a) = audio.filter(|a| !a.list.is_empty()) {
        let n = a.list.len().min((total * a.rate as f64 / a.per as f64).ceil() as usize);
        tracks.push(Jalur { scale: a.rate, dur: vec![a.per; n], list: &a.list[..n], len: 0 });
    }
    // half a second of picture, then half a second of sound, and so on
    let mut order: Vec<Potong> = vec![];
    for (i, t) in tracks.iter_mut().enumerate() {
        let mut c = 0u64;
        let mut k = None;
        for (j, d) in t.dur.iter().enumerate() {
            let b = (c as f64 / t.scale as f64 * 2.0).floor() as u32;
            if k != Some(b) {
                k = Some(b);
                order.push(Potong { b, track: i, from: j, n: 0, at: 0 });
            }
            if let Some(q) = order.last_mut() {
                q.n += 1;
            }
            c += *d as u64;
        }
        t.len = c;
    }
    order.sort_by_key(|q| (q.b, q.track));
    let ftyp = boks("ftyp", &[b"isom", &u32_(512), b"isomiso2avc1mp41"]);
    let trak = |i: usize, t: &Jalur, order: &[Potong]| {
        let film = i == 0;
        let ms = crate::math::round(t.len as f64 / t.scale as f64 * 1000.0) as u32;
        let chunks: Vec<&Potong> = order.iter().filter(|q| q.track == i).collect();
        let mut per: Vec<[u32; 3]> = vec![];
        for (j, c) in chunks.iter().enumerate() {
            if per.last().is_none_or(|p| p[1] != c.n as u32) {
                per.push([j as u32 + 1, c.n as u32, 1]);
            }
        }
        let mut runs: Vec<[u32; 2]> = vec![];
        for &v in &t.dur {
            match runs.last_mut() {
                Some(l) if l[1] == v => l[0] += 1,
                _ => runs.push([1, v]),
            }
        }
        let keys: Vec<u32> = t.list.iter().enumerate().filter(|q| q.1.key).map(|q| q.0 as u32 + 1).collect();
        let (w, h) = if film { (video.w * 65536, video.h * 65536) } else { (0, 0) };
        let entry = match audio.filter(|_| !film) {
            Some(a) => a_entry(a),
            None => v_entry(video),
        };
        let stbl = boks(
            "stbl",
            &[
                &full("stsd", 0, 0, &[&u32_(1), &entry]),
                &table("stts", runs.len(), runs.into_iter().flatten()),
                &if film { table("stss", keys.len(), keys.into_iter()) } else { vec![] },
                &table("stsc", per.len(), per.into_iter().flatten()),
                &full("stsz", 0, 0, &[&u32_(0), &u32_(t.list.len() as u32), &t.list.iter().flat_map(|x| u32_(x.len as u32)).collect::<Vec<_>>()]),
                &table("stco", chunks.len(), chunks.iter().map(|c| c.at)),
            ],
        );
        let media = if film { full("vmhd", 0, 1, &[&NOL[..8]]) } else { full("smhd", 0, 0, &[&NOL[..4]]) };
        let minf = boks("minf", &[&media, &boks("dinf", &[&full("dref", 0, 0, &[&u32_(1), &full("url ", 0, 1, &[])])]), &stbl]);
        let (kind, name): (&[u8], &[u8]) = if film { (b"vide", b"Picture") } else { (b"soun", b"Sound") };
        let mdia = boks(
            "mdia",
            &[
                &full("mdhd", 0, 0, &[&NOL[..8], &u32_(t.scale), &u32_(t.len as u32), &[0x55, 0xc4, 0, 0]]),
                &full("hdlr", 0, 0, &[&NOL[..4], kind, &NOL[..12], name, &[0]]),
                &minf,
            ],
        );
        let loud: &[u8] = if film { &[0, 0] } else { &[1, 0] };
        boks(
            "trak",
            &[
                &full(
                    "tkhd",
                    0,
                    3,
                    &[&NOL[..8], &u32_(i as u32 + 1), &NOL[..4], &u32_(ms), &NOL[..8], &NOL[..4], loud, &[0, 0], &matrix(), &u32_(w), &u32_(h)],
                ),
                &mdia,
            ],
        )
    };
    let moov = |order: &[Potong]| {
        let mut l = full(
            "mvhd",
            0,
            0,
            &[
                &NOL[..8],
                &u32_(1000),
                &u32_(crate::math::round(total * 1000.0) as u32),
                &u32_(65536),
                &[1, 0],
                &NOL[..10],
                &matrix(),
                &NOL[..24],
                &u32_(tracks.len() as u32 + 1),
            ],
        );
        for (i, t) in tracks.iter().enumerate() {
            l.extend(trak(i, t, order));
        }
        boks("moov", &[&l])
    };
    let mut p = (ftyp.len() + moov(&order).len() + 8) as u32;
    let mut size = 8;
    let mut data = vec![];
    for c in &mut order {
        c.at = p;
        for i in c.from..c.from + c.n {
            let d = tracks[c.track].list[i].len as u32;
            data.push(if c.track == 0 { Isi::Gambar(i) } else { Isi::Bunyi(i) });
            p = p.wrapping_add(d);
            size += d;
        }
    }
    let mut o = vec![Isi::Bytes(ftyp), Isi::Bytes(moov(&order)), Isi::Bytes(join(&[&u32_(size), b"mdat"]))];
    o.extend(data);
    o
}
