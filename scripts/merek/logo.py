"""Draws the logo of Gass Nyalip as filled paths, no font and no stroke.

python scripts/merek/logo.py   writes brand/logo and src/app/logo-jalur.ts
"""
import math
from pathlib import Path


def n(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("-0", "") else s


def pita(titik, w, r):
    """The outline of a band of width w along a line of points, its corners rounded to r on the centre line."""
    h = w / 2
    kiri, kanan = [], []
    for i, (x, y) in enumerate(titik):
        if i in (0, len(titik) - 1):
            a, b = (titik[0], titik[1]) if i == 0 else (titik[-2], titik[-1])
            d = math.hypot(b[0] - a[0], b[1] - a[1])
            ux, uy = (b[0] - a[0]) / d, (b[1] - a[1]) / d
            kiri.append(("L", x + uy * h, y - ux * h))
            kanan.append(("L", x - uy * h, y + ux * h))
            continue
        a, b = titik[i - 1], titik[i + 1]
        d1, d2 = math.hypot(x - a[0], y - a[1]), math.hypot(b[0] - x, b[1] - y)
        u, v = ((x - a[0]) / d1, (y - a[1]) / d1), ((b[0] - x) / d2, (b[1] - y) / d2)
        silang = u[0] * v[1] - u[1] * v[0]
        t = r * math.tan(math.acos(max(-1, min(1, u[0] * v[0] + u[1] * v[1]))) / 2)
        p, q = (x - u[0] * t, y - u[1] * t), (x + v[0] * t, y + v[1] * t)
        for sisi, tanda in ((kiri, 1), (kanan, -1)):
            jari = r + h * (1 if silang * tanda > 0 else -1)
            sisi.append(("L", p[0] + u[1] * h * tanda, p[1] - u[0] * h * tanda))
            sisi.append(("A", q[0] + v[1] * h * tanda, q[1] - v[0] * h * tanda, max(jari, 0), silang > 0))
    out = [f"M{n(kiri[0][1])} {n(kiri[0][2])}"]
    for k in kiri[1:]:
        out.append(f"L{n(k[1])} {n(k[2])}" if k[0] == "L" else f"A{n(k[3])} {n(k[3])} 0 0 {int(k[4])} {n(k[1])} {n(k[2])}")
    balik = kanan[::-1]
    out.append(f"L{n(balik[0][1])} {n(balik[0][2])}")
    for i in range(1, len(balik)):
        dari, ke = balik[i - 1], balik[i]
        if dari[0] == "A":
            out.append(f"A{n(dari[3])} {n(dari[3])} 0 0 {int(not dari[4])} {n(ke[1])} {n(ke[2])}")
        else:
            out.append(f"L{n(ke[1])} {n(ke[2])}")
    return "".join(out) + "Z"


def kotak(x, y, w, h, r=0):
    if not r:
        return f"M{n(x)} {n(y)}H{n(x + w)}V{n(y + h)}H{n(x)}Z"
    a = f"A{n(r)} {n(r)} 0 0 1 "
    return (f"M{n(x + r)} {n(y)}H{n(x + w - r)}{a}{n(x + w)} {n(y + r)}V{n(y + h - r)}{a}{n(x + w - r)} {n(y + h)}"
            f"H{n(x + r)}{a}{n(x)} {n(y + h - r)}V{n(y + r)}{a}{n(x + r)} {n(y)}Z")


class Huruf:
    """Capitals from one band, narrow and tall like the letters painted on a road."""

    def __init__(self, tinggi, lebar, tebal, jari, sela):
        self.H, self.W, self.w, self.r, self.sela = tinggi, lebar, tebal, jari, sela

    def satu(self, c, x, y):
        H, W, w, r = self.H, self.W, self.w, self.r
        h = w / 2
        L, R, T, B, M = x + h, x + W - h, y + h, y + H - h, y + H / 2
        X, Y, C = x + W, y + H, x + W / 2
        p = lambda *t: pita(list(t), w, r)
        if c == "A":
            return [p((L, Y), (L, T), (R, T), (R, Y)), kotak(x + w - 1, y + H * .56, W - 2 * w + 2, w * .86)], W
        if c == "S":
            return [p((X, T), (L, T), (L, M), (R, M), (R, B), (x, B))], W
        if c == "N":
            d = w * 1.12
            return [kotak(x, y, w, H), kotak(X - w, y, w, H), f"M{n(x)} {n(y)}H{n(x + d)}L{n(X)} {n(Y)}H{n(X - d)}Z"], W
        if c == "Y":
            return [p((L, y), (L, y + H * .56), (R, y + H * .56), (R, y)), kotak(C - h, y + H * .56, w, H * .44)], W
        if c == "L":
            return [p((L, y), (L, B), (X, B))], W * .97
        if c == "I":
            return [kotak(x, y, w, H)], w
        if c == "P":
            return [kotak(x, y, w, H), p((L, T), (R, T), (R, y + H * .6), (L, y + H * .6))], W
        raise KeyError(c)

    def kata(self, teks, x, y):
        out, awal = [], x
        for c in teks:
            d, lebar = self.satu(c, x, y)
            out += d
            x += lebar + self.sela
        return out, x - self.sela - awal


def svg(w, h, judul, isi):
    w = math.ceil(w)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {n(w)} {n(h)}" width="{n(w)}" height="{n(h)}" role="img" aria-labelledby="t">\n'
            f'  <title id="t">{judul}</title>\n{isi}</svg>\n')


def jalur(d, warna):
    return f'  <path fill="{warna}" d="{"".join(d) if isinstance(d, list) else d}"/>\n'


