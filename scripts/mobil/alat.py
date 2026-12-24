"""Tools for building a car out of its own drawing: smooth curves, a closed body made of them, and panels cut out of that body.

Metres. x to the right, y ahead, z up, the origin on the road between the axles. Runs inside Blender (see buat.py)."""
import numpy as np
from mathutils.geometry import delaunay_2d_cdt

# What a corner is made of. The numbers are the ones engine/src/shader/mobil.wgsl knows.
CAT, BAN, VELG, KROM, HITAM, KACA, JOK, LAMPU_M, LAMPU_D, PELAT, KOLONG, SEIN, KARPET, SETIR, JARUM, PIANO, LENSA, LENSA_M, LED, TRIM, CERMIN, REM, MESIN = (
    0, 1, 2, 3, 4, 5, 6, 13, 14, 15, 16, 17, 18, 20, 21, 23, 24, 25, 26, 27, 28, 29, 30)
# What can move or come off on its own.
BODI, FL, FR, RL, RR, STIR, KAP, PINTU_DL, PINTU_DR, PINTU_BL, PINTU_BR, BAGASI, BUMPER_D, BUMPER_B, SPION_L, SPION_R = range(16)


class Kurva:
    """A line through points, rounded over a width. It runs on straight past its ends."""

    def __init__(self, pts, lunak=0.03):
        p = np.array(sorted(pts), float)
        x, y = p[:, 0], p[:, 1]
        h, d = np.diff(x), np.diff(y) / np.diff(x)
        m = np.zeros(len(x))
        m[0], m[-1] = d[0], d[-1]
        for i in range(1, len(x) - 1):
            if d[i - 1] * d[i] > 0:
                w1, w2 = 2 * h[i] + h[i - 1], h[i] + 2 * h[i - 1]
                m[i] = (w1 + w2) / (w1 / d[i - 1] + w2 / d[i])
        self.t = np.arange(x[0] - 1.0, x[-1] + 1.0, 0.002)
        k = np.clip(np.searchsorted(x, self.t) - 1, 0, len(h) - 1)
        s = (self.t - x[k]) / h[k]
        v = (2 * s**3 - 3 * s**2 + 1) * y[k] + (s**3 - 2 * s**2 + s) * h[k] * m[k] + (3 * s**2 - 2 * s**3) * y[k + 1] + (s**3 - s**2) * h[k] * m[k + 1]
        v = np.where(self.t < x[0], y[0] + m[0] * (self.t - x[0]), v)
        v = np.where(self.t > x[-1], y[-1] + m[-1] * (self.t - x[-1]), v)
        if lunak > 0:
            n = int(3 * lunak / 0.002)
            g = np.exp(-0.5 * (np.arange(-n, n + 1) * 0.002 / lunak) ** 2)
            pad = np.concatenate([v[0] + (v[1] - v[0]) * np.arange(-n, 0), v, v[-1] + (v[-1] - v[-2]) * np.arange(1, n + 1)])
            v = np.convolve(pad, g / g.sum(), "valid")
        self.v = v

    def __call__(self, x):
        return np.interp(x, self.t, self.v)

    def turun(self, x, e=0.004):
        return (self(x + e) - self(x - e)) / (2 * e)


def bulat(a, b, r, p=2.4):
    """The larger of two distances with the edge between them rounded."""
    u, v = np.maximum(a + r, 0.0), np.maximum(b + r, 0.0)
    return np.minimum(np.maximum(a, b), -r) + (u**p + v**p) ** (1 / p)


