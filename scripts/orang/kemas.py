"""Packs both drivers into public/drive/orang.bin and orang_0.webp to orang_3.webp, the way engine/src/orang.rs reads them.

    blender -b -P scripts/orang/kemas.py            (MPFB installed, ASET_MAKEHUMAN set, see README.md)

Numbers are little-endian. "GNO1", then for each driver, for fine and plain: where the corners start, how many, where the triangles start, how many numbers. Then for each driver the 18 points he was laid on and the middle of each eye (3 x f32 each).
A corner is 28 bytes: place / 2.5 m and open sky (4 x i16), the way it faces folded into a square (2 x i16), place in the picture (2 x u16), four bones and their weights (4 x u8 each), material and three spare (4 x u8). Triangles are u16.
Pictures: the colours of the player and how much covers, then slopes, roughness and depth of the same; then both of Supri."""
import importlib.util
import os
import subprocess
import sys

sys.dont_write_bytecode = True
SINI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [SINI, os.path.join(SINI, "../mobil")]
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import badan
import duduk
import sosok
import warna

_s = importlib.util.spec_from_file_location("kemas_mobil", os.path.join(SINI, "../mobil/kemas.py"))
mobil = importlib.util.module_from_spec(_s)
_s.loader.exec_module(mobil)

SKALA = 2.5
LEMBAR = (2048, 1024)
KULIT, BAJU, CELANA, RAMBUT, MATA, SEPATU, SABUK, BULU, KUMIS = range(9)
KURSI = len(duduk.TULANG)
# pixels in a metre of each thing, before all of them shrink alike to fit on the sheet
RAPAT = {"muka": 2600, "tangan": 1500, KULIT: 700, BAJU: 1000, CELANA: 480, RAMBUT: 1000, MATA: 3500, SEPATU: 500, SABUK: 900, BULU: 3000, KUMIS: 5000}


class Lembar:
    """Corners with everything they carry, triangles, and one picture they are painted from."""

    def __init__(self, v, n, uv, w, i, jenis, gambar, relief=None, rapat=None):
        self.v, self.n, self.uv, self.w, self.i, self.jenis, self.gambar, self.relief = v, n, uv, w, i, jenis, gambar, relief
        self.rapat = rapat if rapat is not None else np.full(len(i), RAPAT[jenis], float)


def bentuk(o):
    """Places and directions of an object as the pose left it, all its corners."""
    for m in o.modifiers:
        if m.type == "MASK":
            m.show_viewport = m.show_render = False
    e = o.evaluated_get(bpy.context.evaluated_depsgraph_get())
    me = e.data
    assert len(me.vertices) == len(o.data.vertices)
    v, n = np.empty(len(me.vertices) * 3), np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", v)
    me.vertex_normals.foreach_get("vector", n)
    return v.reshape(-1, 3), n.reshape(-1, 3)


def segitiga(o):
    """Triangles by corner of a face: for each its three vertices, their places in the picture, and which face."""
    me = o.data
    me.calc_loop_triangles()
    k = len(me.loop_triangles)
    vi, li, fi = np.empty(k * 3, int), np.empty(k * 3, int), np.empty(k, int)
    me.loop_triangles.foreach_get("vertices", vi)
    me.loop_triangles.foreach_get("loops", li)
    me.loop_triangles.foreach_get("polygon_index", fi)
    uv = np.empty(len(me.loops) * 2)
    me.uv_layers.active.data.foreach_get("uv", uv)
    return vi.reshape(-1, 3), uv.reshape(-1, 2)[li].reshape(-1, 3, 2), fi


def grup(o, nama):
    a = np.zeros(len(o.data.vertices))
    g = o.vertex_groups.get(nama)
    if g:
        for q in o.data.vertices:
            for w in q.groups:
                if w.group == g.index:
                    a[q.index] = w.weight
    return a


def jahit(v, n, w, vi, uv):
    """Corners that share vertex and place in the picture become one."""
    k = np.concatenate([vi.reshape(-1, 1), np.round(uv.reshape(-1, 2) * 1e5)], 1).astype(int)
    _, satu, balik = np.unique(k, axis=0, return_index=True, return_inverse=True)
    a = vi.ravel()[satu]
    return v[a], n[a], uv.reshape(-1, 2)[satu], w[a], balik.reshape(-1, 3)


def ambil(a, uv):
    h, w = a.shape[:2]
    return a[np.clip((uv[..., 1] % 1 * h).astype(int), 0, h - 1), np.clip((uv[..., 0] % 1 * w).astype(int), 0, w - 1)]


def kabur(a, r):
    """A box blur, r pixels to each side."""
    for s in (0, 1):
        c = np.cumsum(np.pad(a, [(r + 1, r) if k == s else (0, 0) for k in range(a.ndim)], mode="edge"), s, dtype=np.float64)
        n = a.shape[s]
        a = ((np.take(c, np.arange(2 * r + 1, 2 * r + 1 + n), s) - np.take(c, np.arange(n), s)) / (2 * r + 1)).astype(np.float32)
    return a


