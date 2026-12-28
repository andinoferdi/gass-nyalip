"""Puts a car together from its table of lines (mpv.py, hatch.py).

Lines are (name of the view, points) and drawn for the right side only; a point is (a, b) or (a, b, rounding). Views: see Badan.pandang."""
from rangka import *


def buat(C, halus=True):
    M = Mobil(C)
    B, J, G = M.B, Jaring(), C["gambar"]
    h, ds = (0.055, 0.024) if halus else (0.16, 0.09)
    AS, RODA, BUSUR, zb = C["as"], C["roda"], C["busur"], C["bawah"]
    g = lambda v, p, r=0.03: B.garis(v, p, r, ds)
    tutup = lambda v, p, r=0.03: B.garis(v, p, r, ds, True)
    balik = lambda p: p[::-1]
    penuh = lambda p: sambung(p, balik(cermin(p)))
    setengah = lambda p: [*p, *[(-q[0], *q[1:]) for q in reversed(p) if q[0] > 0]]  # a drawing from the right to the middle, made whole
    kaca = dict(h=0.11 if halus else 0.35, bibir=False)

    # ---------- the lines two panels share
    a0 = np.degrees(np.arcsin((zb - RODA) / BUSUR))
    pada = lambda c, a: (c + BUSUR * np.cos(np.radians(a)), RODA + BUSUR * np.sin(np.radians(a)))
    busur = lambda c, a, b: B.pandang("s", [q[:2] for q in lengkung(c, RODA, BUSUR, a, b, None if halus else int(abs(b - a) / 14) + 2)])
    AD, AB = C["sudut"]  # where the bumpers meet the wheel arches
    depan, tengah_, blk = G["pintu_depan"], G["tiang_b"], G["pintu_blk"]
    pintu_depan, tiang_a, tiang_b, atap_b, pintu_blk = g("s", depan), g("s", G["tiang_a"]), g("s", tengah_), g("s", G["atap_b"]), g("s", blk)
    bawah1, bawah2 = g("s", [depan[-1], tengah_[-1]]), g("s", [tengah_[-1], blk[-1]])
    kap_sisi, kap_depan, lampu_ujung = g("a", G["kap_sisi"]), g("d", G["kap_depan"]), g("d", G["lampu_ujung"])
    ujung, lampu_bawah = g("s", G["ujung"]), g("d", G["lampu_bawah"])
    lampu_dalam = g("d", [G["lampu_bawah"][-1], G["kap_depan"][1]])
    seam_d = g("s", [G["ujung"][-1], *G["seam_d"], pada(AS, AD)])
    kaki, kaki2 = g("a", G["kaki"]), g("s", G["kaki2"])
    kaca_sisi, parit, pintu5 = g("a", G["kaca_sisi"]), g("a", G["parit"]), g("b", G["pintu5"])
    kaca_atas = g("a", setengah(G["kaca_atas"]))
    kaca_bawah = g("a", setengah(G["kaca_bawah"]))
    kap_blk = g("a", setengah(G["kap_blk"]))
    atap_blk = g("a", setengah([G["parit"][-1], G["atap_blk"]]))
    p5 = G["pintu5"][-1]
    seam_b = sambung(g("b", [p5, G["bemper_b"][0]]), g("s", [*G["bemper_b"][1], pada(-AS, AB)]))
    y0 = depan[-1][0]
    # ---------- windows and lamps
    kaca_d, kaca_b, kaca5 = tutup("s", G["kaca_d"]), tutup("s", G["kaca_b"]), tutup("b", setengah(G["kaca5"]))
    kaca_q = tutup("s", G["kaca_q"]) if "kaca_q" in G else None
    a, b, c = G["ekor_s"]
    ekor_s = sambung(g("b", a), g("s", b), g("b", c), g("b", [c[-1], a[0]]))
    ekor_p = tutup("b", G["ekor_p"])
    lampu = sambung(g("d", [*G["kap_depan"][1:-1], *G["lampu_ujung"]]), ujung, lampu_bawah, lampu_dalam)
    # ---------- what is painted on the panels
    hitam = lambda k: [(tutup("s", p, 0.006), HITAM) for p in G[k]]
    ambang = [(tutup("s", [(y0 - 0.005, zb + 0.001), (y0 - 0.005, depan[-1][1] - 0.017), (blk[-1][0], depan[-1][1] - 0.017), (blk[-1][0] - 0.10, zb + 0.001)], 0.01), HITAM)]
    bibir = lambda v, k: (penuh(B.garis(v, [*G[k], (C["bibir_x"], zb + 0.0015), (0, zb + 0.0015)], 0.02, min(ds, 0.05))), HITAM)
    kucing = tutup("b", G["mata_kucing"], 0.008)
    pita = [(penuh(g("b", G["pita"], 0.004)), PIANO)] if "pita" in G else []
    for s in (1, -1):
        m = (lambda p: p) if s > 0 else cermin
        ml = lambda L: [(m(p), k) for p, k in L]
        pd, pb = (PINTU_DR, PINTU_BR) if s > 0 else (PINTU_DL, PINTU_BL)
        lipat = [m(g("s", [(y, float(M.K[n](y))) for y in np.linspace(a, b, 24)])) for n, a, b in G["lipat"]] if halus else []
        # fender
        B.panel(J, "l", m(sambung(balik(seam_d), balik(ujung), kap_sisi, kaki, kaki2, pintu_depan, g("s", [depan[-1], (y0, zb)]), g("s", [(y0, zb), (AS - BUSUR * np.cos(np.radians(a0)), zb)]), balik(busur(AS, AD, 180 - a0)))), h=h, patah=lipat)
        # doors
        pintu1, pintu2 = sambung(tiang_a, tiang_b, balik(bawah1), balik(pintu_depan)), sambung(atap_b, pintu_blk, balik(bawah2), balik(tiang_b))
        for luar, lubang, b, cat, (y, z) in ((pintu1, kaca_d, pd, "hitam_d", G["gagang"][0]), (pintu2, kaca_b, pb, "hitam_b", G["gagang"][1])):
            B.panel(J, "l", m(luar), [m(lubang)], CAT, b, h=h, patah=lipat, tebal=0.03, lukis=ml(hitam(cat)) + [(M.cekung(y, z, s), HITAM)] * halus)
            M.kulit_dalam(J, "l", m(luar), [m(lubang)], b, halus)
            M.gagang(J, y, z, s, b, G.get("warna_gagang", CAT), halus)
        # the side frame: pillar, roof rail, quarter, sill
        lubang = [m(kaca_q)] if kaca_q is not None else []
        rangka = sambung(balik(kaki2), g("a", [G["kaki"][-1], G["kaca_bawah"][0]]), kaca_sisi, parit, pintu5, seam_b, balik(busur(-AS, a0, AB)), g("s", [(-AS + BUSUR * np.cos(np.radians(a0)), zb), (y0, zb)]), g("s", [(y0, zb), depan[-1]]), bawah1, bawah2, balik(pintu_blk), balik(atap_b), balik(tiang_a))
        B.panel(J, "l", m(rangka), [*lubang, m(ekor_s)], h=h, patah=lipat, lukis=ml(ambang + (hitam("hitam_q") if "hitam_q" in G else [])))
        M.kulit_dalam(J, "l", m(sambung(kaca_sisi, parit, pintu5, seam_b, balik(busur(-AS, a0, AB)), balik(pintu_blk), balik(atap_b), balik(tiang_a))), lubang, BODI, halus, 0.03 if halus else 0.06)
        for l, b in ((kaca_d, pd), (kaca_b, pb), (kaca_q, BODI)):
            if l is not None:
                B.panel(J, "l", m(l), jenis=KACA, bagian=b, dalam=0.006, **kaca)
        # a line under the windows
        for ((ya, za), (yb, z1)), b in zip(G["sabuk_kaca"], (pd, pb, BODI)):
            t = np.linspace(0, 1, 12 if halus else 3)
            pipa(J, m(B.pandang("s", np.stack([ya + (yb - ya) * t, za + (z1 - za) * t], 1), -0.001)), 0.0065, G["jenis_sabuk"], b, 6 if halus else 3, pipih=0.55, atas=(s, 0, 0))
        M.spion(J, s, halus)
        # head lamp
        l = m(lampu)
        M.bak(J, "d", l, 0.062, PIANO, BODI, 0.10)
        B.panel(J, "d", l, jenis=LENSA, h=0.08 if halus else 0.25, dalam=0.001, bibir=False)
        for x, z, r in G["proyektor"]:
            M.proyektor(J, m(B.pandang("d", [(x, z)], 0.042))[0], r, BODI, halus)
        pipa(J, m(np.concatenate([M.garis_dalam(v, p, 0.012, ds=ds * 1.5) for v, p in G["led"]])), 0.0052, LED, BODI, 6 if halus else 3)
        pipa(J, m(M.garis_dalam("s", G["sein"], 0.014)), 0.007, SEIN, BODI, 6 if halus else 3)
        # tail lamp: a piece on the body, a piece on the tailgate
        for l, b in ((ekor_s, BODI), (ekor_p, BAGASI)):
            M.bak(J, "b", m(l), 0.035, PIANO, b, 0.10)
            B.panel(J, "b", m(l), jenis=LENSA_M, bagian=b, h=0.08 if halus else 0.25, dalam=0.0, bibir=False)
        for jenis, b, L in G["ekor"]:
            pipa(J, m(np.concatenate([M.garis_dalam(v, p, 0.012, ds=ds * 1.5) for v, p in L])), 0.0062 if jenis == LAMPU_M else 0.010, jenis, b, 6 if halus else 3)
        # fog lamp
        x, z, r = G["lampu_kabut"]
        M.proyektor(J, m(B.pandang("d", [(x, z)], 0.040))[0], r, BUMPER_D, halus)
        if "led_kabut" in G:
            pipa(J, m(M.garis_dalam("d", G["led_kabut"], 0.012)), 0.0055, LED, BUMPER_D, 6 if halus else 3)
    # ---------- the middle: bonnet, windscreen, roof, tailgate
    B.panel(J, "l", sambung(kap_depan, lampu_ujung, kap_sisi, kap_blk, balik(cermin(kap_sisi)), balik(cermin(lampu_ujung)), balik(cermin(kap_depan))), jenis=CAT, bagian=KAP, h=h)
    B.panel(J, "l", sambung(kaca_sisi, kaca_atas, balik(cermin(kaca_sisi)), balik(kaca_bawah)), jenis=KACA, dalam=0.003, **kaca)
    ujung_ = g("a", [G["kaki"][-1], G["kaca_bawah"][0]])
    B.panel(J, "l", sambung(kaca_bawah, balik(cermin(ujung_)), balik(cermin(kaki)), balik(kap_blk), kaki, ujung_), jenis=HITAM, h=h, dalam=0.010)
    atap = sambung(parit, atap_blk, balik(cermin(parit)), balik(kaca_atas))
    B.panel(J, "l", atap, jenis=CAT, h=h)
    M.kulit_dalam(J, "l", atap, [], BODI, halus, 0.03 if halus else 0.05)
    if "ambang_bagasi" in G:
        # A sedan's rear glass stays in the frame when the boot opens.
        edge = g("b", setengah([G["pintu5"][2], (0, G["ambang_bagasi"])]))
        q = g("b", G["pintu5"][:3])
        frame = sambung(balik(atap_blk), q, edge, balik(cermin(q)))
        B.panel(J, "b", frame, [kaca5], CAT, BODI, h=h)
        M.kulit_dalam(J, "b", frame, [kaca5], BODI, halus)
        B.panel(J, "b", kaca5, jenis=KACA, bagian=BODI, dalam=0.005, **kaca)
        q = g("b", G["pintu5"][2:])
        pintu = sambung(balik(edge), q, g("b", [p5, (-p5[0], p5[1])]), balik(cermin(q)))
        B.panel(J, "b", pintu, [ekor_p, cermin(ekor_p)], CAT, BAGASI, h=h)
        M.kulit_dalam(J, "b", pintu, [], BAGASI, halus)
    else:
        z5 = G["pintu5"][0]
        pintu = sambung(g("b", [(-z5[0], z5[1]), (0, z5[1] + 0.022), z5[:2]]), pintu5, g("b", [p5, (-p5[0], p5[1])]), balik(cermin(pintu5)))
        B.panel(J, "b", pintu, [kaca5, ekor_p, cermin(ekor_p)], CAT, BAGASI, h=h, lukis=pita)
        M.kulit_dalam(J, "b", pintu, [kaca5], BAGASI, halus)
        B.panel(J, "b", kaca5, jenis=KACA, bagian=BAGASI, dalam=0.005, **kaca)
    # ---------- bumpers
    gril, kabut = tutup("d", setengah(G["gril"])), tutup("d", G["kabut"], 0.02)
    kisi = [B.garis("d", setengah(G["kisi"]), 0.012, min(ds, 0.04), True)] if "kisi" in G else []
    tengah = G["lampu_bawah"][-1]
    ad, ab = AS + BUSUR * np.cos(np.radians(a0)), -AS - BUSUR * np.cos(np.radians(a0))
    bemper = sambung(g("d", [(0, tengah[1] - 0.004), tengah[:2]]), balik(lampu_bawah), seam_d, balik(busur(AS, a0, AD)), g("s", [(ad, zb), (C["yf"] - 0.31, zb)]), g("d", [(0.70, zb), (0, zb)]))
    B.panel(J, "d", penuh(bemper), [gril, *kisi, kabut, cermin(kabut)], CAT, BUMPER_D, h=min(h, 0.11), tebal=0.055, lukis=[bibir("d", "bibir_d")])
    for l, b in ((gril, 0.05), *[(k, 0.05) for k in kisi], (kabut, 0.055), (cermin(kabut), 0.055)):
        B.panel(J, "d", l, jenis=HITAM, bagian=BUMPER_D, h=0.12, dalam=b - 0.004, bibir=False)
    bemper = sambung(g("b", [(0, p5[1]), p5[:2]]), seam_b, busur(-AS, AB, 180 - a0), g("s", [(ab, zb), (C["yr"] + 0.305, zb)]), g("b", [(0.70, zb), (0, zb)]))
    B.panel(J, "b", penuh(bemper), [], CAT, BUMPER_B, h=h, lukis=[bibir("b", "bibir_b"), (kucing, LAMPU_M), (cermin(kucing), LAMPU_M)])
    # ---------- grille and the strip between the lamps
    M.bilah(J, gril, np.linspace(*G["bilah"]), 0.0085, 0.020, PIANO, BUMPER_D, seg=6 if halus else 3, langkah=0.05 if halus else 0.2)
    for z, r, jenis in G.get("palang", ()):
        M.bilah(J, gril, [z], r, 0.010, jenis, BUMPER_D, pipih=0.9, seg=8 if halus else 3, langkah=0.05 if halus else 0.2)
    if "hias" in G:
        jenis, p = G["hias"]
        pipa(J, g("d", setengah(p)[::-1], 0.02) + np.array([0, 0.002, 0]), 0.0075, jenis, BUMPER_D, 6 if halus else 3)
    for k in kisi:
        M.bilah(J, k, G["bilah_kisi"], 0.006, 0.018, PIANO, BUMPER_D, seg=6 if halus else 3, langkah=0.05 if halus else 0.2)
    q = G["kap_depan"]
    alis = sambung(g("d", setengah([q[1], q[0]])[::-1]), balik(lampu_dalam), g("d", [tengah[:2], (0, tengah[1] - 0.004), (-tengah[0], tengah[1])]), cermin(lampu_dalam))
    B.panel(J, "d", alis, jenis=PIANO, h=0.11, dalam=0.012, bibir=False)
    z, r, jenis = G["alis"]
    pipa(J, M.garis_dalam("d", [(-q[1][0] - 0.006, z), (0, z + 0.002), (q[1][0] + 0.006, z)], 0.004, ds=0.05 if halus else 0.2), r, jenis, BODI, 6 if halus else 3, pipih=0.6)
    # ---------- plates, the bar over the rear one, spoiler with the third brake lamp, wipers, aerial
    zd, zp, zg = G["pelat"]
    M.pelat(J, np.array([0, float(M.K["muka"](zd)) + 0.004, zd]), 0.0, BUMPER_D, 1)
    M.pelat(J, np.array([0, float(M.K["buntut"](zp)) - 0.006, zp]), 0.0, BAGASI, -1)
    balok(J, (0, float(M.K["buntut"](zg)) + 0.002, zg), (0.52, 0.035, 0.030), G.get("jenis_palang", HITAM), BAGASI, 0.010, 3)
    if G["sayap"]:
        y, z, w, d = G["sayap"]
        R = putar_x(0.13)
        balok(J, (0, y, z), (w, d, 0.034), CAT, BAGASI, 0.0165, 7 if halus else 3, putar=R, ubah=lambda u, q: q + np.stack([0 * u[:, 0], 0.055 * u[:, 0] ** 2, -0.024 * u[:, 0] ** 2], 1))
        balok(J, np.array([0, y, z]) + R @ np.array([0, -d / 2 + 0.002, 0]), (0.30, 0.010, 0.014), LAMPU_M, BAGASI, 0.004, 2, putar=R)
    for w in G["wiper"]:
        M.wiper(J, *w)
    y, z = G["antena"]
    pipa(J, [(0, y, z), (0, y - 0.04, z + 0.078), (0, y - 0.08, z + 0.153)], [0.011, 0.004, 0.0025], HITAM, BODI, 6 if halus else 3)
    M.kabin(J, halus)
    M.kolong(J, halus)
    M.ruang_mesin(J, halus)
    M.roda(J, halus)
    return M, J