def sst(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def satuan(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


# ---------- lines on the body
def lunakkan(pts, r=0.03, ds=0.018, tutup=False):
    """A polyline with its corners rounded, in steps of about ds. A point may carry its own radius as a third number."""
    P = [np.array(p[:2], float) for p in pts]
    R = [p[2] if len(p) > 2 else r for p in pts]
    n = len(P)
    out = []
    for i in range(n):
        if not tutup and i in (0, n - 1):
            out.append(P[i])
            continue
        a, b, c = P[i - 1], P[i], P[(i + 1) % n]
        u, v = a - b, c - b
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        cos = np.clip(u @ v / (lu * lv), -1, 1)
        t = min(R[i] / max(np.tan(np.arccos(cos) / 2), 1e-3), 0.48 * lu, 0.48 * lv)
        if t < 1e-4 or cos < -0.9995:
            out.append(b)
            continue
        p, q = b + u / lu * t, b + v / lv * t
        for k in np.linspace(0, 1, 7):
            out.append((1 - k) ** 2 * p + 2 * k * (1 - k) * b + k * k * q)
    if tutup:
        out.append(out[0])
    o = [out[0]]
    for a, b in zip(out, out[1:]):
        m = max(1, int(np.ceil(np.linalg.norm(b - a) / ds)))
        o += [a + (b - a) * k / m for k in range(1, m + 1)]
    o = np.array(o)
    keep = np.concatenate([[True], np.linalg.norm(np.diff(o, axis=0), axis=1) > 0.003])
    o = o[keep]
    return o[:-1] if tutup and np.linalg.norm(o[0] - o[-1]) < 0.003 else o


def di_dalam(q, loop):
    """Which points lie inside a closed line."""
    a, b = loop, np.roll(loop, -1, 0)
    x, y = q[:, None, 0], q[:, None, 1]
    c = (a[None, :, 1] > y) != (b[None, :, 1] > y)
    with np.errstate(divide="ignore", invalid="ignore"):
        xi = (b[None, :, 0] - a[None, :, 0]) * (y - a[None, :, 1]) / (b[None, :, 1] - a[None, :, 1]) + a[None, :, 0]
    return (np.sum(c & (x < xi), 1) % 2) == 1


def jarak_garis(q, loop):
    a, b = loop, np.roll(loop, -1, 0)
    o = np.full(len(q), 9.0)
    for i in range(0, len(q), 4000):
        p = q[i : i + 4000, None]
        d = (b - a)[None]
        t = np.clip(((p - a[None]) * d).sum(-1) / np.maximum((d * d).sum(-1), 1e-12), 0, 1)
        o[i : i + 4000] = np.sqrt((((p - a[None]) - t[..., None] * d) ** 2).sum(-1)).min(1)
    return o


class Jaring:
    """Triangles with a normal, a material, two numbers for the shader and the part they belong to."""

    def __init__(self):
        self.v, self.n, self.i, self.k, self.uv, self.b = [], [], [], [], [], []
        self.jumlah = 0

    def tambah(self, v, n, i, jenis, bagian=BODI, uv=None):
        v, n, i = np.asarray(v, float).reshape(-1, 3), np.asarray(n, float).reshape(-1, 3), np.asarray(i, int).reshape(-1, 3)
        # the order of the corners follows the normals
        f = np.cross(v[i[:, 1]] - v[i[:, 0]], v[i[:, 2]] - v[i[:, 0]])
        flip = (f * (n[i[:, 0]] + n[i[:, 1]] + n[i[:, 2]])).sum(1) < 0
        i = np.where(flip[:, None], i[:, [0, 2, 1]], i)
        self.v.append(v)
        self.n.append(satuan(n))
        self.i.append(i + self.jumlah)
        self.k.append(np.full(len(v), jenis))
        self.b.append(np.full(len(v), bagian))
        self.uv.append(np.zeros((len(v), 2)) if uv is None else np.asarray(uv, float).reshape(-1, 2))
        self.jumlah += len(v)

    def satu(self):
        return [np.concatenate(q) for q in (self.v, self.n, self.i, self.k, self.uv, self.b)]


# ---------- the body and what is cut out of it
class Badan:
    """f(x, y, z) below nought is inside. Lines are drawn on it in one of five views; panels are filled in one of two unrolled maps:
    'l' looks out from the long axis of the car (sides, roof, bonnet), 'd' and 'b' from an upright axis in its nose or its tail."""

    Z0 = 0.55

    def __init__(self, f, yd, yb):
        self.f, self.yd, self.yb = f, yd, yb

    def sinar(self, o, d, dalam=0.0):
        """Where rays from inside leave the body, so far under its skin."""
        a, b = np.zeros(len(o)), np.full(len(o), 2.2)
        for _ in range(34):
            m = (a + b) / 2
            p = o + d * m[:, None]
            di = self.f(p[:, 0], p[:, 1], p[:, 2]) < -dalam
            a, b = np.where(di, m, a), np.where(di, b, m)
        return o + d * a[:, None]

    def normal(self, p, e=0.0025):
        g = []
        for k in range(3):
            d = np.zeros(3)
            d[k] = e
            q, r = p + d, p - d
            g.append(self.f(q[:, 0], q[:, 1], q[:, 2]) - self.f(r[:, 0], r[:, 1], r[:, 2]))
        return satuan(np.stack(g, 1))

    def pandang(self, view, q, dalam=0.0):
        """Points of a drawing onto the body. s: from the side (y, z). a: from above (x, y). d: from ahead (x, z). b: from behind (x, z)."""
        q = np.asarray(q, float)
        n = len(q)
        far, zero = np.full(n, 0.0), np.zeros(n)
        if view == "s":
            o, d = np.stack([zero, q[:, 0], q[:, 1]], 1), np.tile([1.0, 0, 0], (n, 1))
        elif view == "a":
            o, d = np.stack([q[:, 0], q[:, 1], far + self.Z0], 1), np.tile([0.0, 0, 1], (n, 1))
        elif view == "d":
            o, d = np.stack([q[:, 0], far + self.yd, q[:, 1]], 1), np.tile([0.0, 1, 0], (n, 1))
        else:
            o, d = np.stack([q[:, 0], far + self.yb, q[:, 1]], 1), np.tile([0.0, -1, 0], (n, 1))
        return self.sinar(o, d, dalam)

    def garis(self, view, pts, r=0.03, ds=0.018, tutup=False):
        return self.pandang(view, lunakkan(pts, r, ds, tutup))

    def ke_peta(self, peta, p):
        if peta == "l":
            return np.stack([p[:, 1], np.arctan2(p[:, 0], p[:, 2] - self.Z0) * 0.85], 1)
        if peta == "d":
            return np.stack([np.arctan2(p[:, 0], p[:, 1] - self.yd) * 0.9, p[:, 2]], 1)
        return np.stack([np.arctan2(p[:, 0], self.yb - p[:, 1]) * 0.9, p[:, 2]], 1)

    def dari_peta(self, peta, q, dalam=0.0):
        n, zero = len(q), np.zeros(len(q))
        if peta == "l":
            a = q[:, 1] / 0.85
            o, d = np.stack([zero, q[:, 0], zero + self.Z0], 1), np.stack([np.sin(a), zero, np.cos(a)], 1)
        else:
            a, s = q[:, 0] / 0.9, 1.0 if peta == "d" else -1.0
            o, d = np.stack([zero, zero + (self.yd if s > 0 else self.yb), q[:, 1]], 1), np.stack([np.sin(a), s * np.cos(a), zero], 1)
        return self.sinar(o, d, dalam)

    def isi(self, peta, luar, lubang=(), h=0.045, dalam=0.0, patah=(), lukis=()):
        """Fills the space between closed lines on the body with triangles. patah: lines along which the sheet is folded.
        lukis: closed lines whose inside gets another colour; the last thing returned says for each triangle which one it lies in, or -1."""
        L = [self.ke_peta(peta, p) for p in (luar, *lubang)]
        lo, hi = L[0].min(0), L[0].max(0)
        gx, gy = np.meshgrid(np.arange(lo[0], hi[0] + h, h), np.arange(lo[1], hi[1] + h, h * 0.87))
        gx = gx + (np.arange(len(gx)) % 2)[:, None] * h / 2
        q = np.stack([gx.ravel(), gy.ravel()], 1)
        ok = di_dalam(q, L[0])
        for l in L[1:]:
            ok &= ~di_dalam(q, l)
        q = q[ok]
        ok = np.ones(len(q), bool)
        for l in L:
            ok &= jarak_garis(q, l) > 0.55 * h
        q = q[ok]
        P, E = [], []
        n = 0
        for l in L:
            P.append(l)
            E += [(n + i, n + (i + 1) % len(l)) for i in range(len(l))]
            n += len(l)
        for l in (*patah, *(np.concatenate([l, l[:1]]) for l in lukis)):
            m = self.ke_peta(peta, l)
            ok = di_dalam(m, L[0])
            for k in L[1:]:
                ok &= ~di_dalam(m, k)
            m = m[ok]
            for k in L:
                m = m[jarak_garis(m, k) > 0.012] if len(m) else m
            if len(m) < 2:
                continue
            q = q[np.sqrt(((q[:, None] - m[None]) ** 2).sum(-1)).min(1) > 0.4 * h] if len(q) else q
            P.append(m)
            E += [(n + i, n + i + 1) for i in range(len(m) - 1) if np.linalg.norm(m[i + 1] - m[i]) < 0.06]
            n += len(m)
        P.append(q)
        P = np.concatenate(P)
        v, _, f, *_ = delaunay_2d_cdt([tuple(p) for p in P], E, [], 0, 1e-7)
        v = np.array([tuple(p) for p in v])
        f = np.array([t for t in f if len(t) == 3])
        c = v[f].mean(1)
        ok = di_dalam(c, L[0])
        for l in L[1:]:
            ok &= ~di_dalam(c, l)
        f = f[ok]
        used, inv = np.unique(f, return_inverse=True)
        v, f = v[used], inv.reshape(-1, 3)
        p = self.dari_peta(peta, v, dalam)
        c, w = v[f].mean(1), np.full(len(f), -1)
        for k, l in enumerate(lukis):
            w[di_dalam(c, self.ke_peta(peta, l))] = k
        return p, self.normal(p), f, w

    def panel(self, J, peta, luar, lubang=(), jenis=CAT, bagian=BODI, celah=0.0022, tebal=0.016, h=0.045, patah=(), dalam=0.0, bibir=True, lukis=()):
        """One panel: the sheet, its rounded edge and the fold inward behind it. Every edge stays back half a gap from the line it shares with its neighbour.
        lukis: (closed line, material) pairs painted on it."""
        warna = lambda w: jenis if w < 0 else lukis[w][1]
        loops = [(luar, 1.0)] + [(l, -1.0) for l in lubang]
        dekat, rings = [], []
        for l, arah in loops:
            n = self.normal(l)
            t = np.roll(l, -1, 0) - np.roll(l, 1, 0)
            t = satuan(np.cross(n, satuan(t)))
            m = self.ke_peta(peta, l + t * 0.004)
            dalam_ = di_dalam(m, self.ke_peta(peta, l))
            s = np.sign(dalam_.mean() - 0.5) * arah
            t = t * s
            dekat.append(l + t * (celah + (0.003 if bibir else 0.0)))
            rings.append((l, n, t))
        v, n, f, w = self.isi(peta, dekat[0], dekat[1:], h, dalam, patah, [l for l, _ in lukis])
        for k in np.unique(w):
            u, inv = np.unique(f[w == k], return_inverse=True)
            J.tambah(v[u], n[u], inv.reshape(-1, 3), warna(k), bagian)
        if not bibir:
            return
        for l, n, t in rings:
            m = len(l)
            a = l + t * (celah + 0.003) - n * dalam
            b = l + t * celah - n * (dalam + 0.0014)
            c = l + t * celah - n * (dalam + tebal)
            V = np.concatenate([a, b, b, c])
            N = np.concatenate([n, satuan(n * 0.8 - t), -t, -t])
            i = np.arange(m)
            j = (i + 1) % m
            T = []
            for q in (0, 2 * m):
                T += [np.stack([q + i, q + j, q + m + i], 1), np.stack([q + j, q + m + j, q + m + i], 1)]
            T = np.concatenate(T)
            w = np.full(m, -1)
            for k, (q, _) in enumerate(lukis):
                w[di_dalam(self.ke_peta(peta, l), self.ke_peta(peta, q))] = k
            w = w[T[:, 0] % m]
            for k in np.unique(w):
                u, inv = np.unique(T[w == k], return_inverse=True)
                # uv 1: turned in at the edge, where the shader lets nothing shine
                J.tambah(V[u], N[u], inv.reshape(-1, 3), warna(k), bagian, np.stack([u >= m, 0 * u], 1).astype(float))


# ---------- solids
def pipa(J, P, r, jenis, bagian=BODI, seg=8, tutup=False, pipih=1.0, atas=(0, 0, 1)):
    """A round bar along a line. pipih: how flat it is, measured along the direction `atas`."""
    P = np.asarray(P, float)
    n = len(P)
    t = satuan((np.roll(P, -1, 0) - np.roll(P, 1, 0)) if tutup else np.gradient(P, axis=0))
    up = np.asarray(atas, float)
    s = satuan(np.cross(t, up))
    w = np.cross(s, t)
    r = np.broadcast_to(np.asarray(r, float), (n,))
    a = np.arange(seg) / seg * 2 * np.pi
    ca, sa = np.cos(a), np.sin(a)
    V = P[:, None] + r[:, None, None] * (ca[None, :, None] * s[:, None] + pipih * sa[None, :, None] * w[:, None])
    N = pipih * ca[None, :, None] * s[:, None] + sa[None, :, None] * w[:, None]
    m = n if tutup else n - 1
    i, j = np.meshgrid(np.arange(m), np.arange(seg), indexing="ij")
    i, j = i.ravel(), j.ravel()
    q = lambda i, j: (i % n) * seg + j % seg
    T = np.concatenate([np.stack([q(i, j), q(i + 1, j), q(i + 1, j + 1)], 1), np.stack([q(i, j), q(i + 1, j + 1), q(i, j + 1)], 1)])
    J.tambah(V.reshape(-1, 3), N.reshape(-1, 3), T, jenis, bagian)
    if not tutup:
        for k, s_ in ((0, -1.0), (n - 1, 1.0)):
            c = np.concatenate([[P[k]], V[k]])
            J.tambah(c, np.tile(t[k] * s_, (seg + 1, 1)), [(0, 1 + j, 1 + (j + 1) % seg) for j in range(seg)], jenis, bagian)


def balok(J, pusat, ukuran, jenis, bagian=BODI, r=0.02, n=5, putar=None, ubah=None):
    """A box with round edges. ubah: bends its points (N x 3, from -1 to 1 along each side, and in metres) before it is set down."""
    s = np.asarray(ukuran, float) / 2
    r = min(r, s.min() * 0.999)
    g = np.linspace(-1, 1, n + 1)
    V, T = [], []
    k = 0
    for ax in range(3):
        for sg in (-1.0, 1.0):
            a, b = np.meshgrid(g, g, indexing="ij")
            p = np.zeros((a.size, 3))
            p[:, ax] = sg
            p[:, (ax + 1) % 3], p[:, (ax + 2) % 3] = a.ravel(), b.ravel()
            V.append(p)
            i, j = np.meshgrid(np.arange(n), np.arange(n), indexing="ij")
            i, j = i.ravel(), j.ravel()
            w = lambda i, j: k + i * (n + 1) + j
            T += [np.stack([w(i, j), w(i + 1, j), w(i + 1, j + 1)], 1), np.stack([w(i, j), w(i + 1, j + 1), w(i, j + 1)], 1)]
            k += (n + 1) ** 2
    U = np.concatenate(V)
    # corners gather where the rounding is
    in_ = s - r
    w = np.sign(U) * np.where(np.abs(U) > 1 - 2 / n, 1, np.abs(U) / max(1 - 2 / n, 1e-9)) * in_
    d = U * s - w
    e = satuan(np.where(np.abs(U) > 1 - 2 / n, np.sign(U) * np.maximum((np.abs(U) - (1 - 2 / n)) / (2 / n), 0), 0) + 1e-9 * U)
    p = w + e * r
    if ubah:
        f = lambda q: ubah(q / s, q)
        h = 1e-3
        J_ = np.stack([(f(p + np.eye(3)[c] * h) - f(p - np.eye(3)[c] * h)) / (2 * h) for c in range(3)], 2)
        e = satuan(np.einsum("nij,nj->ni", np.linalg.inv(J_).transpose(0, 2, 1), e))
        p = f(p)
    if putar is not None:
        R = np.asarray(putar)
        p, e = p @ R.T, e @ R.T
    J.tambah(p + np.asarray(pusat), e, np.concatenate(T), jenis, bagian)


def putar_x(a):
    c, s = np.cos(a), np.sin(a)
    return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])


