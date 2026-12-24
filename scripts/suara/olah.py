"""Makes every sound of the game out of the recordings of README.md, "The sounds".

    python scripts/suara/olah.py <folder with the recordings> <folder to write to>

Needs numpy (Blender's own Python has it) and ffmpeg. What no recording gives, the wind, the tyres' hiss, the horns of cars, is made from noise and sines here, once, so that the page only plays files.
Everything that is played round and round is exactly periodic. The file holds a tenth of a second more at both ends, so it does not matter how much silence a decoder adds: engine/src/suara/rekaman.rs loops from 0.1 s to 0.1 s and the length that is written there, in samples.
"""
import subprocess
import sys
from pathlib import Path

import numpy as np

SR = 48000
TEPI = 0.1
MASUK, KELUAR = map(Path, sys.argv[-2:])
dadu = np.random.default_rng(7)
panjang = {}


def baca(no, kanal=1):
    r = subprocess.run(["ffmpeg", "-v", "quiet", "-i", str(MASUK / f"{no}.mp3"), "-ac", str(kanal), "-ar", str(SR), "-f", "f32le", "-"], capture_output=True)
    return np.frombuffer(r.stdout, np.float32).astype(np.float64).reshape(-1, kanal).T


def tulis(nama, x, kbps):
    x = np.atleast_2d(x)
    assert np.isfinite(x).all() and np.abs(x).max() <= 1.0, f"{nama} clips: {np.abs(x).max():.2f}"
    subprocess.run(
        ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(SR), "-ac", str(len(x)), "-i", "-", "-map_metadata", "-1", "-c:a", "libmp3lame", "-b:a", f"{kbps}k", str(KELUAR / f"{nama}.mp3")],
        input=x.T.astype(np.float32).tobytes(),
        check=True,
    )


def putar(nama, x, rms=0.12, kbps=96):
    """A loop, brought to one level. Peaks are rounded off softly, never cut."""
    x = np.atleast_2d(x)
    x = x * (rms / np.sqrt((x**2).mean()))
    x = np.where(np.abs(x) > 0.6, np.sign(x) * (0.6 + 0.38 * np.tanh((np.abs(x) - 0.6) / 0.38)), x)
    n, m = x.shape[1], int(TEPI * SR)
    panjang[nama] = n
    tulis(nama, np.concatenate([x[:, -m:], x, x[:, :m]], 1), kbps)