def bulat(titik):
    """A closed shape through (x, y, r): every corner rounded to its own r."""
    d = []
    for i, (x, y, r) in enumerate(titik):
        a, b = titik[i - 1], titik[(i + 1) % len(titik)]
        d1, d2 = math.hypot(x - a[0], y - a[1]), math.hypot(b[0] - x, b[1] - y)
        u, v = ((x - a[0]) / d1, (y - a[1]) / d1), ((b[0] - x) / d2, (b[1] - y) / d2)
        silang = u[0] * v[1] - u[1] * v[0]
        t = r * math.tan(math.acos(max(-1, min(1, u[0] * v[0] + u[1] * v[1]))) / 2)
        d.append(f"{'L' if d else 'M'}{n(x - u[0] * t)} {n(y - u[1] * t)}")
        if r:
            d.append(f"A{n(r)} {n(r)} 0 0 {int(silang > 0)} {n(x + v[0] * t)} {n(y + v[1] * t)}")
    return "".join(d) + "Z"


MALAM, PUTIH, MERAH = "#0D1113", "#FFFFFF", "#D92B17"
SELA, KATA = 18, 46


def g(x, y, W=168, H=208, w=50):
    """The band goes round Supri's car and comes up again in front of it. The car is the bar of the G: without the end that rises it reads as a C."""
    X, Y = x + W, y + H
    band = pita([(X - 14, y + w / 2), (x + w / 2, y + w / 2), (x + w / 2, Y - w / 2), (X - 62, Y - w / 2)], w, 48)
    ujung = bulat([(X - 70, Y - w, 0), (X - w, Y - w, 0), (X - w, Y - w - 16, 0), (X, Y - w - 16, 0), (X, Y, 56), (X - 70, Y, 0)])
    return band + ujung, kotak(X - 86, Y - w - 16 - 9 - 50, 86, 50, 7)


def datar():
    band, supri = g(0, 0)
    huruf = Huruf(208, 122, 41, 30, SELA)
    x = 168 + SELA
    a, l1 = huruf.kata("ASS", x, 0)
    b, l2 = huruf.kata("NYALIP", x + l1 + KATA, 0)
    return [band] + a + b, supri, x + l1 + KATA + l2, 208


def susun():
    """The same G over the second word: every letter of GASS becomes as wide as the G."""
    b, lebar = Huruf(208, 122, 41, 30, SELA).kata("NYALIP", 0, 208 + 30)
    W = (lebar - 3 * SELA) / 4
    band, supri = g(0, 0, W)
    a, _ = Huruf(208, W, 45, 34, SELA).kata("ASS", W + SELA, 0)
    return [band] + a + b, supri, lebar, 208 * 2 + 30


def kecil(x, y, k):
    """For 16 to 24 pixels: 10 by 14 units, every edge on a whole pixel at 16."""
    band = pita([(x + 9 * k, y + 1.5 * k), (x + 1.5 * k, y + 1.5 * k), (x + 1.5 * k, y + 12.5 * k), (x + 8 * k, y + 12.5 * k)], 3 * k, 2.5 * k)
    ujung = kotak(x + 7 * k, y + 10 * k, 3 * k, 4 * k)
    return band + ujung, kotak(x + 4 * k, y + 6 * k, 6 * k, 3 * k)


def berkas(bagian, aku, supri):
    d, m, w, h = bagian
    return svg(w, h, "Gass Nyalip", jalur(d, aku) + jalur(m, supri))


def paket(akar):
    ke = akar / "brand/logo"
    ke.mkdir(parents=True, exist_ok=True)
    band, supri = g(44, 24)
    bentuk = {"simbol": ([band], supri, 256, 256), "datar": datar(), "susun": susun()}
    warna = {"terang": (MALAM, MERAH), "gelap": (PUTIH, MERAH), "hitam": ("#000000",) * 2, "putih": (PUTIH,) * 2}
    for nama, bagian in bentuk.items():
        for w, (aku, dia) in warna.items():
            (ke / f"{nama}-{w}.svg").write_text(berkas(bagian, aku, dia), encoding="utf-8")
    # tiles: rounded, to the edge (the system cuts it), and the small one of the browser tab
    k = 1.45
    band, supri = g(0, 0)
    for nama, r in (("ikon", 112), ("ikon-penuh", 0)):
        taruh = f'  <g transform="translate({n(256 - 84 * k)} {n(256 - 104 * k)}) scale({k})">\n{jalur(band, PUTIH)}{jalur(supri, MERAH)}  </g>\n'
        isi = jalur(kotak(0, 0, 512, 512, r), MALAM) + taruh
        (ke / f"{nama}.svg").write_text(svg(512, 512, "Gass Nyalip", isi), encoding="utf-8")
    band, supri = kecil(6, 2, 2)
    isi = jalur(kotak(0, 0, 32, 32, 6), MALAM) + jalur(band, PUTIH) + jalur(supri, MERAH)
    (ke / "ikon-kecil.svg").write_text(svg(32, 32, "Gass Nyalip", isi), encoding="utf-8")
    d, m, w, h = datar()
    (akar / "src/app/logo-jalur.ts").write_text(
        "// Written by scripts/merek/logo.py: the name as two shapes, yours and Supri's.\n"
        f'export const KOTAK = "0 0 {math.ceil(w)} {h}";\nexport const AKU =\n  "{"".join(d)}";\nexport const SUPRI =\n  "{m}";\n', encoding="utf-8")


if __name__ == "__main__":
    paket(Path(__file__).resolve().parents[2])
