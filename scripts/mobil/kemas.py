"""Packs the three cars, each finely and plainly, into public/drive/mobil.bin, the way engine/src/mobil.rs reads it.

    blender -b --factory-startup -P scripts/mobil/kemas.py

Numbers are little-endian. "GNM2", then for each car, for fine and plain, for body and glass: where its corners start, how many, where its triangles start, how many numbers.
A corner is 16 bytes: place / 2.5 m and open sky (4 x i16), the way it faces folded into a square (2 x i16), material, part, two numbers for the shader x 85 (4 x u8). Triangles are u16."""
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import hatch
import mpv
import sedan
import rakit
from alat import *

BENING = (KACA, LENSA, LENSA_M)
SKALA = 2.5


def terbuka(v, n, i, k, rapat=40, jauh=0.7):
    """How much of the sky over each corner the car itself leaves open, 0 to 1."""
    padat = i[~np.isin(k[i[:, 0]], BENING)]
    t = BVHTree.FromPolygons([tuple(p) for p in v], [tuple(int(a) for a in q) for q in padat])
    # directions spread evenly over half a ball, more of them near the middle
    j = np.arange(rapat) + 0.5
    r, a = np.sqrt(j / rapat), j * 2.399963
    d = np.stack([r * np.cos(a), r * np.sin(a), np.sqrt(1 - r * r)], 1)
    # corners that share a place and a direction are worked out once
    q, satu, balik = np.unique(np.round(np.concatenate([v / 0.004, n * 6], 1)).astype(int), axis=0, return_index=True, return_inverse=True)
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


def urut(i, n, simpan=24):
    """Triangles in an order that lets the card use each corner again while it still has it (Forsyth)."""
    di = [[] for _ in range(n)]
    for t, q in enumerate(i):
        for c in q:
            di[c].append(t)
    sisa = np.array([len(x) for x in di])
    skor_t = [2.0 * s**-0.5 if s else 0 for s in range(200)]

    def skor(c, at):
        if not sisa[c]:
            return -1.0
        p = 0.0 if at < 0 else 0.75 if at < 3 else (1 - (at - 3) / (simpan - 3)) ** 1.5
        return p + skor_t[min(sisa[c], 199)]

    nilai = [skor(c, -1) for c in range(n)]
    ada = np.ones(len(i), bool)
    I = i.tolist()
    lru, o, berikut = [], [], 0
    for _ in range(len(I)):
        best, bs = -1, -1.0
        for c in lru:
            for t in di[c]:
                if ada[t]:
                    a, b, d = I[t]
                    s = nilai[a] + nilai[b] + nilai[d]
                    if s > bs:
                        best, bs = t, s
        if best < 0:
            while not ada[berikut]:
                berikut += 1
            best = berikut
        ada[best] = False
        o.append(best)
        for c in I[best]:
            sisa[c] -= 1
            di[c].remove(best)
            if c in lru:
                lru.remove(c)
            lru.insert(0, c)
        for c in lru[simpan:]:
            nilai[c] = skor(c, -1)
        del lru[simpan:]
        for at, c in enumerate(lru):
            nilai[c] = skor(c, at)
    return i[o]


def padatkan(v, n, i, k, uv, b, ao):
    """The bytes of one mesh, its corners in the order the triangles ask for them."""
    m = satuan(n)
    f = m / np.abs(m).sum(1, keepdims=True)
    e = f[:, :2].copy()
    bawah = f[:, 2] < 0
    e[bawah] = (1 - np.abs(f[bawah][:, [1, 0]])) * np.where(f[bawah][:, :2] >= 0, 1, -1)
    q = np.zeros(len(v), np.dtype([("p", "<i2", 4), ("n", "<i2", 2), ("a", "u1", 4)]))
    q["p"][:, :3] = np.round(v / SKALA * 32767)
    q["p"][:, 3] = np.round(np.clip(ao, 0, 1) * 32767)
    q["n"] = np.round(e * 32767)
    q["a"] = np.stack([k, b, np.round(np.clip(uv[:, 0], 0, 3) * 85), np.round(np.clip(uv[:, 1], 0, 3) * 85)], 1)
    q, sama = np.unique(q, return_inverse=True)
    i = sama.ravel()[i]
    i = i[(i[:, 0] != i[:, 1]) & (i[:, 1] != i[:, 2]) & (i[:, 0] != i[:, 2])]
    i = urut(i, len(q))
    _, dulu = np.unique(i, return_index=True)
    s = i.ravel()[np.sort(dulu)]
    baru = np.zeros(len(q), int)
    baru[s] = np.arange(len(s))
    assert len(s) < 65536
    return q[s].tobytes(), baru[i].astype("<u2").tobytes()


def satu_mobil(C, halus):
    M, J = rakit.buat(C, halus)
    v, n, i, k, uv, b = J.satu()
    assert np.isfinite(v).all() and np.isfinite(n).all() and np.abs(v).max() < SKALA
    ao = terbuka(v, n, i, k, 40 if halus else 56)
    # nobody sees these before something has torn open what covers them
    ao = np.where(k == MESIN, np.maximum(ao, 0.45), ao)
    bening = np.isin(k[i[:, 0]], BENING)
    o = []
    for pilih in (~bening, bening):
        used, inv = np.unique(i[pilih], return_inverse=True)
        o.append(padatkan(v[used], n[used], inv.reshape(-1, 3), k[used], uv[used], b[used], ao[used]))
    return o


if __name__ == "__main__":
    arg = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    tujuan = arg[0] if arg else os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../public/drive/mobil.bin")
    # each of the six can be built on its own and put together afterwards: <file> <0..5>, then <file> satukan
    semua = [(car.C, fine) for car in (mpv, hatch, sedan) for fine in (True, False)]
    if len(arg) > 1 and arg[1] != "satukan":
        o = satu_mobil(*semua[int(arg[1])])
        np.save(f"{tujuan}.{arg[1]}.npy", np.array([np.frombuffer(x, "u1") for p in o for x in p], dtype=object), allow_pickle=True)
        sys.exit()
    potong = [x for l in range(len(semua)) for x in ([bytes(x) for x in np.load(f"{tujuan}.{l}.npy", allow_pickle=True)] if len(arg) > 1 else [y for p in satu_mobil(*semua[l]) for y in p])]
    kepala, isi = [], b""
    at = 4 + len(semua) * 2 * 16
    for a, b in zip(potong[::2], potong[1::2]):
        kepala += [at + len(isi), len(a) // 16, at + len(isi) + len(a), len(b) // 2]
        isi += a + b + b"\0" * (-(len(a) + len(b)) % 4)
    with open(tujuan, "wb") as f:
        f.write(b"GNM2" + np.array(kepala, "<u4").tobytes() + isi)
    print("mobil.bin", at + len(isi), "bytes", np.array(kepala).reshape(-1, 4)[:, [1, 3]].tolist())