def sekali(nama, x, puncak=0.9, lepas=0.03, kbps=96):
    """Played once: begins at its first sound, ends when it has died away."""
    x = np.atleast_2d(x)
    a = np.abs(x).max(0)
    top = a.max()
    i = max(0, int(np.argmax(a > 0.03 * top)) - 48)
    j = len(a) - int(np.argmax(a[::-1] > 0.004 * top))
    x = x[:, i:j] * (puncak / top)
    n = min(int(lepas * SR), x.shape[1] // 2)
    x[:, -n:] *= np.cos(np.linspace(0, np.pi / 2, n)) ** 2
    tulis(nama, x, kbps)


# ---------- filters. all of them act on the whole sound at once, so a loop stays one
def saring(x, f):
    """f: how loud each frequency is to be."""
    n = x.shape[-1]
    return np.fft.irfft(np.fft.rfft(x) * f(np.maximum(np.fft.rfftfreq(n, 1 / SR), 1e-3)), n)


def lewat(lo=None, hi=None, curam=2):
    def f(q):
        g = np.ones_like(q)
        if lo:
            g = g / np.sqrt(1 + (lo / q) ** (2 * curam))
        if hi:
            g = g / np.sqrt(1 + (q / hi) ** (2 * curam))
        return g

    return f


def puncak(f0, lebar, db):
    """A rise or dip round one frequency, as wide as so many octaves."""
    return lambda q: 10 ** (db / 20 * np.exp(-((np.log2(q / f0) / lebar) ** 2)))


def desau(detik, f, kanal=1):
    """Noise with that spectrum, periodic."""
    n = int(detik * SR)
    return np.stack([saring(dadu.standard_normal(n), f) for _ in range(kanal)])


def ayun(n, per, dalam):
    """A slow, periodic, uneven swell round 1: about so many times in the loop."""
    t = np.arange(n) / n * 2 * np.pi
    s = sum(np.sin(k * t + dadu.uniform(0, 6.28)) / np.sqrt(k / per) for k in range(max(1, per // 3), per * 2))
    return np.clip(1 + dalam * s / np.abs(s).max(), 0, None)


def jahit(bagian, silang):
    """Pieces one after the other in a ring, each faded into the next at equal power."""
    m = int(silang * SR)
    n = sum(p.shape[-1] - m for p in bagian)
    o = np.zeros((np.atleast_2d(bagian[0]).shape[0], n))
    up = np.sin(np.linspace(0, np.pi / 2, m))
    at = 0
    for p in bagian:
        p = np.atleast_2d(p).copy()
        p[:, :m] *= up
        p[:, -m:] *= up[::-1]
        o[:, (at + np.arange(p.shape[1])) % n] += p
        at += p.shape[1] - m
    return o


def rata(x, detik, kuat=1.0):
    """Takes the swell out of a sound: every stretch that long as loud as the rest."""
    m = int(detik * SR)
    e = (np.atleast_2d(x) ** 2).mean(0)
    L = 1 << int(np.ceil(np.log2(len(e) + m)))
    e = np.fft.irfft(np.fft.rfft(e, L) * np.fft.rfft(np.hanning(m) / np.hanning(m).sum(), L), L)[(m - 1) // 2 :][: len(e)]
    e = np.sqrt(np.maximum(e, 0) + 1e-9)
    return x / (e / e.mean()) ** kuat


def ulang(x, laju):
    """Played that much faster."""
    n = int(x.shape[-1] / laju)
    return np.interp(np.arange(n) * laju, np.arange(x.shape[-1]), x)


# ---------- a steady engine: the ones that come by
def periode(x, kira):
    """How many samples two turns take, near a guess in Hz, from how well the sound fits itself that much later."""
    X = np.fft.rfft(x * np.hanning(len(x)), 1 << 20)
    f = np.arange(kira * 0.985, kira * 1.015, kira * 0.0002)
    k = np.arange(1, 25)
    e = [np.log(np.abs(X[np.round(np.outer(k, q) * (1 << 20) / SR).astype(int)][k % 4 == 0]).sum()) for q in f]
    return SR / f[int(np.argmax(e))]


def cincin(x, P, siklus, butir=3):
    """A ring of so many cycles, laid from grains of a few cycles each out of the whole recording in changing order, every one shifted to where it fits what is there already."""
    n = int(round(siklus * P))
    o, w = np.zeros(n), np.zeros(n)
    m = int(P)
    L = int(butir * P) + m
    win = np.ones(L)
    win[:m] = np.sin(np.linspace(0, np.pi / 2, m)) ** 2
    win[-m:] = win[:m][::-1]
    # the mean cycle, which every grain is laid against
    k = np.arange(int(len(x) / P) - 1)
    pola = np.mean([np.interp(q * P + np.arange(m + 1), np.arange(len(x)), x) for q in k], 0)
    akhir = None
    for i in range(0, siklus, butir):
        at = int(round(i * P))
        while True:
            q = int(dadu.integers(1, int((len(x) - L) / P) - 1))
            if akhir is None or abs(q - akhir) > 1:
                break
        akhir = q
        geser = range(int(-P * 0.12), int(P * 0.12), 4)
        a = int(q * P) + max(geser, key=lambda g: np.dot(x[int(q * P) + g : int(q * P) + g + m], pola[:m]))
        lebar = L if siklus - i > butir else int(round(n - at)) + m
        g = win.copy()
        if lebar != L:
            g = np.ones(lebar)
            g[:m] = win[:m]
            g[-m:] = win[-m:]
        j = (at + np.arange(lebar)) % n
        o[j] += x[a : a + lebar] * g
        w[j] += g
    return o / np.maximum(w, 0.5)


def selubung(x, lebar=130):
    """How loud a sound is at each frequency once its single notes are smoothed away."""
    n = len(x)
    a = np.abs(np.fft.rfft(x)) ** 2
    m = max(3, int(lebar * n / SR))
    k = np.hanning(2 * m + 1)
    a = np.concatenate([a[m:0:-1], a, a[-2 : -m - 2 : -1]])
    return np.sqrt(np.convolve(a, k / k.sum(), "valid") + 1e-12)


def naik(x, detik, cerah, siklus):
    """The ring x fitted into that many seconds. Its notes rise, the voice of the exhaust and of the engine bay stays where it is: only what sounds, not where it resounds, belongs to the speed."""
    n = int(detik * SR)
    X = np.fft.rfft(x)
    E = selubung(x)
    k = np.arange(n // 2 + 1)
    Y = np.zeros(n // 2 + 1, complex)
    ada = k < len(X)
    Y[ada] = X[k[ada]]
    f = k / detik
    e = lambda q: np.interp(q, np.arange(len(E)) * SR / len(x), E)
    g = e(f) / np.maximum(e(f * detik * SR / len(x)), 1e-9)
    # a single thin whistle, the alternator's, would climb with the speed and stand out: no higher than twice what is round it
    tipis = np.abs(Y) / np.maximum(e(f * detik * SR / len(x)), 1e-9)
    Y *= np.where(f > 1500, np.minimum(1, 2 / np.maximum(tipis, 1e-9)), 1)
    Y *= np.clip(g, 0.03, 30) * (1 + (f / 900) ** 2) ** (cerah / 2)
    # under load the note of the firing carries the sound, four bangs to a cycle; an even idle has it anyway
    if cerah:
        jauh = np.abs(k / (4 * siklus) - np.round(k / (4 * siklus))) * 4 * siklus
        Y *= 1 + 2.2 * np.exp(-((jauh / 1.5) ** 2)) * (k > siklus) * np.exp(-f / 2500)
    y = np.fft.irfft(Y, n)
    return y / np.sqrt((y**2).mean())


# ---------- the engine, from two cars with four cylinders: one that pulls through all its speeds on a rolling road, and one that is revved and let fall
def ikut(x, tebak, orde, lebar, n):
    """How fast the engine turns, in turns a second, every hundredth of a second, near a guess: where the overtones named stand out most."""
    w = np.hanning(n)
    N = 1 << 17
    at = np.arange(0, len(x) - n, 480)
    f = np.zeros(len(at))
    for i, a in enumerate(at):
        X = np.log(np.abs(np.fft.rfft(x[a : a + n] * w, N)) + 1e-6)
        k = np.interp((a + n / 2) / SR, *tebak) / 60 * np.arange(1 - lebar, 1 + lebar, 0.001)
        jumlah = lambda q: X[np.round(np.outer(q, k) * N / SR).astype(int)].mean(0)
        f[i] = k[(jumlah(np.array(orde)) - jumlah(np.array(orde) + 0.25)).argmax()]
    return (at + n / 2) / SR, f


def sudut(x, t, f, lebar, orde=2):
    """Turns gone by at every sample. The phase of one overtone, usually the firing with its two bangs to a turn, sets right what the eye on the spectrum missed."""
    s = np.arange(len(x)) / SR
    th = np.cumsum(np.interp(s, t, f)) / SR
    m = int(SR / lebar)
    w = np.hanning(m) / np.hanning(m).sum()
    L = 1 << int(np.ceil(np.log2(len(x) + m)))
    for _ in range(2):
        z = np.fft.ifft(np.fft.fft(x * np.exp(-2j * np.pi * orde * th), L) * np.fft.fft(w, L))[m // 2 : m // 2 + len(x)]
        th += np.unwrap(np.angle(z)) / (2 * np.pi * orde)
    return th


def putaran(x, th, a, b, P):
    """The seconds from a to b as working cycles, two turns each, all P samples long: one row for each."""
    i, j = int(a * SR), int(b * SR)
    c = th[i:j] / 2
    k = np.arange(int(np.ceil(c[0])) * P, int(np.floor(c[-1])) * P) / P
    return np.interp(np.interp(k, c, np.arange(i, j)), np.arange(len(x)), x).reshape(-1, P)


def rangkai(kolam, siklus, butir):
    """A ring of so many cycles out of several rows of them. Pieces of butir cycles follow each other in changing order, each fades into the next within one cycle, and all are equally loud."""
    P = kolam[0].shape[1]
    kolam = [q / np.sqrt(np.convolve(np.pad((q**2).mean(1), 3, "edge"), np.ones(7) / 7, "valid"))[:, None] for q in kolam]
    # every piece there is: which row, and where in it
    ada = [(i, j) for i, q in enumerate(kolam) for j in range(0, len(q) - butir, max(1, butir // 3))]
    o = np.zeros(siklus * P)
    naik = np.sin(np.linspace(0, np.pi / 2, P))
    at, akhir, ekor = 0, None, None
    while at < siklus:
        n = min(butir, siklus - at)
        boleh = [q for q in ada if akhir is None or q[0] != akhir[0] or abs(q[1] - akhir[1]) >= butir // 2 + 1] or ada
        i, j = boleh[int(dadu.integers(len(boleh)))]
        x = kolam[i][j : j + n + 1].reshape(-1).copy()
        # how alike the two are where they meet decides between equal height and equal power
        if ekor is not None:
            r = np.clip(np.dot(ekor, x[:P]) / np.sqrt((ekor**2).sum() * (x[:P] ** 2).sum()), 0, 1)
            x[:P] *= naik ** (1 + r)
        else:
            r, awal = 0.5, x[:P].copy()
            x[:P] *= naik**1.5
        ekor = x[-P:].copy()
        x[-P:] *= naik[::-1] ** 1.5
        k = (at * P + np.arange(len(x))) % len(o)
        o[k] += x
        akhir, at = (i, j), at + n
    return o


def orde(y, siklus, genap, ganjil):
    """Four cylinders in a row bang evenly, so of their overtones the even ones carry. genap, ganjil: how loud the even ones are and those between."""
    Y = np.fft.rfft(y)
    k = np.arange(len(Y)) / (4 * siklus)
    dekat = lambda q: np.exp(-(((q - np.round(q)) * 4 * siklus / 2.5) ** 2)) * (np.round(q) > 0)
    a, b = dekat(k), dekat(4 * k) * (1 - dekat(k))
    return np.fft.irfft(Y * (1 + (genap - 1) * a + (ganjil - 1) * b), len(y))


# seconds and turns a minute, read off the spectrum. the rolling road first, then three times the pedal is let go
DYNO = ([3, 4, 23, 23.6], [1700, 2002, 7430, 7500])
LEPAS = [([2.6, 2.9, 3.3, 3.7, 4.1, 4.5, 4.9], [4800, 4305, 3596, 2932, 2261, 1640, 1150]), ([15.8, 16.1, 16.5, 16.9, 17.3, 17.7, 18.1], [5000, 4796, 3958, 3346, 2675, 2046, 1450]), ([42.6, 42.9, 43.3, 43.7, 44.1, 44.5], [5000, 4427, 3773, 3114, 2469, 1850])]


def mesin():
    x, y = baca(183654)[0], baca(522221)[0]
    pita = lambda q: saring(q, lewat(30, 1500, 3))

    def jadi(nama, kolam, rpm, detik, butir, genap, ganjil, terang, kbps=96):
        siklus = int(round(detik * rpm / 120))
        z = orde(rangkai(kolam, siklus, butir), siklus, genap, ganjil)
        # nothing of the note lies below the half turn, the rest is wind and the room
        z = saring(z, lambda q: lewat(rpm / 60 * 0.8, 11000, 3)(q) * terang(q))
        z = np.tanh(z / z.std() * 0.3)
        # all begin at the same point of a firing, so that two of them played at one speed add up and never cancel out
        fase = np.angle(np.fft.rfft(z)[4 * siklus]) / (2 * np.pi)
        z = np.roll(z, int(round((fase % 1) * len(z) / (4 * siklus))))
        putar(nama, z, 0.14, kbps)
        print(f"cek {nama} {siklus / (len(z) / SR) * 120:.0f} rpm")

    P = lambda rpm: int(round(SR * 120 / rpm))
    # it pulls: the family car, and the tuned exhaust of Supri, which keeps every overtone and the snarl between them
    t, f = ikut(pita(x), DYNO, [1, 2, 3, 4, 5, 6], 0.05, 8192)
    baik = (t > 4) & (t < 22.8)
    f = np.polyval(np.polyfit(t[baik], f[baik], 5), np.clip(t, 4, 22.8))
    th = sudut(pita(x), t, f, 3)
    halus = lambda q: puncak(330, 1.0, 3)(q) * (1 + (q / 5200) ** 2) ** -0.35
    galak = lambda q: puncak(620, 0.9, 5)(q) * puncak(2100, 0.7, 3)(q)
    for i, rpm in enumerate((2050, 2700, 3500, 4400, 5400, 6400)):
        at = np.interp(rpm / 60, f, t)
        kolam = [putaran(x, th, max(3.7, at - 0.9), at + 0.9, P(rpm))]
        jadi(f"gas_{i}", kolam, rpm, 3.0, int(rpm / 320), 1.5, 0.5, halus)
        jadi(f"supri_{i}", kolam, rpm, 3.0, int(rpm / 320), 1.1, 1.15, galak)
    # it is let go
    jatuh = []
    for q in LEPAS:
        a, b = q[0][0] - 0.2, q[0][-1] + 0.2
        z = y[int(a * SR) : int(b * SR)]
        t, f = ikut(pita(z), (np.array(q[0]) - a, q[1]), [2, 4, 6, 8], 0.1, 4096)
        f = np.convolve(np.pad(f, 8, "edge"), np.hanning(17) / np.hanning(17).sum(), "same")[8:-8]
        th = sudut(pita(z), t, f, 5)
        jatuh.append((z, th, np.gradient(th) * SR * 60))
    for i, rpm in enumerate((1700, 2300, 3100, 4200)):
        kolam = []
        for z, th, r in jatuh:
            r = np.convolve(r, np.ones(4800) / 4800, "same")
            ada = np.where((r > rpm * 0.86) & (r < rpm * 1.14))[0]
            ada = ada[(ada > 4800) & (ada < len(z) - 4800)]
            if len(ada) > 5 * P(rpm):
                kolam.append(putaran(z, th, ada[0] / SR, ada[-1] / SR, P(rpm)))
        print("lepas", rpm, [len(q) for q in kolam])
        jadi(f"lepas_{i}", kolam, rpm, 2.5, 3, 1.2, 0.8, lambda q: 1.0)
    # it idles
    z = y[int(12.5 * SR) : int(14.45 * SR)]
    t, f = ikut(pita(z), ([0, 2], [732, 732]), [2, 6, 8, 10, 12], 0.03, 16384)
    jadi("diam", [putaran(z, sudut(pita(z), t, np.full(len(t), np.median(f)), 2), 0, 1.95, P(732))], 732, 4.0, 4, 1.0, 1.0, lambda q: 1.0)


# ---------- tyres, ground, air
def ban():
    n = 6 * SR
    # tyres on asphalt: broad noise round 900 Hz, and under it the drumming of the body, from a drive
    halus = desau(6, lambda q: lewat(180, 2600, 1)(q) * puncak(900, 1.1, 7)(q) * (q / 500) ** -0.35, 2)
    putar("aspal", halus * ayun(n, 40, 0.12), 0.12)
    jalan = baca(335482)[0]
    a = [saring(jalan[int(t * SR) : int((t + 2.2) * SR)], lewat(28, 260, 3)) for t in (196.0, 201.2, 203.6)]
    putar("gemuruh", jahit([rata(q, 0.5, 0.7) for q in a], 0.2), 0.14, 64)
    # the verge: a car on gravel
    k = saring(baca(637162)[0], lewat(120, 9000, 2))
    putar("kerikil", jahit([rata(k[int(t * SR) : int((t + 2.6) * SR)], 0.5, 0.8) for t in (11.2, 14.0, 16.8)], 0.3), 0.12)
    # tyres that slide: two of one car in a handbrake turn, one of another on dry asphalt
    s, d = baca(71741)[0], baca(71738)[0]
    jerit = lambda x, a, b, lo: rata(saring(x[int(a * SR) : int(b * SR)], lewat(lo, 11000, 4)), 0.09, 0.9)
    a = jerit(s, 6.02, 6.72, 600)
    putar("decit_a", jahit([a, ulang(a, 0.965)[3000:], ulang(a, 1.03)[:-2500]], 0.09), 0.13)
    b = jerit(d, 5.92, 6.52, 480)
    putar("decit_b", jahit([b, ulang(b, 1.04)[2000:], ulang(b, 0.97)[:-2000]], 0.09), 0.13)
    # a locked or scrubbing tyre before it sings: rough noise
    putar("gesek", desau(3, lambda q: lewat(260, 3400, 2)(q) * puncak(1150, 0.7, 6)(q), 1) * ayun(3 * SR, 60, 0.35), 0.12)


def udara():
    n = 8 * SR
    # wind round a body: deep buffeting, and a hiss at the pillars that swells with it
    dalam = desau(8, lambda q: lewat(35, 420, 1)(q) * q**-0.4, 2) * ayun(n, 14, 0.5)
    desis = desau(8, lambda q: lewat(500, 5200, 1)(q) * q**-0.5, 2) * ayun(n, 22, 0.35)
    putar("angin", dalam / dalam.std() + 0.55 * desis / desis.std(), 0.12)


def alam():
    """What the coast itself sounds like, recorded: surf on sand, and the cicadas that start at dusk."""
    o = saring(baca(693388, 2), lewat(45, 9000, 2))
    putar("laut", jahit([rata(o[:, int(a * SR) : int((a + 8) * SR)], 3.0, 0.5) for a in (14.0, 27.5, 46.5)], 1.6), 0.1, 112)
    # one of them close to the microphone. from the road they are farther off: duller, and they swell and sink
    k = saring(baca(749659)[0], lewat(2600, 7600, 3))
    y = jahit([rata(k[int(a * SR) : int((a + 6) * SR)], 0.4, 0.8) for a in (20.5, 57.0, 85.0)], 1.2)
    putar("tonggeret", y * ayun(y.shape[1], 5, 0.45), 0.1, 64)


# ---------- blows
def benturan():
    potong = lambda no, a=0.0, b=99.0, kanal=2: baca(no, kanal)[:, int(a * SR) : int(b * SR)]
    sekali("tabrak_a", saring(potong(237375, 0.36, 3.6), puncak(110, 1.0, 5)), 0.95, 0.25, 128)
    sekali("tabrak_b", saring(potong(592388, 0, 2.3), puncak(95, 1.0, 4)), 0.95, 0.2, 128)
    sekali("tabrak_c", saring(potong(332056, kanal=1), puncak(100, 1.0, 5)), 0.95)
    sekali("pelat_a", potong(321482, 0.1, kanal=1), 0.9)
    sekali("pelat_b", potong(726486, 0, 1.1, 1), 0.9, 0.35)
    sekali("pelat_c", potong(641048, 0, 1.0, 1), 0.9, 0.2)
    sekali("kaca_a", potong(453499, 0.9, 3.0), 0.9, 0.3, 112)
    sekali("kaca_b", saring(potong(592388, 0.8, 2.3, 1), lewat(1800, None, 3)), 0.9, 0.2)
    # a body part against a body part, a shoulder against a door: the door without its latch
    pintu = potong(340539, kanal=1)
    sekali("gedebuk_a", saring(pintu, lewat(35, 420, 2)), 0.9)
    sekali("gedebuk_b", saring(ulang(pintu[0], 0.8)[None], lewat(30, 300, 2)), 0.9)
    # steel over the road, a wreck over earth
    rel, gores = baca(385939)[0], baca(641048)[0]
    putar("seret_aspal", jahit([rata(saring(rel[int(a * SR) : int(b * SR)], lewat(160, 7000, 2)), 0.3, 0.7) for a, b in ((0.1, 1.9), (2.0, 3.9))], 0.25), 0.13)
    k = saring(ulang(baca(637162)[0][16 * SR : 20 * SR], 0.72), lewat(70, 1900, 2))
    putar("seret_tanah", jahit([rata(k[: 2 * SR], 0.3, 0.6), rata(k[2 * SR + 4000 : 4 * SR + 4000], 0.3, 0.6)], 0.25), 0.13)
    sekali("mati", potong(401557, 0, 1.9), 0.7, 0.15)
    decit = saring(baca(737192)[0], lewat(500, 9000, 3))
    sekali("decit_jauh", decit, 0.8, 0.2)


def kecil():
    """What is small: joints of the road, stones, a cone, wings."""
    t = np.arange(int(0.35 * SR)) / SR
    for i, (f, k) in enumerate(((78, 0.030), (66, 0.036))):
        # a tyre over an edge: the wheel drops, the spring takes it, a short slap of rubber on top
        dug = np.sin(2 * np.pi * (f * t + 26 * 0.02 * (1 - np.exp(-t / 0.02)))) * np.exp(-t / k)
        tepuk = saring(dadu.standard_normal(len(t)), lewat(250, 1500, 2)) * np.exp(-t / 0.007)
        sekali(f"sambungan_{'ab'[i]}", dug + 0.5 * tepuk / np.abs(tepuk).max(), 0.9)
    # single stones out of the gravel: the sharpest knocks, at least a second apart
    k = saring(baca(637162)[0], lewat(700, None, 3))
    e = np.abs(k)
    ambil = []
    while len(ambil) < 4:
        j = int(e.argmax())
        ambil.append(j)
        e[max(0, j - SR) : j + SR] = 0
    for i, j in enumerate(ambil):
        x = k[j - 200 : j + 5200].copy()
        x[200:] *= np.exp(-np.arange(len(x) - 200) / 1100)
        x[:200] *= np.linspace(0, 1, 200) ** 2
        sekali(f"batu_{'abcd'[i]}", x, 0.9)
    # hollow plastic
    for i, f in enumerate((214, 187)):
        x = sum(a * np.sin(2 * np.pi * f * q * t) * np.exp(-t / d) for a, q, d in ((1, 1, 0.045), (0.6, 1.83, 0.03), (0.35, 2.71, 0.02), (0.2, 4.1, 0.011)))
        x += 0.35 * saring(dadu.standard_normal(len(t)), lewat(500, 3000, 2)) * np.exp(-t / 0.012)
        sekali(f"kerucut_{'ab'[i]}", x, 0.8)
    # wings that beat away
    t = np.arange(int(1.3 * SR)) / SR
    x = np.zeros((2, len(t)))
    for q in range(4):
        f = 9.5 + 1.7 * q
        pukulan = np.maximum(0, np.sin(2 * np.pi * (f * t - 0.6 * t**2) + q * 1.9)) ** 6
        d = saring(dadu.standard_normal(len(t)), lewat(350, 2600, 2)) * pukulan * np.exp(-t / 0.45) * np.minimum(t / 0.05, 1)
        x += d * np.array([[np.cos(q * 0.5)], [np.sin(q * 0.5)]])
    sekali("sayap", x, 0.7, 0.3)


# ---------- the others on the road
def lalu():
    # a horn is two notes a third apart, driven hard: every overtone up to where the trumpet stops
    def klakson(nada, detik, atas):
        t = np.arange(int(detik * SR)) / SR
        x = sum(np.sin(2 * np.pi * f * q * t + q * q * 0.7) * q**-0.55 / (1 + (f * q / atas) ** 4) for f in nada for q in range(1, 24))
        return x * np.minimum(t / 0.018, 1) * np.minimum((detik - t) / 0.05, 1)

    sekali("klakson_mobil", saring(klakson((412, 517), 0.75, 3600), puncak(2300, 0.8, 5)), 0.6, 0.02)
    sekali("klakson_motor", saring(klakson((468,), 0.42, 4200), puncak(2900, 0.6, 6)), 0.6, 0.02)
    sekali("klakson_truk", saring(klakson((233, 294, 349), 0.95, 2200), puncak(900, 0.9, 4)), 0.6, 0.02)
    # a small motorbike: one cylinder that warms up at 2300 rpm, its bangs brought to 4800
    x = saring(baca(516621)[0][33 * SR : 63 * SR], lewat(30, 9000, 2))
    t, f = ikut(x, ([0, 30], [2290, 2290]), [1, 1.5, 2, 3, 3.5, 4], 0.05, 16384)
    f = np.convolve(np.pad(f, 20, "edge"), np.hanning(41) / np.hanning(41).sum(), "same")[20:-20]
    P = int(round(SR * 120 / 2290))
    x = naik(rangkai([putaran(x, sudut(x, t, f, 2, 1.5), 0.2, 29.5, P)], 80, 6), 2.0, 0.0, 80)
    x = saring(x, lambda q: lewat(70, 6500, 2)(q) * puncak(1250, 0.6, 3)(q))
    putar("motor", np.tanh(x / x.std() * 0.4), 0.14)
    # a truck: the four cylinders of the recording an octave and a half lower, and the knock of diesel on every one. at 1500 rpm
    r = baca(401556)[0][4800:-6000]
    P = periode(r, 12.29)
    y = naik(cincin(r, P, 25), 2.0, 0.1, 25)
    n = 2 * SR
    d = np.zeros(n)
    for i in range(100):
        at = int((i + 0.02 * dadu.standard_normal()) * n / 100)
        ketuk = np.arange(700) / SR
        d[(at + np.arange(700)) % n] += (1 + 0.3 * dadu.standard_normal()) * np.exp(-ketuk / 0.0014) * dadu.standard_normal(700)
    d = saring(d, lambda q: lewat(700, 4200, 2)(q) * puncak(1700, 0.6, 5)(q))
    y = saring(y, lewat(38, 1600, 1)) + 0.45 * d / d.std()
    putar("diesel", np.tanh(y / y.std() * 0.5), 0.14)
    # the horn that trucks and buses here are proud of
    sekali("telolet", saring(baca(371450)[0][int(0.35 * SR) : int(3.62 * SR)], lewat(200, 9000, 2)), 0.7, 0.08)
    # a gear goes in, heard from outside
    g = saring(baca(697835)[0], lewat(45, 2600, 2))
    for q, (a, b) in zip("ab", ((2.45, 3.0), (6.55, 7.05))):
        sekali(f"oper_{q}", g[int(a * SR) : int(b * SR)], 0.8, 0.12)


if __name__ == "__main__":
    KELUAR.mkdir(parents=True, exist_ok=True)
    for bagian in (mesin, ban, udara, alam, benturan, kecil, lalu):
        dadu = np.random.default_rng(len(bagian.__name__) * 101)
        bagian()
    print("\n".join(f'    ("{k}", Putar({v})),' for k, v in panjang.items()))