def lereng(t, kuat):
    """Slopes of a height, as a relief picture."""
    dx, dy = np.gradient(t, axis=1) * kuat, np.gradient(t, axis=0) * kuat
    z = 1 / np.sqrt(1 + dx * dx + dy * dy)
    return np.stack([0.5 - dx * z * 0.5, 0.5 - dy * z * 0.5, 0.5 + z * 0.5, np.ones_like(z)], 2)


# ---------- what is made here and not by MakeHuman
# the pillar beside him, measured from his hip in mobil.bin: how far forward, and how far out its lining is at two heights
PILAR = dict(mpv=(-0.115, (0.40, 0.775), (0.68, 0.688)), hatch=(-0.195, (0.40, 0.757), (0.68, 0.662)))


def sabuk(luar, p, u, pilar, lebar=0.047):
    """A belt from the ring on the pillar over the right shoulder to the buckle at the left hip, and one over the lap: laid over whatever `luar` is, as tight as webbing lies."""
    maju, naik = np.array([0, np.cos(duduk.REBAH), np.sin(duduk.REBAH)]), np.array([0, -np.sin(duduk.REBAH), np.cos(duduk.REBAH)])
    h = np.array(u["pinggul"])
    kunci = h + [-0.215, 0.01, -0.03]
    kanan = h + [0.215, 0.01, -0.03]
    maju_, (z0, x0), (z1, x1) = pilar

    def lapisan(z, masuk):
        """A point on the lining of the pillar, z over his hip."""
        return np.array([x0 + (x1 - x0) * (z - z0) / (z1 - z0) - masuk, h[1] + maju_, h[2] + z])

    tiang = lapisan(0.63, 0.020)
    pundak = p[duduk.SR] + np.array([-0.085, 0, 0.0]) + naik * 0.02
    v, n, uv, w, tri = [], [], [], [], []

    def pita(jalur, dari, ke, berat, mulai):
        """jalur: middle, direction of the width and the way out for each step."""
        m = len(v)
        jauh = mulai
        for j, (c, s, o, b) in enumerate(zip(jalur, dari, ke, berat)):
            if j:
                jauh += np.linalg.norm(c - jalur[j - 1])
            for e in (-1, 1):
                v.append(c + s * e * lebar / 2)
                n.append(o)
                uv.append(((e + 1) / 2, jauh))
                w.append(b)
            if j:
                a = m + 2 * j
                tri.extend([(a - 2, a - 1, a + 1), (a - 2, a + 1, a)])
        return jauh

    def berat(**k):
        a = np.zeros(KURSI + 1)
        for t, q in k.items():
            a[KURSI if t == "kursi" else duduk.TULANG.index(t)] = q
        return a

    def rebah(a, b, luar_, banyak):
        """From a to b over the body, seen from the side luar_ points to: the outline of what lies under it."""
        t = np.linspace(0, 1, banyak)
        d = b - a
        o = duduk.satuan(luar_ - d * luar_.dot(d) / d.dot(d))
        s = duduk.satuan(np.cross(d, o))
        tinggi = np.zeros(banyak)
        for e in (-0.4, 0, 0.4):
            for j, x in enumerate(t):
                c = a + d * x + s * e * lebar + o * 0.35
                hit = luar.ray_cast(Vector(c), Vector(-o), 0.6)
                if hit[0] is not None:
                    tinggi[j] = max(tinggi[j], 0.35 - hit[3] + 0.005)
        # tight: only the hull of it touches
        kulit_ = [0]
        while kulit_[-1] < banyak - 1:
            i = kulit_[-1]
            q = (tinggi[i + 1 :] - tinggi[i]) / (t[i + 1 :] - t[i])
            kulit_.append(i + 1 + int(np.argmax(q)))
        tinggi = np.interp(t, t[kulit_], tinggi[kulit_])
        c = a + d * t[:, None] + o * tinggi[:, None]
        g = np.gradient(c, axis=0)
        g /= np.linalg.norm(g, axis=1, keepdims=True)
        arah = np.cross(np.broadcast_to(s, g.shape), g)
        return c, np.broadcast_to(s, g.shape), arah * np.sign(arah @ o)[:, None], t

    c, s, o, t = rebah(pundak, kunci, maju * 0.94 + naik * 0.34, 40)
    # up to the pillar the webbing turns out of the plane of the chest
    k = 6
    atas = [tiang + (c[0] - tiang) * j / k for j in range(k)]
    samping = duduk.satuan(np.array([0, 1.0, 0.15]))
    dari = [duduk.satuan(samping * (1 - j / k) + s[0] * np.sign(s[0] @ samping) * (j / k)) for j in range(k)]
    c_, s_ = np.concatenate([atas, c]), np.concatenate([dari, s * np.sign(s[0] @ samping)])
    o_ = np.concatenate([[duduk.satuan(np.cross(a, c[0] - tiang)) for a in dari], o])
    o_[:k] *= np.sign(o_[:k] @ np.array([0, 0.3, 1.0]))[:, None]
    b = [berat(kursi=1 - j / k, dada=j / k) for j in range(k)] + [berat(dada=1 - q, pinggul=q) for q in warna.halus(0.45, 0.8, t)]
    jauh = pita(c_, s_, o_, b, 0.0)
    # behind the ring it goes down the pillar to its reel
    turun = np.array([lapisan(z, 0.004) for z in (0.63, 0.54, 0.45, 0.36)])
    keluar = duduk.satuan(np.array([-(z1 - z0), 0, x1 - x0]))
    jauh = pita(turun, [np.array([0, 1.0, 0])] * 4, [keluar] * 4, [berat(kursi=1.0)] * 4, jauh)
    # the ring: a flat block on the pillar
    m, sumbu = lapisan(0.635, 0.012), (keluar * 0.011, np.array([0, 0.033, 0]), duduk.satuan(np.cross(keluar, [0, 1.0, 0])) * 0.026)
    for a in range(3):
        for e in (-1, 1):
            q = len(v)
            for y, z in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                v.append(m + sumbu[a] * e + sumbu[(a + 1) % 3] * y + sumbu[(a + 2) % 3] * z)
                n.append(duduk.satuan(sumbu[a] * e))
                uv.append((0.02, jauh + 0.01))
                w.append(berat(kursi=1.0))
            tri.extend([(q, q + 1, q + 2), (q, q + 2, q + 3)])
    c, s, o, t = rebah(kunci, kanan, maju * 0.75 + naik * 0.65, 30)
    pita(c, s, o, [berat(pinggul=1.0)] * len(c), jauh)
    v, n, uv, tri = np.array(v), np.array(n), np.array(uv), np.array(tri)
    # every triangle looks the way its corners do
    q = np.cross(v[tri[:, 1]] - v[tri[:, 0]], v[tri[:, 2]] - v[tri[:, 0]])
    salah = (q * n[tri[:, 0]]).sum(1) < 0
    tri[salah] = tri[salah][:, [0, 2, 1]]
    # the weave repeats every 12 cm on one short strip of the sheet
    potong = np.floor(uv[tri][:, :, 1].min(1) / 0.12 + 1e-6)
    luv = uv[tri].copy()
    luv[..., 1] = luv[..., 1] / 0.12 - potong[:, None]
    luv[..., 1] = np.clip(luv[..., 1] / 1.6, 0, 1)
    h_, w_ = 180, 44
    y, x = np.mgrid[0:h_, 0:w_] / np.array([h_, w_])[:, None, None]
    anyam = 0.5 + 0.25 * np.sin(y * 45 * np.pi * 2) + 0.25 * np.sin((x * 10 + np.floor(y * 90) * 0.5) * np.pi * 2)
    tepi = warna.halus(0.0, 0.07, np.minimum(x, 1 - x))
    g = np.ones((h_, w_, 4), np.float32)
    g[..., :3] = (0.115 + 0.045 * anyam * tepi)[..., None] * np.array([1.0, 1.0, 1.04])
    wv = np.array(w)
    a, b_, c_, d_, e_ = jahit(v, n, wv, tri, luv)
    return Lembar(a, b_, c_, d_, e_, SABUK, g, lereng(anyam * tepi, 0.6))


