"""Sits a standing person of MakeHuman at the wheel: every bone is laid along the points that engine/src/tubuh.rs works with (duduk), the hands close round the rim, and the skin and clothes follow by the weights of the rig.

Places in metres as in the car: x to the right, y ahead, z up, from the road halfway between the axles."""
import numpy as np

# the same as in engine/src/mobil.rs
UKURAN = dict(
    mpv=dict(atap=1.665, stir=(0.36, 0.425, 0.995), rebah=0.42, pinggul=(0.36, 0.0, 0.655)),
    hatch=dict(atap=1.485, stir=(0.345, 0.29, 0.91), rebah=0.42, pinggul=(0.345, -0.12, 0.565)),
)
HL, HR, SL, SR, N, D, K, A, B, E, W, T = 0, 1, 2, 3, 4, 5, 6, 8, 10, 12, 14, 16
REBAH = 0.30
GENGGAM = (np.pi - 0.3, 0.3)
LINGKAR = 0.183

# what moves on its own in the game (engine/src/orang.rs)
TULANG = ["pinggul", "dada", "kepala", "lengan_l", "lengan_r", "hasta_l", "hasta_r", "tangan_l", "tangan_r", "paha_l", "paha_r", "betis_l", "betis_r", "kaki_l", "kaki_r", "kelopak"]