def putar_z(a):
    c, s = np.cos(a), np.sin(a)
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])


def bubut(J, prof, jenis, bagian=BODI, seg=48, pusat=(0, 0, 0), sumbu="x", arah=1.0, uv=None):
    """A profile (along the axle, radius) turned round an axle."""
    p = np.asarray(prof, float)
    d = np.gradient(p, axis=0)
    # a sharp corner has two normals
    pts, nor = [], []
    for a, b in zip(p, p[1:]):
        t = satuan(b - a)
        pts.append((a, b))
        nor.append(np.array([-t[1], t[0]]))
    V2, N2, seglist = [], [], []
    for i, ((a, b), n) in enumerate(zip(pts, nor)):
        na = satuan(n + nor[i - 1]) if i > 0 and n @ nor[i - 1] > 0.6 else n
        nb = satuan(n + nor[i + 1]) if i + 1 < len(nor) and n @ nor[i + 1] > 0.6 else n
        k = len(V2)
        V2 += [a, b]
        N2 += [na, nb]
        seglist.append((k, k + 1))
    V2, N2 = np.array(V2), np.array(N2)
    a = np.arange(seg + 1) / seg * 2 * np.pi
    m = len(V2)
    X = np.repeat(V2[:, 0], seg + 1) * arah
    R = np.repeat(V2[:, 1], seg + 1)
    A = np.tile(a, m)
    NX, NR = np.repeat(N2[:, 0], seg + 1) * arah, np.repeat(N2[:, 1], seg + 1)
    if sumbu == "x":
        V = np.stack([X, R * np.cos(A), R * np.sin(A)], 1)
        N = np.stack([NX, NR * np.cos(A), NR * np.sin(A)], 1)
    else:
        V = np.stack([R * np.cos(A), X, R * np.sin(A)], 1)
        N = np.stack([NR * np.cos(A), NX, NR * np.sin(A)], 1)
    T = []
    j = np.arange(seg)
    for p0, p1 in seglist:
        a0, a1 = p0 * (seg + 1) + j, p1 * (seg + 1) + j
        T += [np.stack([a0, a1, a1 + 1], 1), np.stack([a0, a1 + 1, a0 + 1], 1)]
    J.tambah(V + np.asarray(pusat), N, np.concatenate(T), jenis, bagian, None if uv is None else np.tile(uv, (len(V), 1)))