def kumis(o, v, n, w, P):
    """A moustache: the skin between nose and lip once more, a little further out, painted with hairs."""
    vi, uv, _ = segitiga(o)
    bibir = grup(o, "lips") > 0.5
    asal = np.empty(len(o.data.vertices) * 3)
    o.data.shape_keys.key_blocks["berdiri"].data.foreach_get("co", asal)
    a = asal.reshape(-1, 3) * [-1, -1, 1]
    # standing: x to his right, y ahead
    lb = a[bibir]
    atas = lb[:, 2].max()
    depan = lb[:, 1].max()
    lebar = np.abs(lb[:, 0]).max()
    tengah = a[vi].mean(1)
    ada = (np.abs(tengah[:, 0]) < lebar * 1.30) & (tengah[:, 2] > atas - 0.016) & (tengah[:, 2] < atas + 0.022) & (tengah[:, 1] > depan - 0.045)
    ada &= (n[vi].mean(1) @ [0, 1, 0.0]) > 0.1
    vi = vi[ada]
    # its own picture: across, and down from the nose
    x = a[:, 0] / (lebar * 1.30)
    z = (a[:, 2] - (atas - 0.016)) / 0.038
    q = np.stack([x * 0.5 + 0.5, z], 1)[vi]
    ok = ((q > 0.0) & (q < 1.0)).all((1, 2))
    vi, q = vi[ok], q[ok]
    h_, w_ = 230, 440
    g = np.zeros((h_, w_, 4), np.float32)
    r = np.random.default_rng(7)
    tinggi = np.zeros((h_, w_), np.float32)
    for _ in range(3400):
        s = r.choice([-1, 1])
        t = r.random() ** 0.8
        # from just under the nose, out along the lip and a little down at the ends
        x0 = 0.5 + s * (0.02 + 0.335 * t)
        z0 = (0.735 - 0.30 * t**1.6) + r.normal(0, 0.055)
        arah = np.array([s * (0.35 + 0.75 * t), -(1.0 - 0.45 * t)]) + r.normal(0, 0.12, 2)
        l = r.uniform(0.09, 0.17)
        m = np.linspace(0, 1, 50)
        px = (x0 + arah[0] * l * m * 0.55 + s * 0.02 * m * m) * w_
        py = (z0 + arah[1] * l * m) * h_
        c = 0.045 + 0.05 * r.random() if r.random() > P["uban"] * 1.2 else 0.42 + 0.2 * r.random()
        ix, iy = px.astype(int), py.astype(int)
        dalam = (ix > 1) & (ix < w_ - 2) & (iy > 1) & (iy < h_ - 2)
        for d in (0, 1):
            g[iy[dalam], ix[dalam] + d, :3] = np.array([1.0, 0.92, 0.88]) * c * (1 if d == 0 else 0.8)
            g[iy[dalam], ix[dalam] + d, 3] = np.maximum(g[iy[dalam], ix[dalam] + d, 3], (1 - m[dalam] ** 3) * (1 if d == 0 else 0.7))
            tinggi[iy[dalam], ix[dalam] + d] = r.random()
    kosong = g[..., 3] < 0.02
    g[kosong, :3] = 0.05
    o_ = []
    for tebal, tutup in ((0.0010, 1.0), (0.0024, 0.85)):
        sudut = np.clip(1 - np.abs(x), 0, 1) ** 0.5
        o_.append(jahit(v + n * (tebal * sudut)[:, None], n, w, vi, q))
    at = np.cumsum([0] + [len(k[0]) for k in o_])
    return Lembar(*(np.concatenate([k[j] for k in o_]) for j in range(4)), np.concatenate([k[4] + s for k, s in zip(o_, at)]), KUMIS, g, lereng(tinggi, 0.8))