def satuan(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def titik(u):
    """tubuh.rs, duduk(u, 0)."""
    h, stir, rb = np.array(u["pinggul"]), np.array(u["stir"]), u["rebah"]
    maju, naik = np.array([0, np.cos(REBAH), np.sin(REBAH)]), np.array([0, -np.sin(REBAH), np.cos(REBAH)])
    p = np.zeros((18, 3))
    p[N] = h + naik * 0.5
    p[D] = p[N] + [0, 0.045, 0.165]
    for k, x in enumerate((-1.0, 1.0)):
        p[HL + k] = h + [0.088 * x, 0, 0]
        p[SL + k] = h + naik * 0.43 + maju * 0.02 + [0.178 * x, 0, 0]
        lutut = h + [0.15 * x, 0.385, 0.10]
        z = 0.155 * u["atap"] + 0.03 + 0.09
        turun = min(0.39, lutut[2] - z)
        p[K + k] = lutut
        p[A + k] = [lutut[0] - 0.03 * x, lutut[1] + max(0, 0.16 - turun**2) ** 0.5, lutut[2] - turun]
        p[B + k] = p[A + k] + [0, 0.13, 0.05]
        a = GENGGAM[k]
        jari = np.array([np.cos(a), np.sin(a) * np.sin(rb), np.sin(a) * np.cos(rb)])
        t = stir + jari * LINGKAR
        dari = satuan(p[SL + k] + [0.05 * x, 0.1, -0.35] - t)
        p[T + k] = t
        p[W + k] = t + dari * 0.085 + np.array([0, -np.cos(rb), np.sin(rb)]) * 0.02 + jari * 0.03
        d = p[W + k] - p[SL + k]
        p[SL + k] += d * max(0, 1 - 0.505 / np.linalg.norm(d))
        s, w = p[SL + k], p[W + k]
        d = w - s
        l = min(np.linalg.norm(d), 0.515 * 0.999)
        n = satuan(d)
        x_ = (0.265**2 - 0.25**2 + l * l) / (2 * l)
        ke = np.array([0.55 * x, -0.1, -1.0])
        o = satuan(ke - n * ke.dot(n))
        p[E + k] = s + n * x_ + o * max(0, 0.265**2 - x_**2) ** 0.5
    return p


# ---------- places: 4 x 4, column vectors
def geser(v):
    m = np.eye(4)
    m[:3, 3] = v
    return m


def kali(m, p):
    return m[:3, :3] @ np.asarray(p, float) + m[:3, 3]


def putar(poros, a, di=(0, 0, 0)):
    x, y, z = satuan(poros)
    c, s = np.cos(a), np.sin(a)
    r = np.eye(4)
    r[:3, :3] = [[c + x * x * (1 - c), x * y * (1 - c) - z * s, x * z * (1 - c) + y * s], [y * x * (1 - c) + z * s, c + y * y * (1 - c), y * z * (1 - c) - x * s], [z * x * (1 - c) - y * s, z * y * (1 - c) + x * s, c + z * z * (1 - c)]]
    return geser(di) @ r @ geser(-np.asarray(di, float))


def bingkai(arah, ke):
    """A frame along arah, its second axis as near to ke as it can be."""
    a = satuan(arah)
    b = satuan(np.asarray(ke, float) - a * np.dot(ke, a))
    return np.stack([a, b, np.cross(a, b)], 1)


def ruas(a0, a1, ke0, b0, b1, ke1):
    """Lays the limb a0-a1 on b0-b1, stretched along itself if it has to be."""
    f, g = bingkai(a1 - a0, ke0), bingkai(b1 - b0, ke1)
    s = np.linalg.norm(b1 - b0) / np.linalg.norm(a1 - a0)
    m = np.eye(4)
    m[:3, :3] = g @ np.diag([s, 1, 1]) @ f.T
    m[:3, 3] = b0 - m[:3, :3] @ a0
    return m, s


def campur(m0, m1, t):
    """Between two placings, t from the first to the second: the turn spread evenly."""
    from mathutils import Matrix

    a, b = Matrix(m0.tolist()), Matrix(m1.tolist())
    la, qa, sa = a.decompose()
    lb, qb, sb = b.decompose()
    return np.array(Matrix.LocRotScale(la.lerp(lb, t), qa.slerp(qb, t), sa.lerp(sb, t)))


def sikap(rangka, P, u):
    """The placing of every bone of the rig, and the points it was laid on."""
    # MakeHuman looks along -y, the car drives along +y
    balik = np.diag([-1.0, -1.0, 1.0, 1.0])
    J = {b.name: kali(balik, b.head_local) for b in rangka.data.bones}
    U = {b.name: kali(balik, b.tail_local) for b in rangka.data.bones}
    p = titik(u)
    M, skala = {}, {}
    # ---- the back: from a pelvis that rolls back to a chest that leans on the seat, as a chain of five
    tulang = ["spine05", "spine04", "spine03", "spine02", "spine01"]
    h0 = (J["upperleg01.L"] + J["upperleg01.R"]) / 2
    h1 = (p[HL] + p[HR]) / 2
    titik0 = [h0] + [J[t] for t in tulang[1:]] + [J["neck01"]]

    def rantai(a, s):
        o, at = [], h1
        for k in range(5):
            r = putar((1, 0, 0), a + (0.62, 0.52, 0.36, 0.24, 0.16)[k])[:3, :3] * s
            m = np.eye(4)
            m[:3, :3] = r
            m[:3, 3] = at - r @ titik0[k]
            o.append(m)
            at = kali(m, titik0[k + 1])
        return o, at

    a, s = 0.0, 1.0
    for _ in range(30):
        o, e = rantai(a, s)
        d0, d1 = e - h1, p[N] - h1
        a += np.arctan2(d1[2], d1[1]) - np.arctan2(d0[2], d0[1])
        s *= np.linalg.norm(d1[1:]) / np.linalg.norm(d0[1:])
    skala["punggung"] = s
    for t, m in zip(tulang, o):
        M[t] = m
    pinggul, dada = o[0], o[4]
    M["root"] = pinggul
    # ---- the head looks at the road
    tegak = putar((1, 0, 0), -0.02)
    leher = kali(dada, J["neck01"])
    kepala = tegak.copy()
    pusat = (J["head"] + U["head"]) / 2
    # its own neck decides how high the head stands; the point D only says how far ahead
    panjang = np.linalg.norm(J["head"] - J["neck01"])
    arah = satuan(p[D] - p[N] + [0, 0.012, -0.03])
    kepala[:3, 3] = leher + arah * panjang - tegak[:3, :3] @ J["head"]
    M["head"] = kepala
    lm, _ = ruas(J["neck01"], J["head"], (0, 1, 0), leher, kali(kepala, J["head"]), (0, 1, 0))
    for t, w in (("neck01", 0.0), ("neck02", 0.4), ("neck03", 0.8)):
        M[t] = campur(lm, geser(kali(lm, J["head"]) - kali(kepala, J["head"])) @ kepala, w * 0.6)
    for k, s_ in enumerate("LR"):
        x = -1.0 if k == 0 else 1.0
        n = lambda t: f"{t}.{s_}"
        # ---- the leg: the kneecap looks up, then ahead
        h, l, a, b = p[HL + k], p[K + k], p[A + k], p[B + k]
        rh, rl, ra, rb = J[n("upperleg01")], J[n("lowerleg01")], J[n("foot")], U[n("foot")]
        paha, skala["paha"] = ruas(rh, rl, (0, 1, 0), h, l, -(a - l))
        betis, skala["betis"] = ruas(rl, ra, (0, 1, 0), l, a, l - h)
        M[n("pelvis")] = pinggul
        M[n("upperleg01")] = M[n("upperleg02")] = paha
        M[n("lowerleg01")] = M[n("lowerleg02")] = betis
        kaki, _ = ruas(ra, rb, (0, 0, 1), a, a + satuan(b - a) * np.linalg.norm(rb - ra), (0, 0, 1))
        M[n("foot")] = M[n("toe1-1")] = kaki
        # ---- the arm
        s, e, w = p[SL + k], p[E + k], p[W + k]
        rs, re, rw = J[n("upperarm01")], J[n("lowerarm01")], J[n("wrist")]
        tekuk = w - e
        lengan, skala["lengan"] = ruas(rs, re, (0, 1, 0), s, e, tekuk)
        hasta0, skala["hasta"] = ruas(re, rw, (0, 1, 0), e, w, s - e)
        # the hand: fingers forward, thumb up, the palm to the middle of the wheel
        an = GENGGAM[k]
        c, q = np.cos(u["rebah"]), np.sin(u["rebah"])
        keluar = np.array([np.cos(an), np.sin(an) * q, np.sin(an) * c])
        lingkar = np.array([-np.sin(an), np.cos(an) * q, np.cos(an) * c]) * (1.0 if x > 0 else -1.0)
        maju = satuan(satuan(p[T + k] + keluar * 0.03 - w) * 0.55 + np.array([0, c, -q]) * 0.45)
        # at rest
        f0 = satuan(J[n("finger3-1")] - rw)
        l0 = J[n("finger2-1")] - J[n("finger5-1")]
        l0 = satuan(l0 - f0 * l0.dot(f0))
        maju = satuan(maju - lingkar * maju.dot(lingkar))
        R = np.stack([maju, lingkar, np.cross(maju, lingkar)], 1) @ np.stack([f0, l0, np.cross(f0, l0)], 1).T
        tangan = np.eye(4)
        tangan[:3, :3] = R
        tangan[:3, 3] = w - R @ rw
        # the palm of the right hand lies on l x f, that of the left on f x l
        telapak = np.cross(l0, f0) * x
        M[n("wrist")] = tangan
        # the forearm turns with the hand, more so near the wrist
        hasta1 = np.eye(4)
        g = bingkai(w - e, R @ satuan(l0))
        r0 = bingkai(rw - re, l0)
        hasta1[:3, :3] = g @ np.diag([skala["hasta"], 1, 1]) @ r0.T
        hasta1[:3, 3] = e - hasta1[:3, :3] @ re
        M[n("lowerarm01")] = campur(hasta0, hasta1, 0.30)
        M[n("lowerarm02")] = campur(hasta0, hasta1, 0.75)
        M[n("upperarm01")] = campur(geser(s - kali(dada, rs)) @ dada, lengan, 0.75)
        M[n("upperarm02")] = lengan
        c0 = J[n("clavicle")]
        bahu, skala["bahu"] = ruas(c0, rs, (0, 1, 0), kali(dada, c0), s, dada[:3, :3] @ [0, 1, 0])
        M[n("clavicle")] = bahu
        M[n("shoulder01")] = campur(bahu, geser(s - kali(dada, rs)) @ dada, 0.5)
        M[n("breast")] = dada
        # ---- the fingers close round the rim
        poros = np.cross(f0, telapak)
        for i in range(1, 6):
            if i > 1:
                M[n(f"metacarpal{i - 1}")] = tangan
            m = tangan
            lipat = (1.00, 1.15, 0.75)
            for j in range(1, 4):
                t = n(f"finger{i}-{j}")
                di = J[t]
                if i == 1:
                    # the thumb hooks over the rim and lies along its near side
                    kini = satuan(m[:3, :3] @ (U[t] - di))
                    ke = satuan(lingkar * (0.62, 0.78, 0.85)[j - 1] + maju * (0.55, 0.42, 0.30)[j - 1] - keluar * (0.32, 0.36, 0.42)[j - 1])
                    m = putar(np.cross(kini, ke), np.arccos(np.clip(kini @ ke, -1, 1)), kali(m, di)) @ m
                else:
                    m = m @ putar(poros, lipat[j - 1], di)
                    if j == 1:
                        # side by side, not spread
                        arah = U[t] - di
                        arah = arah - telapak * arah.dot(telapak)
                        sp = np.arctan2(np.dot(np.cross(satuan(arah), f0), telapak), np.dot(satuan(arah), f0))
                        m = m @ putar(telapak, sp * 0.75, di)
                M[t] = m
    # everything else of the rig belongs to the face
    for t in J:
        if t not in M:
            M[t] = kepala
    for t in M:
        M[t] = M[t] @ balik
    return M, p, skala


# which of the game's bones a bone of the rig goes with
def pembagian(nama):
    s = {"L": 0, "R": 1}.get(nama[-1]) if nama[-2:] in (".L", ".R") else None
    n = nama[:-2] if s is not None else nama
    q = lambda t: TULANG.index(t if s is None else f"{t}_{'lr'[s]}")
    satu = {"root": "pinggul", "spine05": "pinggul", "spine01": "dada", "spine02": "dada", "head": "kepala"}
    if n in satu:
        return {TULANG.index(satu[n]): 1.0}
    if n == "pelvis":
        return {0: 1.0}
    if n == "breast":
        return {1: 1.0}
    if n == "spine04":
        return {0: 0.67, 1: 0.33}
    if n == "spine03":
        return {0: 0.33, 1: 0.67}
    if n == "neck01":
        return {1: 0.75, 2: 0.25}
    if n == "neck02":
        return {1: 0.45, 2: 0.55}
    if n == "neck03":
        return {1: 0.15, 2: 0.85}
    if n == "clavicle":
        return {1: 0.8, q("lengan"): 0.2}
    if n == "shoulder01":
        return {1: 0.5, q("lengan"): 0.5}
    if n.startswith("upperarm"):
        return {q("lengan"): 1.0}
    if n.startswith("lowerarm"):
        return {q("hasta"): 1.0}
    if n == "wrist" or n.startswith(("finger", "metacarpal")):
        return {q("tangan"): 1.0}
    if n.startswith("upperleg"):
        return {q("paha"): 1.0}
    if n.startswith("lowerleg"):
        return {q("betis"): 1.0}
    if n in ("foot", "toe1-1"):
        return {q("kaki"): 1.0}
    if n == "orbicularis03":
        return {TULANG.index("kelopak"): 1.0}
    return {TULANG.index("kepala"): 1.0}


def pasang(o, M):
    """Moves the corners of one object to where the bones take them. Returns the weights on the game's bones."""
    me = o.data
    v = np.empty(len(me.vertices) * 3)
    me.vertices.foreach_get("co", v)
    v = v.reshape(-1, 3)
    nama = {g.index: g.name for g in o.vertex_groups}
    baru, berat, jumlah = np.zeros_like(v), np.zeros((len(v), len(TULANG))), np.zeros(len(v))
    for q in me.vertices:
        for g in q.groups:
            t = nama[g.group]
            if g.weight > 0 and t in M:
                baru[q.index] += g.weight * kali(M[t], v[q.index])
                jumlah[q.index] += g.weight
                for b, k in pembagian(t).items():
                    berat[q.index, b] += g.weight * k
    lepas = jumlah < 1e-6
    jumlah[lepas] = 1
    return v, baru / jumlah[:, None], berat / jumlah[:, None], lepas
