"""What both cars have in common: how the drawing becomes a body, its panels, windows, lamps, wheels and cabin. A car is a table of numbers (mpv.py, hatch.py)."""
from alat import *


def lengkung(yc, zc, r, a0, a1, n=None):
    """Part of a wheel arch, angles in degrees from straight ahead, upward."""
    a = np.radians(np.linspace(a0, a1, n or int(abs(a1 - a0) / 3.2) + 2))
    return [(yc + r * np.cos(q), zc + r * np.sin(q), 0.0) for q in a]


def cermin(p):
    return p * np.array([-1.0, 1, 1])


def sambung(*l):
    """Lines that follow each other, as one closed line without double points."""
    o = np.concatenate(l)
    keep = np.linalg.norm(o - np.roll(o, 1, 0), axis=1) > 0.004
    return o[keep]


class Mobil:
    def __init__(self, C):
        self.C = C
        K = {k: Kurva(*v) if isinstance(v, tuple) else Kurva(v) for k, v in C["kurva"].items()}
        self.K = K
        yc, zr = C["as"], C["roda"]

        def lebar(y, z):
            b = K["sabuk"](y)
            t = (z - C["bawah"]) / (b - C["bawah"])
            x = K["lebar"](y) * K["penampang"](np.minimum(t, 1.0))
            dz = np.maximum(z - b, 0.0)
            x = x - sst(0, 0.02, dz) * 0.006 - K["ciut"](y) * sst(0, 0.12, dz) - C["miring"][0] * dz - C["miring"][1] * dz * dz
            for line, amp, up, dn in C["lipat"]:
                s = z - K[line](y)
                x = x + amp * K[line + "_a"](y) * np.exp(-np.sqrt(s * s + 0.0025**2) / np.where(s > 0, up, dn))
            for c in (yc, -yc):
                q = np.hypot(y - c, z - zr)
                x = x + C["bibir"] * np.exp(-(((q - C["busur"] - 0.012) / 0.05) ** 2)) * (1 - sst(0.72, 0.92, z))
            return x

        def f(x, y, z):
            ax = np.abs(x)
            a = ax - lebar(y, z)
            pt = K["atas"](y) - K["mahkota"](y) * x * x
            for q, amp, w in C["kap"]:
                s = ax - np.interp(y, q[0], q[1])
                pt = pt + amp * np.exp(-np.sqrt(s * s + 0.004**2) / np.where(s > 0, w[1], w[0])) * sst(C["kaca_y"], C["kaca_y"] + 0.12, y)
            sl = K["atas"].turun(y)
            b = (z - pt) / np.sqrt(1 + sl * sl)
            fr, re = K["muka"](z) + K["muka_x"](ax), K["buntut"](z) + K["buntut_x"](ax)
            c = (y - fr) / np.sqrt(1 + K["muka"].turun(z) ** 2)
            d = (re - y) / np.sqrt(1 + K["buntut"].turun(z) ** 2)
            o = bulat(a, b, K["r_atas"](y))
            o = bulat(o, c, K["r_muka"](z))
            o = bulat(o, d, K["r_buntut"](z))
            return bulat(o, C["bawah"] - 0.012 - z, 0.02, 2.0)

        self.B = Badan(f, C["yd"], C["yb"])
        self.f = f

    # ---------- wheels, the same pair of drawings four times
    def roda(self, J, halus):
        C = self.C
        R, rr, w = C["roda"], C["velg"], C["ban"] / 2
        seg = 64 if halus else 22
        side = R - rr
        ban = [(-w + 0.014, rr - 0.004), (-w - 0.002, rr + 0.12 * side), (-w - 0.006, rr + 0.38 * side), (-w - 0.004, rr + 0.62 * side), (-w + 0.006, rr + 0.83 * side), (-w + 0.02, R - 0.006), (-w * 0.5, R - 0.001), (0, R),
               (w * 0.5, R - 0.001), (w - 0.02, R - 0.006), (w - 0.006, rr + 0.83 * side), (w + 0.004, rr + 0.62 * side), (w + 0.006, rr + 0.38 * side), (w + 0.002, rr + 0.12 * side), (w - 0.014, rr - 0.004)]
        if not halus:
            ban = ban[1::2]
        for b, sx, sy in ((FL, -1, 1), (FR, 1, 1), (RL, -1, -1), (RR, 1, -1)):
            o = (sx * C["jejak"], sy * C["as"], R)
            bubut(J, ban, BAN, b, seg, o, "x", sx)
            # barrel of the rim, seen between the spokes
            bubut(J, [(w - 0.010, rr + 0.002), (w - 0.016, rr - 0.012), (w - 0.05, rr - 0.022), (-w + 0.02, rr - 0.03)], VELG, b, seg, o, "x", sx, uv=(0.4, 0))
            self.jari(J, b, o, sx, halus)
            # brake behind it
            bubut(J, [(0.012, 0.045), (0.012, C["cakram"]), (-0.006, C["cakram"]), (-0.006, 0.045)], REM, b, 40 if halus else 14, o, "x", sx)
            if halus:
                a = np.radians(np.linspace(20, 75, 8)) if sy > 0 else np.radians(np.linspace(105, 160, 8))
                q = C["cakram"] - 0.022
                pipa(J, [(o[0] + sx * 0.003, o[1] + q * np.cos(t), o[2] + q * np.sin(t)) for t in a], 0.028, KOLONG, b, 8, atas=(1, 0, 0))

    def jari(self, J, b, o, sx, halus):
        """The face of the rim: a dish with openings cut in it, each edge folded back."""
        C = self.C
        rr = C["velg"] - 0.013
        n, gap, bentuk = C["jari"]
        w = C["ban"] / 2
        muka = Kurva([(0, w - 0.030), (0.03, w - 0.028), (0.06, w - 0.034), (rr * 0.6, w - 0.030), (rr * 0.9, w - 0.018), (rr, w - 0.016)], 0.006)
        seg = 72 if halus else 24
        a = np.arange(seg) / seg * 2 * np.pi
        L = [np.stack([rr * np.cos(a), rr * np.sin(a)], 1)]
        for i in range(n):
            t = 2 * np.pi * (i + 0.5) / n
            for q in bentuk:
                l = lunakkan([(r * np.cos(t + s), r * np.sin(t + s), k) for r, s, k in [(m[0] * rr, m[1], m[2]) for m in q]], 0.01, 0.011 if halus else 0.03, True)
                L.append(l)
        P = np.concatenate(L)
        E, k = [], 0
        for l in L:
            E += [(k + i, k + (i + 1) % len(l)) for i in range(len(l))]
            k += len(l)
        if halus:
            g = np.arange(-rr, rr, 0.016)
            q = np.stack(np.meshgrid(g, g), -1).reshape(-1, 2)
            q = q[np.hypot(q[:, 0], q[:, 1]) < rr - 0.008]
            for l in L[1:]:
                q = q[~di_dalam(q, l)]
                q = q[jarak_garis(q, l) > 0.006]
            P = np.concatenate([P, q])
        v, _, f, *_ = delaunay_2d_cdt([tuple(p) for p in P], E, [], 0, 1e-7)
        v = np.array([tuple(p) for p in v])
        f = np.array([t for t in f if len(t) == 3])
        c = v[f].mean(1)
        ok = di_dalam(c, L[0])
        for l in L[1:]:
            ok &= ~di_dalam(c, l)
        f = f[ok]
        r = np.hypot(v[:, 0], v[:, 1])
        d = muka.turun(r, 0.002)
        k = np.maximum(r, 1e-4)
        N = np.stack([np.ones(len(v)) * sx, -d * v[:, 0] / k, -d * v[:, 1] / k], 1)
        at = lambda q, dx: np.stack([o[0] + sx * (muka(np.hypot(q[:, 0], q[:, 1])) - dx), o[1] + q[:, 0], o[2] + q[:, 1]], 1)
        J.tambah(at(v, 0), N, f, VELG, b, np.tile((1.0, 0), (len(v), 1)))
        for l in L[1:]:
            m = len(l)
            t = np.roll(l, -1, 0) - np.roll(l, 1, 0)
            t = satuan(np.stack([t[:, 1], -t[:, 0]], 1))
            t = t * np.sign(((l - l.mean(0)) * t).sum(1).mean()) * -1
            nn = np.stack([np.zeros(m), t[:, 0], t[:, 1]], 1)
            V = np.concatenate([at(l, 0), at(l + t * 0.004, 0.028)])
            i = np.arange(m)
            j = (i + 1) % m
            J.tambah(V, np.concatenate([nn, nn]), np.concatenate([np.stack([i, j, m + i], 1), np.stack([j, m + j, m + i], 1)]), VELG, b, np.tile((0.3, 0), (2 * m, 1)))
        x = o[0] + sx * (w - 0.024)
        bubut(J, [(0.0, 0.026), (0.006, 0.024), (0.008, 0.0005)], PIANO, b, 24 if halus else 10, (x, o[1], o[2]), "x", sx)
        if halus:
            for i in range(C["baut"]):
                t = 2 * np.pi * (i + 0.5) / C["baut"]
                bubut(J, [(0.0, 0.009), (0.007, 0.008), (0.008, 0.0005)], KROM, b, 8, (x - sx * 0.006, o[1] + 0.05 * np.cos(t), o[2] + 0.05 * np.sin(t)), "x", sx)

    # ---------- wells, floor, exhaust
    def kolong(self, J, halus):
        C = self.C
        yc, zr, r = C["as"], C["roda"], C["busur"] + 0.012
        a = np.radians(np.linspace(-14, 194, 26 if halus else 12))
        for s in (-1, 1):
            for c in (yc, -yc):
                x0, x1 = s * (self.K["lebar"](c) - 0.035), s * 0.50
                V, N = [], []
                for x in (x0, x1):
                    for t in a:
                        V.append((x, c + r * np.cos(t), zr + r * np.sin(t)))
                        N.append((0, -np.cos(t), -np.sin(t)))
                m = len(a)
                T = [(i, i + 1, m + i) for i in range(m - 1)] + [(i + 1, m + i + 1, m + i) for i in range(m - 1)]
                J.tambah(V, N, T, KOLONG)
                V = [(x1, c, zr)] + [(x1, c + r * np.cos(t), zr + r * np.sin(t)) for t in a]
                J.tambah(V, np.tile((s, 0, 0), (len(V), 1)), [(0, i + 1, i + 2) for i in range(m - 1)], KOLONG)
        yf, yb, z = C["yf"] - 0.2, C["yr"] + 0.14, C["bawah"] + 0.012
        for x0, x1, y0, y1 in ((-0.52, 0.52, yb, yf), (-0.78, -0.5, -yc + r, yc - r), (0.5, 0.78, -yc + r, yc - r)):
            J.tambah([(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], np.tile((0, 0, -1), (4, 1)), [(0, 1, 2), (0, 2, 3)], KOLONG)
        x = C["knalpot"]
        pipa(J, [(x, C["yr"] + 0.5, z - 0.02), (x, C["yr"] + 0.12, z - 0.015), (x, C["yr"] + 0.03, z - 0.012)], 0.022, KROM, seg=12 if halus else 6)

    # ---------- what a blow lays bare: beams behind the bumpers, radiator, engine
    def ruang_mesin(self, J, halus):
        C = self.C
        atas, yf, yr, zb = self.K["atas"], C["yf"], C["yr"], C["bawah"]
        n = 3 if halus else 2

        def kotak(p, s, cerah, r=0.012, sirip=0.0, n=n):
            balok(J, p, s, MESIN, BODI, r, n)
            J.uv[-1][:] = (cerah, sirip)

        # beams, and the boxes that carry them
        kotak((0, yf - 0.115, 0.49), (1.20, 0.055, 0.115), 1.0, n=n * 2)
        kotak((0, yr + 0.105, 0.49), (1.16, 0.050, 0.115), 1.0)
        zt = float(atas(yf - 0.24)) - 0.075
        # radiator in its frame, the bar the bonnet locks on
        kotak((0, yf - 0.235, (zb + 0.09 + zt) / 2), (0.80, 0.045, zt - zb - 0.09), 0.45, 0.006, 1.0, n * 2)
        kotak((0, yf - 0.245, zt), (1.26, 0.050, 0.045), 1.0, n=n * 2)
        # the panel under the tailgate
        kotak((0, yr + 0.165, (zb + 0.65) / 2 + 0.01), (1.40, 0.016, 0.63 - zb), 0.8, 0.007)
        if not halus:
            return
        for s in (-1, 1):
            kotak((s * 0.46, yf - 0.205, 0.49), (0.075, 0.150, 0.095), 1.0)
            kotak((s * 0.445, yf - 0.255, (zb + zt) / 2), (0.075, 0.050, zt - zb), 0.9)
            kotak((s * 0.44, yr + 0.140, 0.49), (0.075, 0.050, 0.095), 1.0)
        # wall to the cabin, engine under its cover, battery, bottle of water
        yw, ym = C["as"] - 0.20, C["as"] + 0.20
        za = float(atas(ym)) - 0.115
        kotak((0, yw, (zb + 0.92) / 2), (1.30, 0.020, 0.90 - zb), 0.22)
        kotak((-0.04, ym, (zb + za) / 2), (0.56, 0.33, za - zb - 0.08), 0.62, 0.03)
        kotak((-0.04, ym + 0.01, za - 0.03), (0.60, 0.36, 0.060), 0.08, 0.025)
        for x in (-0.22, -0.10, 0.02, 0.14):
            kotak((x, ym + 0.01, za + 0.002), (0.035, 0.26, 0.016), 0.16, 0.007)
        kotak((0.42, ym - 0.02, za - 0.10), (0.17, 0.22, 0.17), 0.10, 0.008)
        for y in (-0.09, 0.05):
            kotak((0.42, ym + y, za - 0.006), (0.030, 0.030, 0.022), 1.0, 0.005)
        kotak((-0.46, ym - 0.03, za - 0.10), (0.13, 0.20, 0.16), 1.6, 0.03)
        # the hose from the radiator to the engine
        a, b, c = (np.array(q) for q in ((0.20, yf - 0.25, zt - 0.06), (0.27, (yf + ym) / 2, zt), (0.16, ym + 0.15, za - 0.07)))
        t = np.linspace(0, 1, 10)[:, None]
        pipa(J, a * (1 - t) ** 2 + b * 2 * t * (1 - t) + c * t * t, 0.022, HITAM, BODI, 10)

    # ---------- lamps, grilles and other things let into the body
    def bak(self, J, peta, loop, dalam, jenis, bagian, h=0.08, dinding=None):
        """A tray behind an opening: walls and a floor so deep under the skin."""
        B = self.B
        n = B.normal(loop)
        q = loop - n * dalam
        t = satuan(loop.mean(0) - loop)
        m = len(loop)
        i = np.arange(m)
        j = (i + 1) % m
        J.tambah(np.concatenate([loop, q]), np.concatenate([t, t]), np.concatenate([np.stack([i, j, m + i], 1), np.stack([j, m + j, m + i], 1)]), dinding if dinding is not None else jenis, bagian)
        B.panel(J, peta, loop, jenis=jenis, bagian=bagian, h=h, dalam=dalam, bibir=False)

    def garis_dalam(self, view, pts, dalam, r=0.02, ds=0.02):
        return self.B.pandang(view, lunakkan(pts, r, ds), dalam)

    def bilah(self, J, loop, zs, r, dalam, jenis, bagian, pipih=0.5, seg=6, langkah=0.05):
        """Bars across an opening in the nose."""
        for k, z in enumerate(zs):
            a, b = loop, np.roll(loop, -1, 0)
            c = (a[:, 2] > z) != (b[:, 2] > z)
            t = (z - a[c, 2]) / (b[c, 2] - a[c, 2])
            x = a[c, 0] + t * (b[c, 0] - a[c, 0])
            if len(x) < 2:
                continue
            x0, x1 = x.min(), x.max()
            n = max(2, int((x1 - x0) / langkah) + 1)
            xs = np.linspace(x0, x1, n)
            pipa(J, self.B.pandang("d", np.stack([xs, np.full(n, z)], 1), dalam), r, jenis[k] if isinstance(jenis, (list, tuple)) else jenis, bagian, seg, pipih=pipih)

    def proyektor(self, J, p, r, bagian, halus, arah=(0, 1, 0)):
        """A round lamp looking ahead: a chrome cup with a lens in it."""
        s = 28 if halus else 10
        bubut(J, [(-0.02, r * 1.02), (0.012, r * 1.16), (0.014, r * 1.05), (-0.004, r * 0.92)], KROM, bagian, s, p, "y")
        bubut(J, [(-0.004, r * 0.92), (0.008, r * 0.7), (0.013, r * 0.35), (0.0145, 0.0004)], LAMPU_D, bagian, s, p, "y")

    def cekung(self, y, z, s, n=16):
        """The dark hollow behind a door handle."""
        a = np.linspace(0, 2 * np.pi, n, endpoint=False)
        p = self.B.pandang("s", np.stack([y + 0.062 * np.cos(a), z - 0.004 + 0.026 * np.sin(a)], 1))
        return p if s > 0 else cermin(p)

    def gagang(self, J, y, z, s, bagian, jenis, halus):
        """A door handle."""
        B = self.B
        m = (lambda p: p) if s > 0 else cermin
        t = np.linspace(-1, 1, 9 if halus else 4)
        p = B.pandang("s", np.stack([y + 0.098 * t, z + 0 * t], 1))
        n = B.normal(p)
        p = p + n * (0.030 * (1 - np.abs(t) ** 5) - 0.004)[:, None]
        pipa(J, m(p), 0.0125, jenis, bagian, 8 if halus else 5, pipih=0.62, atas=(s, 0, 0))

    def spion(self, J, s, halus, warna=CAT):
        C = self.C
        y, z = C["spion"]
        b = SPION_R if s > 0 else SPION_L
        x = float(self.B.pandang("s", [(y, z)])[0, 0])
        o = np.array([s * (x + 0.135), y - 0.005, z + 0.055])
        n = 6 if halus else 3

        def bentuk(u, q):
            q = q.copy()
            q[:, 1] = q[:, 1] * (1 - 0.18 * (u[:, 0] * s + 1) / 2) - 0.035 * ((u[:, 0] * s + 1) / 2) ** 2
            q[:, 1] += np.where(u[:, 1] > 0, 0.018 * (1 - u[:, 2] ** 2) * (1 - 0.6 * u[:, 0] ** 2), 0)
            q[:, 2] *= 1 - 0.16 * (u[:, 0] * s + 1) / 2
            return q

        balok(J, o, (0.215, 0.085, 0.145), warna, b, 0.036, n, ubah=bentuk)
        balok(J, o + (0, -0.043, 0), (0.192, 0.012, 0.122), HITAM, b, 0.005, 3, ubah=lambda u, q: q * np.stack([np.ones(len(q)), np.ones(len(q)), 1 - 0.16 * (u[:, 0] * s + 1) / 2], 1) + np.stack([0 * u[:, 0], -0.035 * ((u[:, 0] * s + 1) / 2) ** 2 + 0.0, 0 * u[:, 0]], 1))
        w = np.array([(-0.088, -0.052), (0.088, -0.045), (0.088, 0.045), (-0.088, 0.052)])
        V = [o + (s * a, -0.0505 - 0.035 * ((a / 0.107 + 1) / 2) ** 2, c) for a, c in w]
        J.tambah(V, np.tile((0.0, -1, 0), (4, 1)), [(0, 1, 2), (0, 2, 3)], CERMIN, b)
        pipa(J, [(s * (x - 0.02), y + 0.01, z - 0.005), (s * (x + 0.03), y + 0.004, z + 0.006), (s * (x + 0.07), y, z + 0.022)], [0.034, 0.026, 0.024], HITAM, b, 10 if halus else 5, pipih=0.7, atas=(0, 1, 0))

    def pelat(self, J, p, miring, bagian, muka):
        """A number plate on its holder. muka: 1 looks ahead, -1 back."""
        w, h = 0.215, 0.0675
        R = putar_x(miring)
        balok(J, p, (2 * w + 0.018, 0.012, 2 * h + 0.018), HITAM, bagian, 0.004, 2, putar=R)
        q = np.array([(-w, 0, h), (w, 0, h), (w, 0, -h), (-w, 0, -h)]) + (0, muka * 0.0068, 0)
        uv = np.array([(0, 0), (1, 0), (1, 1), (0, 1)], float)
        if muka > 0:
            uv[:, 0] = 1 - uv[:, 0]
        J.tambah(q @ R.T + p, np.tile(np.array([0, muka, 0.0]) @ R.T, (4, 1)), [(0, 1, 2), (0, 2, 3)], PELAT, bagian, uv)

    def wiper(self, J, a, b, bagian=BODI, view="a"):
        """An arm from its axle a to the middle of the blade, and the blade across b."""
        B = self.B
        p = lambda q, d: B.pandang(view, q, -d)
        m = (np.array(b[0]) + np.array(b[1])) / 2
        pipa(J, p(np.linspace(a, m, 5), 0.022), [0.010, 0.007, 0.006, 0.005, 0.005], HITAM, bagian, 6, pipih=0.7)
        pipa(J, p(np.linspace(b[0], b[1], 9), 0.010), 0.0052, HITAM, bagian, 5)

    # ---------- the cabin
    def kursi(self, J, x, y, z, lebar, halus, kepala=(0.0,), punggung=0.62, miring=0.34):
        """A seat: cushion, back and head rests. x, y, z: the middle of the hollow where one sits."""
        n = 5 if halus else 2
        w = lebar / 2

        def alas(u, q):
            q = q.copy()
            q[:, 2] += 0.022 * np.abs(u[:, 0]) ** 6 * (u[:, 2] > 0) + 0.035 * sst(-0.2, 1.0, u[:, 1]) - 0.03 * sst(0.7, 1.0, u[:, 1])
            return q

        balok(J, (x, y + 0.20, z - 0.075), (2 * w, 0.52, 0.15), JOK, BODI, 0.05, n, putar=putar_x(0.10), ubah=alas)

        def sandar(u, q):
            q = q.copy()
            t = (u[:, 2] + 1) / 2
            q[:, 0] *= 1 - 0.13 * t**2 if lebar < 0.8 else 1 - 0.02 * t
            q[:, 1] += (0.045 * np.abs(u[:, 0]) ** 6 * (lebar < 0.8) - 0.012) * (u[:, 1] > 0) * (1 - t * 0.7)
            q[:, 1] += 0.03 * np.sin(t * np.pi) ** 2
            return q

        R = putar_x(miring)
        balok(J, np.array([x, y - 0.115, z]) + R @ np.array([0, 0, punggung / 2 - 0.03]), (2 * w, 0.13, punggung), JOK, BODI, 0.05, n, putar=R, ubah=sandar)
        for k in kepala:
            c = np.array([x + k, y - 0.115, z]) + R @ np.array([0, 0.0, punggung + 0.105])
            balok(J, c, (0.26, 0.095, 0.17), JOK, BODI, 0.042, n, putar=R, ubah=lambda u, q: q * np.stack([1 - 0.14 * u[:, 2] ** 2, np.ones(len(q)), np.ones(len(q))], 1))
            for s in (-0.055, 0.055):
                pipa(J, [c + R @ np.array([s, 0, -0.15]), c + R @ np.array([s, 0, -0.06])], 0.006, KROM, BODI, 6)

    def kabin(self, J, halus):
        C = self.C
        G = C["kabin"]
        n = 5 if halus else 2
        lb = G["lebar"]
        yd, zd = G["dasbor"]
        # floor, bulkhead and the wall behind the last row
        z = C["bawah"] + 0.07
        for q, nn, k in (
            ([(-lb, C["yr"] + 0.16, z), (lb, C["yr"] + 0.16, z), (lb, yd + 0.30, z), (-lb, yd + 0.30, z)], (0, 0, 1), KARPET),
            ([(-lb, yd + 0.30, z), (lb, yd + 0.30, z), (lb, yd + 0.30, zd - 0.02), (-lb, yd + 0.30, zd - 0.02)], (0, -1, 0), KARPET),
        ):
            J.tambah(q, np.tile(nn, (4, 1)), [(0, 1, 2), (0, 2, 3)], k)

        def dasbor(u, q):
            q = q.copy()
            q[:, 1] += -0.05 * (u[:, 2] < 0.2) * sst(0.2, -0.6, u[:, 2]) * (u[:, 1] < 0) * -1.6
            q[:, 1] += 0.05 * u[:, 0] ** 2 * (u[:, 1] < 0)
            q[:, 2] += 0.012 * (1 - u[:, 0] ** 2)
            return q

        balok(J, (0, yd + 0.17, zd - 0.15), (2 * lb - 0.03, 0.42, 0.30), TRIM, BODI, 0.045, n + 2, ubah=dasbor)
        x = G["supir"]
        ys, zs = G["stir"]
        balok(J, (x, yd + 0.02, zd + 0.022), (0.36, 0.17, 0.085), TRIM, BODI, 0.035, n, ubah=lambda u, q: q + np.stack([0 * u[:, 0], 0.03 * u[:, 0] ** 2, -0.03 * u[:, 0] ** 2], 1))
        J.tambah([(x - 0.135, yd - 0.056, zd - 0.022), (x + 0.135, yd - 0.056, zd - 0.022), (x + 0.125, yd - 0.030, zd + 0.047), (x - 0.125, yd - 0.030, zd + 0.047)], np.tile((0, -0.93, 0.36), (4, 1)), [(0, 1, 2), (0, 2, 3)], JARUM, BODI, [(0, 1), (1, 1), (1, 0), (0, 0)])
        balok(J, (0, yd - 0.035, zd + 0.045), (0.235, 0.018, 0.145), PIANO, BODI, 0.006, 3, putar=putar_x(-0.12))
        J.tambah([np.array([a, yd - 0.0455 + 0.12 * c, zd + 0.045 + c]) for a, c in ((-0.106, -0.062), (0.106, -0.062), (0.106, 0.062), (-0.106, 0.062))], np.tile((0, -1, 0.12), (4, 1)), [(0, 1, 2), (0, 2, 3)], JARUM, BODI, [(2, 1), (3, 1), (3, 0), (2, 0)])
        for a in (-lb + 0.13, -0.17, 0.17, lb - 0.13):
            balok(J, (a, yd - 0.030, zd - 0.055), (0.11, 0.03, 0.065), HITAM, BODI, 0.01, 3)
        # middle console with the lever
        balok(J, (0, yd - 0.16, z + 0.13), (0.19, 0.62, 0.26), TRIM, BODI, 0.03, n)
        pipa(J, [(0, yd - 0.10, z + 0.25), (0, yd - 0.125, z + 0.345)], 0.008, KROM, BODI, 8)
        balok(J, (0, yd - 0.13, z + 0.365), (0.045, 0.05, 0.055), HITAM, BODI, 0.02, 4)
        # steering wheel: it turns on its own
        R = putar_x(-G["rebah"])
        o = np.array([x, ys, zs])
        r = 0.182
        a = np.linspace(0, 2 * np.pi, 48 if halus else 16, endpoint=False)
        ring = np.stack([r * np.cos(a), np.zeros(len(a)), r * np.sin(a)], 1) @ R.T + o
        pipa(J, ring, 0.0145, SETIR, STIR, 10 if halus else 5, True, atas=R @ np.array([0, 1, 0]))
        balok(J, o + R @ np.array([0, 0.022, -0.012]), (0.155, 0.05, 0.125), SETIR, STIR, 0.024, 5 if halus else 2, putar=R)
        for q in ((-0.176, 0.0), (0.176, 0.0), (-0.03, -0.176), (0.03, -0.176)):
            pipa(J, [o + R @ np.array([q[0] * 0.35, 0.02, q[1] * 0.35]), o + R @ np.array([q[0], 0.0, q[1]])], [0.017, 0.012], SETIR, STIR, 7, pipih=0.6, atas=R @ np.array([0, 1, 0]))
        pipa(J, [o + R @ np.array([0, 0.045, 0]), o + R @ np.array([0, 0.24, -0.03])], [0.032, 0.05], HITAM, BODI, 10)
        for s in (-1, 1):
            pipa(J, [o + R @ np.array([0, 0.07, 0.01]), o + R @ np.array([s * 0.16, 0.055, 0.03])], [0.008, 0.007], HITAM, BODI, 6)
        for x_, y_, z_, w_, kepala, pg in G["kursi"]:
            self.kursi(J, x_, y_, z_, w_, halus, kepala, pg)
        # mirror
        y_, z_ = G["cermin"]
        balok(J, (0, y_, z_), (0.235, 0.028, 0.062), HITAM, BODI, 0.013, 4)
        pipa(J, [(0, y_ + 0.01, z_ + 0.02), (0, y_ + 0.012, z_ + 0.048)], 0.012, HITAM, BODI, 6)
        J.tambah([(-0.108, y_ - 0.0145, z_ - 0.025), (0.108, y_ - 0.0145, z_ - 0.025), (0.108, y_ - 0.0145, z_ + 0.025), (-0.108, y_ - 0.0145, z_ + 0.025)], np.tile((0, -1, 0.0), (4, 1)), [(0, 1, 2), (0, 2, 3)], CERMIN)
        # what lies under the bonnet
        y0 = C["as"]
        zt = float(self.K["atas"](y0 + 0.1)) - 0.10
        J.tambah([(-0.66, yd + 0.32, 0.55), (0.66, yd + 0.32, 0.55), (0.62, C["yf"] - 0.22, 0.55), (-0.62, C["yf"] - 0.22, 0.55)], np.tile((0, 0, 1), (4, 1)), [(0, 1, 2), (0, 2, 3)], KOLONG)
        for c, s, k in (((0.05, y0 + 0.06, zt - 0.16), (0.52, 0.36, 0.30), REM), ((0.05, y0 + 0.04, zt - 0.015), (0.44, 0.22, 0.05), HITAM), ((-0.47, y0 + 0.10, zt - 0.09), (0.20, 0.17, 0.18), HITAM), ((0.50, y0 + 0.16, zt - 0.07), (0.16, 0.22, 0.16), KOLONG), ((0, C["yf"] - 0.24, 0.62), (1.05, 0.05, 0.34), KOLONG)):
            balok(J, c, s, k, BODI, 0.02, 2)

    def kulit_dalam(self, J, peta, luar, lubang, bagian, halus, dalam=0.045):
        """The trim on the inner side of a panel."""
        p, n, f, _ = self.B.isi(peta, luar, lubang, 0.10 if halus else 0.2, dalam)
        J.tambah(p, -n, f, TRIM, bagian, np.stack([sst(0.98, 1.06, p[:, 2]), 0 * p[:, 2]], 1))