# ---------- putting one driver together
def rakit(P):
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    O = badan.manusia(P)
    u = duduk.UKURAN[P["mobil"]]
    M, titik, skala = duduk.sikap(O["rangka"], P, u)
    print("cek", P["nama"], "stretched", {k: round(float(q), 3) for k, q in skala.items()})
    berat = {}
    for n, o in O.items():
        if n == "rangka":
            continue
        for m in list(o.modifiers):
            if m.type == "ARMATURE":
                o.modifiers.remove(m)
        o.parent = None
        _, baru, w, lepas = duduk.pasang(o, M)
        berat[n] = np.pad(w, [(0, 0), (0, 1)])
        # the add-on's own spare parts, never shown, may hang on nothing
        if n != "kulit":
            assert not lepas.any(), n
        badan.lembutkan(o, baru, 10 if n in ("baju", "kulit") else 0)
    bpy.context.view_layer.update()
    G = warna.semua(P)
    B = {n: bentuk(o) for n, o in O.items() if n != "rangka"}
    L = []
    # ---- clothes first: they decide how much skin is left
    v, n = B["baju"]
    vi, uv, _ = segitiga(O["baju"])
    kain = BVHTree.FromPolygons([tuple(q) for q in v], [tuple(int(a) for a in q) for q in vi])
    celana = ambil(warna.baju(P)[1][..., None].astype(np.float32), uv.mean(1))[:, 0] > 0.5
    warna_, relief = G["baju"]
    for pilih, jenis in ((~celana, BAJU), (celana, CELANA)):
        a, b, c, d, e = jahit(v, n, berat["baju"], vi[pilih], uv[pilih])
        L.append(Lembar(a, b, c, d, e, jenis, warna_, relief))
    tepi = np.zeros(len(v), bool)
    sisi = np.sort(np.concatenate([vi[:, [0, 1]], vi[:, [1, 2]], vi[:, [2, 0]]]), 1)
    q, k = np.unique(sisi, axis=0, return_counts=True)
    tepi[np.unique(q[k == 1])] = True
    # ---- skin: what lies under cloth goes, but for a strip at the edges
    v, n = B["kulit"]
    vi, uv, _ = segitiga(O["kulit"])
    badan_ = grup(O["kulit"], "body") > 0.5
    buang = np.zeros(len(v), bool)
    for m in O["kulit"].modifiers:
        if m.type == "MASK" and m.vertex_group != "body":
            buang |= grup(O["kulit"], m.vertex_group) > 0.5
    lubang = B["baju"][0][tepi]
    for j in np.nonzero(badan_ & ~buang)[0]:
        hit = kain.ray_cast(Vector(v[j] - n[j] * 0.012), Vector(n[j]), 0.07)
        if hit[0] is not None and np.linalg.norm(lubang - v[j], axis=1).min() > 0.022:
            buang[j] = True
    ada = badan_[vi].all(1) & ~buang[vi].all(1)
    # feet are in shoes, and what lies behind the lips is never seen
    kaki = [duduk.TULANG.index(t) for t in ("kaki_l", "kaki_r", "betis_l", "betis_r")]
    ada &= ~(berat["kulit"][:, kaki].sum(1)[vi] > 0.4).any(1)
    vi, uv = vi[ada], uv[ada]
    c = uv.mean(1)
    rapat = np.full(len(vi), float(RAPAT[KULIT]))
    muka = (c[:, 0] > 0.80) & (c[:, 1] > 0.345) & (c[:, 1] < 0.665)
    rapat[muka] = RAPAT["muka"]
    rapat[(c[:, 1] < 0.21) & (c[:, 0] > 0.35) & (c[:, 0] < 0.79)] = RAPAT["tangan"]
    l = warna.terang(G["kulit"][0])
    # wrinkles and pores: what is darker than round it lies deeper
    dalam = np.clip((l - kabur(l, 5)) * 1.0 + (l - kabur(l, 1)) * 0.5, -0.08, 0.05)
    r = np.random.default_rng(3).random(l.shape).astype(np.float32)
    pori = kabur(r, 1) - 0.5
    for q in np.unique(rapat):
        # each density on its own, so that the face is a piece of its own on the sheet
        a, b, d, e, f = jahit(v, n, berat["kulit"], vi[rapat == q], uv[rapat == q])
        L.append(Lembar(a, b, d, e, f, KULIT, G["kulit"][0], lereng(dalam * 9 + pori * 0.35, 1.0), np.full(len(f), q)))
    # ---- the rest as it is
    for nama, jenis in (("rambut", RAMBUT), ("mata", MATA), ("sepatu", SEPATU), ("alis", BULU), ("bulu", BULU)):
        v_, n_ = B[nama]
        vi_, uv_, _ = segitiga(O[nama])
        g = G[nama][0]
        if nama == "mata":
            # the clear shell over the eye: gloss does that
            vi_, uv_ = (lambda k: (vi_[k], uv_[k]))(ambil(g, uv_.mean(1))[:, 3] > 0.5)
        L.append(Lembar(*jahit(v_, n_, berat[nama], vi_, uv_), jenis, g, lereng(warna.terang(g), 1.2) if nama == "rambut" else None))
    if P["kumis"]:
        L.append(kumis(O["kulit"], v, n, berat["kulit"], P))
    # ---- the belt lies over the clothes
    L.append(sabuk(kain, titik, u, PILAR[P["mobil"]]))
    mata = []
    v_, _ = B["mata"]
    for s in (-1, 1):
        q = v_[(v_[:, 0] - u["pinggul"][0]) * s > 0]
        mata.append((q.min(0) + q.max(0)) / 2)
    return L, titik, np.array(mata)


