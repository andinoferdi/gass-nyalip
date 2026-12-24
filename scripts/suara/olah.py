"""Makes every sound of the game out of the recordings of README.md, "The sounds".

    python scripts/suara/olah.py <folder with the recordings> <folder to write to>

Needs numpy (Blender's own Python has it) and ffmpeg. What no recording gives, the wind, the sea, the tyres' hiss, horns, a motorbike, is made from noise and sines here, once, so that the page only plays files.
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
    e = np.sqrt(np.convolve((np.atleast_2d(x) ** 2).mean(0), np.hanning(m) / np.hanning(m).sum(), "same") + 1e-9)
    return x / (e / e.mean()) ** kuat


def ulang(x, laju):
    """Played that much faster."""
    n = int(x.shape[-1] / laju)
    return np.interp(np.arange(n) * laju, np.arange(x.shape[-1]), x)


# ---------- the engine: four cylinders at a steady speed, in seven steps from idling to the red line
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


def mesin():
    lima = lambda no: baca(no)[0][4800:-6000]
    diam, rendah, sedang, tinggi = (lima(q) for q in (401552, 401556, 401555, 401551))
    # the recording, its working cycle in Hz (two turns), cycles in the ring, seconds, how much brighter
    for i, (x, kira, siklus, detik, cerah) in enumerate([
        (diam, 6.98, 20, 3.0, 0.0),
        (rendah, 12.29, 24, 2.0, 0.0),
        (sedang, 16.735, 34, 2.0, 0.0),
        (tinggi, 21.24, 42, 2.0, 0.05),
        (tinggi, 21.24, 60, 2.0, 0.12),
        (tinggi, 21.24, 80, 2.0, 0.22),
        (tinggi, 21.24, 104, 2.0, 0.32),
    ]):
        y = naik(cincin(x, periode(x, kira), siklus), detik, cerah, siklus)
        rpm = siklus / detik * 120
        # nothing of the note lies below the half turn, the rest is wind on the microphone
        y = saring(y, lewat(rpm / 60 * 0.8, 9000, 3))
        # the bark: the overtones between 200 and 1200 Hz, which is also all that the speaker of a phone gives back. the microphone stood too far away for them
        nada = saring(y, lewat(None, rpm / 30 * 2.6, 2))
        nada = np.tanh(nada / nada.std() * 1.5 + 0.55)
        nada = saring(nada - nada.mean(), lewat(rpm / 30 * 1.4, 1500, 2))
        y = saring(y, puncak(420, 1.1, 6))
        y = y / y.std() + 0.55 * nada / nada.std()
        y = np.tanh(y / y.std() * 0.42)
        # all seven begin at the same point of a firing, so that two of them played at one speed add up and never cancel out
        fase = np.angle(np.fft.rfft(y)[4 * siklus]) / (2 * np.pi)
        y = np.roll(y, int(round((fase % 1) * len(y) / (4 * siklus))))
        putar(f"mesin_{i}", y, 0.16, 96)
        print(f"cek mesin_{i} {rpm:.0f} rpm")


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
    # the sea from the road: waves that come in, break and run out, none like the other
    n = 18 * SR
    t = np.arange(n) / SR
    o = 0.35 * desau(18, lambda q: lewat(60, 700, 1)(q) * q**-0.6, 2)
    o /= o.std() * 3.2
    for at, k in ((0.6, 1.0), (5.1, 0.7), (9.0, 1.1), (14.2, 0.8)):
        u = (t - at) % 18
        datang = np.where(u < 1.7, (u / 1.7) ** 2.2, np.exp(-(u - 1.7) / 1.5)) * (u < 12)
        surut = np.where(u < 2.4, 0, np.minimum((u - 2.4) / 0.8, 1) * np.exp(-np.maximum(u - 3.2, 0) / 1.3)) * (u < 12)
        a = desau(18, lambda q: lewat(90, 1500, 1)(q) * q**-0.45, 2)
        b = desau(18, lambda q: lewat(900, 7000, 1)(q) * q**-0.3, 2)
        o += k * (a / a.std() * datang + 0.3 * b / b.std() * surut)
    putar("laut", o, 0.1, 112)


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
    # a small motorbike: one bang in two turns, through a short exhaust. at 4800 rpm
    n = 2 * SR
    x = np.zeros(n)
    siklus = 80
    dentum = np.arange(int(0.03 * SR)) / SR
    for i in range(siklus):
        at = (i + 0.035 * dadu.standard_normal()) * n / siklus
        a = 1 + 0.16 * dadu.standard_normal()
        g = a * np.exp(-dentum / 0.0035) * np.sin(2 * np.pi * 168 * dentum) + 0.45 * a * np.exp(-dentum / 0.0016) * np.sin(2 * np.pi * 610 * dentum)
        x[(int(at) + np.arange(len(g))) % n] += g + 0.1 * dadu.standard_normal(len(g)) * np.exp(-dentum / 0.004)
    x = saring(x, lambda q: lewat(60, 4200, 2)(q) * puncak(330, 0.5, 6)(q) * puncak(1250, 0.5, 5)(q))
    putar("motor", np.tanh(x / x.std() * 0.6), 0.14)
    # a truck: the four cylinders of the recording an octave and a half lower, and the knock of diesel on every one. at 1500 rpm
    r = baca(401556)[0][4800:-6000]
    P = periode(r, 12.29)
    y = naik(cincin(r, P, 25), 2.0, 0.1, 25)
    d = np.zeros(n)
    for i in range(100):
        at = int((i + 0.02 * dadu.standard_normal()) * n / 100)
        ketuk = np.arange(700) / SR
        d[(at + np.arange(700)) % n] += (1 + 0.3 * dadu.standard_normal()) * np.exp(-ketuk / 0.0014) * dadu.standard_normal(700)
    d = saring(d, lambda q: lewat(700, 4200, 2)(q) * puncak(1700, 0.6, 5)(q))
    y = saring(y, lewat(38, 1600, 1)) + 0.45 * d / d.std()
    putar("diesel", np.tanh(y / y.std() * 0.5), 0.14)


if __name__ == "__main__":
    KELUAR.mkdir(parents=True, exist_ok=True)
    for bagian in (mesin, ban, udara, benturan, kecil, lalu):
        dadu = np.random.default_rng(len(bagian.__name__) * 101)
        bagian()
    print("\n".join(f'    ("{k}", Putar({v})),' for k, v in panjang.items()))
