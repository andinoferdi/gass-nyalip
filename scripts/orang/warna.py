"""The colours of a person: the pictures of the asset pack, dyed. Every picture is height x width x 4 with its first row at the bottom; colours as a screen shows them, the fourth number is how much covers.

Nothing with a maker's name or a print is kept."""
import numpy as np

from badan import gambar


def halus(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def terang(c):
    return c[..., 0] * 0.3 + c[..., 1] * 0.59 + c[..., 2] * 0.11


def bising(h, w, sel, benih):
    """Smooth noise, 0 to 1, with cells of `sel` pixels."""
    r = np.random.default_rng(benih)
    gh, gw = int(np.ceil(h / sel)) + 2, int(np.ceil(w / sel)) + 2
    g = r.random((gh, gw)).astype(np.float32)
    y, x = np.arange(h) / sel, np.arange(w) / sel
    j, i = y.astype(int), x.astype(int)
    fy, fx = (y - j)[:, None], (x - i)[None]
    fy, fx = fy * fy * (3 - 2 * fy), fx * fx * (3 - 2 * fx)
    a = g[np.ix_(j, i)] * (1 - fx) + g[np.ix_(j, i + 1)] * fx
    b = g[np.ix_(j + 1, i)] * (1 - fx) + g[np.ix_(j + 1, i + 1)] * fx
    return a * (1 - fy) + b * fy


def kulit(P):
    nama, sawo = P["kulit"]
    a = gambar(nama).copy()
    h, w = a.shape[:2]
    c = a[..., :3]
    # brown skin: darker, and a little more even than the pale one it is made from
    l = terang(c)[..., None]
    c = (l + (c - l) * 0.92) * np.array(sawo, np.float32)
    # what is under the hair is nearly black, so that its edge does not show a pale rim
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    u, v = x / w, y / h
    kepala = (u > 0.63) * (v > 0.14) * (v < 0.83)
    gelap = halus(0.66, 0.46, l[..., 0]) * kepala * halus(0.835, 0.815, u)
    c = c * (1 - 0.72 * gelap[..., None])
    # uneven colour, as skin in the sun has
    n = bising(h, w, 60, 1) * 0.6 + bising(h, w, 14, 2) * 0.4 - 0.5
    c = c * (1 + 0.07 * n[..., None]) * (1 + np.array([0.02, -0.01, -0.02]) * n[..., None])
    a[..., :3] = np.clip(c, 0, 1)
    a[..., 3] = 1
    return a


def kawung(u, v):
    """A batik of Java: ovals in fours round a dot, cream on brown."""
    p = np.stack([u + v, u - v]) / np.sqrt(2)
    q = p - np.round(p)
    # each oval lies on an edge of the grid, its ends at the crossings
    a, b = np.abs(q[0]), np.abs(q[1])
    s, t = np.minimum(a, b), np.maximum(a, b)
    t = 0.5 - t
    r = np.sqrt((s / 0.205) ** 2 + ((0.5 - t - 0.26) / 0.235) ** 2)
    biji = np.sqrt((s / 0.030) ** 2 + ((0.5 - t - 0.26) / 0.10) ** 2)
    titik = np.sqrt(q[0] ** 2 + q[1] ** 2) / 0.045
    d = np.sqrt((0.5 - np.abs(q[0])) ** 2 + (0.5 - np.abs(q[1])) ** 2) / 0.06
    return r, biji, titik, d


def baju(P):
    d = "clothes/{0}/{0}_".format(P["baju"])
    a = gambar(d + "diffuse.png").copy()
    ao = gambar(d + "ao.png")[..., :1]
    h, w = a.shape[:2]
    c = a[..., :3]
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    u, v = x / w, y / h
    l = terang(c)
    # jeans are blue, whatever else is on the sheet is not
    if P["nama"] == "pemain":
        celana = v < 0.565
        kaus = np.array([0.235, 0.400, 0.375], np.float32)
        n = bising(h, w, 3, 3) * 0.6 + bising(h, w, 90, 4) * 0.4
        atas = kaus * (0.90 + 0.22 * n)[..., None]
        bawah = c * np.array([0.50, 0.52, 0.58]) + 0.012
    else:
        celana = (v > 0.41) * (np.where(u < 0.45, u > 0.05, u < 0.83)) * (c[..., 2] > c[..., 0] * 0.92) + (v > 0.41) * (u > 0.13) * (u < 0.40) + (v > 0.41) * (u > 0.52) * (u < 0.77)
        r, biji, titik, silang = kawung(u * 26, v * 26)
        e = 0.10
        krem, soga, tua = np.array([0.80, 0.66, 0.45]), np.array([0.46, 0.25, 0.115]), np.array([0.150, 0.085, 0.055])
        m = lambda p, q, k: p * (1 - k[..., None]) + q * k[..., None]
        atas = np.broadcast_to(tua, c.shape)
        atas = m(atas, soga, halus(1.18 + e, 1.18 - e, r))
        atas = m(atas, krem, halus(1.0 + e, 1.0 - e, r))
        atas = m(atas, tua, halus(1 + 0.4, 1 - 0.4, biji))
        atas = m(atas, krem, halus(1.3, 0.7, silang))
        atas = atas * (0.90 + 0.16 * bising(h, w, 3, 5) + 0.06 * bising(h, w, 120, 6))[..., None]
        # its buttons stay: pale spots at least five pixels wide, not the pale stripes of the picture
        kancing = (np.abs(c[..., 0] - c[..., 1]) < 0.12) * (l > 0.50) * ~celana * (v < 0.36)
        for s in (0, 1):
            kancing = np.min([np.roll(kancing, k, s) for k in (-2, -1, 0, 1, 2)], 0)
        for s in (0, 1):
            kancing = np.max([np.roll(kancing, k, s) for k in (-2, -1, 0, 1, 2)], 0)
        kancing = kancing > 0
        atas = np.where(kancing[..., None], c * 0.75, atas)
        bawah = l[..., None] * np.array([0.40, 0.355, 0.30]) + 0.02
    c = np.where(celana[..., None], bawah, atas)
    a[..., :3] = np.clip(c * (0.55 + 0.45 * ao), 0, 1)
    a[..., 3] = 1
    return a, celana


def bulu(nama, warna):
    """Hair, brows, lashes: nearly black, their cover as it is."""
    a = gambar(nama).copy()
    a[..., :3] = np.clip(a[..., :3] * np.array(warna, np.float32), 0, 1)
    return a


def sepatu(P):
    a = gambar("clothes/{0}/{0}_diffuse.png".format(P["sepatu"])).copy()
    a[..., 3] = 1
    return a


def mata():
    """The iris of the picture is red: dark brown, as nearly everyone's here."""
    a = gambar("eyes/materials/brown_eye.png").copy()
    c = a[..., :3]
    iris = halus(0.08, 0.20, c[..., 0] - c[..., 1])[..., None]
    a[..., :3] = c * (1 - iris) + terang(c)[..., None] * np.array([1.15, 0.72, 0.46], np.float32) * iris
    return a


def semua(P):
    """{part: (colours, normals or None)}"""
    b, _ = baju(P)
    r, warna = P["rambut"]
    return dict(
        kulit=(kulit(P), None),
        baju=(b, gambar("clothes/{0}/{0}_normal.png".format(P["baju"]))),
        sepatu=(sepatu(P), None),
        rambut=(bulu("hair/{0}/{0}_diffuse.png".format(r), warna), None),
        mata=(mata(), None),
        alis=(bulu("eyebrows/{0}/{0}.png".format(P["alis"]), (0.35, 0.30, 0.28)), None),
        bulu=(bulu("eyelashes/eyelashes01/eyelashes01.png", (0.2, 0.2, 0.2)), None),
    )