def pulau(l):
    """Pieces of the sheet that hang together: a number for each triangle."""
    p = np.arange(len(l.v))
    while True:
        m = p[l.i].min(1)
        q = p.copy()
        np.minimum.at(q, l.i.ravel(), np.repeat(m, 3))
        q = q[q]
        if (q == p).all():
            break
        p = q
    return np.unique(p[l.i[:, 0]], return_inverse=True)[1]


def susun(kotak, W, H):
    """Rectangles on a sheet, highest first, along a skyline. None if they do not fit."""
    langit = [(0, 0, W)]
    o = {}
    for k in sorted(range(len(kotak)), key=lambda k: (-kotak[k][1], -kotak[k][0])):
        w, h = kotak[k]
        best = None
        for j, (x, _, _) in enumerate(langit):
            if x + w > W:
                continue
            y, m, at = 0, j, x
            while at < x + w:
                y = max(y, langit[m][1])
                at = langit[m][0] + langit[m][2]
                m += 1
            if y + h <= H and (best is None or (y + h, x) < best[:2]):
                best = (y + h, x, y)
        if best is None:
            return None
        _, x, y = best
        o[k] = (x, y)
        baru = []
        for a, b, c in langit:
            for p, q in ((a, min(a + c, x)), (max(a, x + w), a + c)):
                if q > p:
                    baru.append((p, b, q - p))
        baru.append((x, y + h, w))
        langit = sorted(baru)
    return [o[k] for k in range(len(kotak))]


def lukis(L):
    """All pictures on two sheets: colours, and slopes with roughness. The corners get their new places."""
    W, H = LEMBAR
    P = []
    for l in L:
        h, w = l.gambar.shape[:2]
        k = pulau(l)
        for q in range(k.max() + 1):
            t = l.i[k == q]
            uv = l.uv[t]
            a, b = uv.reshape(-1, 2).min(0), uv.reshape(-1, 2).max(0)
            e1, e2 = l.v[t[:, 1]] - l.v[t[:, 0]], l.v[t[:, 2]] - l.v[t[:, 0]]
            luas = np.linalg.norm(np.cross(e1, e2), axis=1).sum()
            d1, d2 = (uv[:, 1] - uv[:, 0]) * (w, h), (uv[:, 2] - uv[:, 0]) * (w, h)
            piksel = np.abs(d1[:, 0] * d2[:, 1] - d1[:, 1] * d2[:, 0]).sum()
            P.append((l, np.unique(t), a, b, l.rapat[k == q][0] * np.sqrt(luas / max(piksel, 1e-9)), (w, h)))
    # pieces of one thing that lie over each other on its sheet share their place
    gabung = []
    for p in P:
        for g in gabung:
            if g[0] is p[0] and (np.minimum(g[3], p[3]) - np.maximum(g[2], p[2]) > 0).all() and (p[0].jenis in (RAMBUT, MATA, SEPATU, BULU, SABUK, KUMIS)):
                g[1] = np.concatenate([g[1], p[1]])
                g[2], g[3], g[4] = np.minimum(g[2], p[2]), np.maximum(g[3], p[3]), max(g[4], p[4])
                break
        else:
            gabung.append(list(p))
    TEPI = 5
    lo, hi, pas = 0.05, 3.0, None
    for _ in range(18):
        s = (lo * hi) ** 0.5
        ukur = [tuple(int(np.ceil((g[3] - g[2])[j] * g[5][j] * min(g[4] * s, 1.25))) + 2 * TEPI for j in (0, 1)) for g in gabung]
        o = susun(ukur, W, H)
        if o:
            lo, pas = s, (ukur, o)
        else:
            hi = s
    ukur, tempat = pas
    print("cek sheet", len(gabung), "pieces, scale", round(lo, 3), "used", round(sum(a * b for a, b in ukur) / W / H, 3))
    C, R = np.zeros((H, W, 4), np.float32), np.zeros((H, W, 4), np.float32)
    C[..., :3] = 0.1
    R[:] = (0.5, 0.5, 0.6, 1)
    kasar = {KULIT: 0.47, BAJU: 0.92, CELANA: 0.92, RAMBUT: 0.50, MATA: 0.06, SEPATU: 0.6, SABUK: 0.55, BULU: 0.6, KUMIS: 0.55}
    for g, (w, h), (x, y) in zip(gabung, ukur, tempat):
        l, pakai, a, b, _, (gw, gh) = g
        s = min(g[4] * lo, 1.25)
        # each pixel of the sheet averages what falls on it
        yy, xx = np.mgrid[0:h, 0:w].astype(np.float64)
        n = max(1, int(np.ceil(1 / s)))
        warna_, relief = np.zeros((h, w, 4)), np.zeros((h, w, 4))
        for i in range(n):
            for j in range(n):
                px = a[0] * gw + (xx - TEPI + (i + 0.5) / n) / s
                py = a[1] * gh + (yy - TEPI + (j + 0.5) / n) / s
                q = np.stack([np.clip(px, 0, gw - 1) / gw, np.clip(py, 0, gh - 1) / gh], 2)
                c = l.gambar[(q[..., 1] * gh).astype(int), (q[..., 0] * gw).astype(int)].astype(np.float64)
                k = c[..., 3:] + 1e-3
                warna_ += np.concatenate([c[..., :3] * k, k], 2)
                if l.relief is not None:
                    rh, rw = l.relief.shape[:2]
                    relief += l.relief[(q[..., 1] * rh).astype(int), (q[..., 0] * rw).astype(int)]
        warna_[..., :3] /= warna_[..., 3:]
        warna_[..., 3] /= n * n
        C[y : y + h, x : x + w] = np.clip(warna_, 0, 1)
        if l.relief is not None:
            R[y : y + h, x : x + w, :2] = relief[..., :2] / (n * n)
        R[y : y + h, x : x + w, 2] = kasar[l.jenis]
        l.uv[pakai] = np.stack([(l.uv[pakai, 0] * gw - a[0] * gw) * s + TEPI + x, (l.uv[pakai, 1] * gh - a[1] * gh) * s + TEPI + y], 1) / (W, H)
    return C, R


def tulis(nama, a, mutu):
    """A picture as webp, its first row on top."""
    q = (np.clip(a[::-1], 0, 1) * 255 + 0.5).astype("u1")
    h, w = q.shape[:2]
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", f"{w}x{h}", "-i", "-", "-c:v", "libwebp", "-quality", str(mutu), "-compression_level", "6", nama], input=q.tobytes(), check=True)


def mobilnya(berkas, ke):
    """The fine body of a car out of mobil.bin: corners and triangles."""
    b = open(berkas, "rb").read()
    k = np.frombuffer(b, "<u4", 32, 4).reshape(2, 2, 2, 4)[ke, 0, 0]
    v = np.frombuffer(b, "<i2", k[1] * 8, k[0]).reshape(-1, 8)[:, :3] / 32767 * SKALA
    return v, np.frombuffer(b, "<u2", k[3], k[2]).reshape(-1, 3).astype(int)


def terbuka(vv, ii, v, n, rapat=40, jauh=0.7):
    """How much of the sky vv, ii (the driver and the car) leave open over the corners v."""
    t = BVHTree.FromPolygons([tuple(p) for p in vv], [tuple(int(a) for a in q) for q in ii])
    j = np.arange(rapat) + 0.5
    r, a = np.sqrt(j / rapat), j * 2.399963
    d = np.stack([r * np.cos(a), r * np.sin(a), np.sqrt(1 - r * r)], 1)
    q, satu, balik = np.unique(np.round(np.concatenate([v / 0.004, n * 4], 1)).astype(int), axis=0, return_index=True, return_inverse=True)
    o = np.zeros(len(satu))
    for m, c in enumerate(satu):
        w = n[c]
        u = np.cross(w, (0, 0, 1.0) if abs(w[2]) < 0.9 else (1.0, 0, 0))
        u /= np.linalg.norm(u)
        x = np.cross(w, u)
        p = Vector(v[c] + w * 0.004)
        s = 0.0
        for e in d @ np.stack([u, x, w]):
            hit = t.ray_cast(p, Vector(e), jauh)
            s += 1.0 if hit[0] is None else (hit[3] / jauh) ** 1.5 * 0.8
        o[m] = s / rapat
    return o[balik.ravel()]


def satukan(L):
    at = np.cumsum([0] + [len(l.v) for l in L])
    return [np.concatenate([getattr(l, k) for l in L]) for k in ("v", "n", "uv", "w")] + [np.concatenate([l.i + s for l, s in zip(L, at)]), np.concatenate([np.full(len(l.v), l.jenis) for l in L])]


def sederhana(v, n, uv, w, i, k, sisa):
    """The same with far fewer triangles, by Blender's own hand: weights and pictures come along. Eyes, brows and moustache are small and make the face, they stay."""
    utuh = np.isin(k[i[:, 0]], (MATA, BULU, KUMIS))
    tetap = []
    for j in np.unique(k[i[utuh][:, 0]]):
        t = i[utuh & (k[i[:, 0]] == j)]
        a, b = np.unique(t, return_inverse=True)
        tetap.append(Lembar(v[a], n[a], uv[a], w[a], b.reshape(-1, 3), int(j), None, rapat=0))
    i = i[~utuh]
    a, b = np.unique(i, return_inverse=True)
    v, n, uv, w, k, i = v[a], n[a], uv[a], w[a], k[a], b.reshape(-1, 3)
    me = bpy.data.meshes.new("x")
    # corners in one place are one again, so that nothing tears
    q, satu, balik = np.unique(np.concatenate([np.round(v, 5), k[:, None]], 1), axis=0, return_index=True, return_inverse=True)
    balik = balik.ravel()
    f = balik[i]
    ada = (f[:, 0] != f[:, 1]) & (f[:, 1] != f[:, 2]) & (f[:, 0] != f[:, 2])
    f, luv = f[ada], uv[i[ada]]
    _, sekali = np.unique(np.sort(f, 1), axis=0, return_index=True)
    f, luv = f[np.sort(sekali)], luv[np.sort(sekali)]
    me.from_pydata([tuple(p) for p in v[satu]], [], [tuple(int(a) for a in t) for t in f])
    lay = me.uv_layers.new(name="uv")
    assert len(me.loops) == len(f) * 3
    lay.data.foreach_set("uv", luv.reshape(-1))
    o = bpy.data.objects.new("x", me)
    bpy.context.scene.collection.objects.link(o)
    nw = w[satu]
    for b in range(w.shape[1]):
        g = o.vertex_groups.new(name=str(b))
        for j in np.nonzero(nw[:, b] > 0.01)[0]:
            g.add([int(j)], float(nw[j, b]), "REPLACE")
    at = me.attributes.new("jenis", "FLOAT", "FACE")
    at.data.foreach_set("value", k[satu][f[:, 0]].astype(np.float32))
    m = o.modifiers.new("d", "DECIMATE")
    m.ratio, m.use_collapse_triangulate = sisa, True
    e = o.evaluated_get(bpy.context.evaluated_depsgraph_get())
    d = bpy.data.meshes.new_from_object(e)
    V, N = np.empty(len(d.vertices) * 3), np.empty(len(d.vertices) * 3)
    d.vertices.foreach_get("co", V)
    d.vertex_normals.foreach_get("vector", N)
    V, N = V.reshape(-1, 3), N.reshape(-1, 3)
    WW = np.zeros((len(V), w.shape[1]))
    for q in d.vertices:
        for g in q.groups:
            WW[q.index, g.group] = g.weight
    o.data = d
    vi, luv, fi = segitiga(o)
    jenis = np.empty(len(d.polygons), np.float32)
    d.attributes["jenis"].data.foreach_get("value", jenis)
    jenis = np.round(jenis[fi]).astype(int)
    O = tetap
    for j in np.unique(jenis):
        a = jahit(V, N, WW, vi[jenis == j], luv[jenis == j])
        O.append(Lembar(*a, int(j), None, rapat=0))
    bpy.data.objects.remove(o)
    return satukan(O)


def padatkan(v, n, uv, w, i, k, ao):
    m = n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    f = m / np.abs(m).sum(1, keepdims=True)
    e = f[:, :2].copy()
    bawah = f[:, 2] < 0
    e[bawah] = (1 - np.abs(f[bawah][:, [1, 0]])) * np.where(f[bawah][:, :2] >= 0, 1, -1)
    q = np.zeros(len(v), np.dtype([("p", "<i2", 4), ("n", "<i2", 2), ("u", "<u2", 2), ("b", "u1", 4), ("w", "u1", 4), ("k", "u1", 4)]))
    assert np.abs(v).max() < SKALA and uv.min() >= 0 and uv.max() <= 1
    q["p"][:, :3] = np.round(v / SKALA * 32767)
    q["p"][:, 3] = np.round(np.clip(ao, 0, 1) * 32767)
    q["n"] = np.round(e * 32767)
    # the pictures are stored with their first row on top
    q["u"] = np.round(np.stack([uv[:, 0], 1 - uv[:, 1]], 1) * 65535)
    urut = np.argsort(-w, 1)[:, :4]
    b = np.take_along_axis(w, urut, 1)
    b = b / b.sum(1, keepdims=True)
    c = np.floor(b * 255).astype(int)
    c[:, 0] += 255 - c.sum(1)
    q["b"], q["w"] = np.where(c > 0, urut, 0), c
    q["k"][:, 0] = k
    q, sama = np.unique(q, return_inverse=True)
    i = sama.ravel()[i]
    i = i[(i[:, 0] != i[:, 1]) & (i[:, 1] != i[:, 2]) & (i[:, 0] != i[:, 2])]
    i = mobil.urut(i, len(q))
    _, dulu = np.unique(i, return_index=True)
    s = i.ravel()[np.sort(dulu)]
    baru = np.zeros(len(q), int)
    baru[s] = np.arange(len(s))
    assert len(s) < 65536
    return q[s].tobytes(), baru[i].astype("<u2").tobytes()


def satu(nama, tujuan):
    P = sosok.SEMUA[nama]
    ke = list(sosok.SEMUA).index(nama)
    L, titik, mata = rakit(P)
    C, R = lukis(L)
    tulis(os.path.join(tujuan, f"orang_{ke * 2}.webp"), C, 90)
    tulis(os.path.join(tujuan, f"orang_{ke * 2 + 1}.webp"), R, 88)
    v, n, uv, w, i, k = satukan(L)
    mv, mi = mobilnya(os.path.join(SINI, "../../public/drive/mobil.bin"), ["mpv", "hatch"].index(P["mobil"]))
    o = []
    for lapis in (None, 0.15):
        q = (v, n, uv, w, i, k) if lapis is None else sederhana(v, n, uv, w, i, k, lapis)
        ao = terbuka(np.concatenate([q[0], mv]), np.concatenate([q[4], mi + len(q[0])]), q[0], q[1], 40 if lapis is None else 56)
        a, b = padatkan(*q, ao)
        print("cek", nama, "fine" if lapis is None else "plain", len(a) // 28, "corners", len(b) // 6, "triangles")
        o += [a, b]
    return o, np.concatenate([titik, mata]).astype("<f4").tobytes()


if __name__ == "__main__":
    arg = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    tujuan = arg[0] if arg else os.path.join(SINI, "../../public/drive")
    # each driver can be made on its own and put together afterwards: <folder> <name>, then <folder> satukan
    if len(arg) > 1 and arg[1] != "satukan":
        o, t = satu(arg[1], tujuan)
        np.save(os.path.join(tujuan, arg[1] + ".npy"), np.array([np.frombuffer(x, "u1") for x in o + [t]], dtype=object), allow_pickle=True)
        sys.exit()
    potong, titik = [], b""
    for nama in sosok.SEMUA:
        if len(arg) > 1:
            q = [bytes(x) for x in np.load(os.path.join(tujuan, nama + ".npy"), allow_pickle=True)]
            o, t = q[:-1], q[-1]
        else:
            o, t = satu(nama, tujuan)
        potong += o
        titik += t
    kepala, isi = [], b""
    at = 4 + 4 * 16 + len(titik)
    for a, b in zip(potong[::2], potong[1::2]):
        kepala += [at + len(isi), len(a) // 28, at + len(isi) + len(a), len(b) // 2]
        isi += a + b + b"\0" * (-(len(a) + len(b)) % 4)
    with open(os.path.join(tujuan, "orang.bin"), "wb") as f:
        f.write(b"GNO1" + np.array(kepala, "<u4").tobytes() + titik + isi)
    print("cek orang.bin", at + len(isi), "bytes", np.array(kepala).reshape(-1, 4)[:, [1, 3]].tolist())
