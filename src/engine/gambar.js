// Every painted picture of the world on two sheets: shop signs, road signs and banners on the first, batik, sarongs, woven bamboo and truck paintings on the second.
// They are drawn by code while the page loads (main.js), and the models take their place on the sheet from here. Shop names are made up; place names are those along the road.
const SIZE = 2048;
// x, y, width, height on the sheet, y from the top
const PLACE = {
  gapura: [0, 0, 0, 1280, 256],
  warung: [0, 1280, 0, 768, 256],
  kopi: [0, 0, 256, 768, 256],
  ikan: [0, 768, 256, 768, 256],
  degan: [0, 1536, 256, 512, 256],
  tpi: [0, 0, 512, 1024, 256],
  merdeka: [0, 1024, 512, 1024, 256],
  ronda: [0, 0, 768, 512, 256],
  musholla: [0, 512, 768, 768, 256],
  toko: [0, 1280, 768, 768, 256],
  arahkota: [0, 0, 1024, 640, 384],
  arahpantai: [0, 640, 1024, 640, 384],
  evakuasi: [0, 1280, 1024, 384, 384],
  ombak: [0, 1664, 1024, 384, 384],
  tebing: [0, 0, 1408, 512, 256],
  proyek: [0, 512, 1408, 512, 256],
  parkir: [0, 1024, 1408, 256, 256],
  bensin: [0, 1280, 1408, 256, 256],
  renceng: [0, 1536, 1408, 512, 256],
  batas40: [0, 0, 1664, 256, 256],
  batas60: [0, 256, 1664, 256, 256],
  stop: [0, 512, 1664, 256, 256],
  bakso: [0, 768, 1664, 512, 256],
  jembatan: [0, 1280, 1664, 512, 256],
  polisi: [0, 1792, 1664, 256, 128],
  plat: [0, 1792, 1792, 256, 64],
  plat2: [0, 1792, 1856, 256, 64],
  selamat: [0, 0, 1920, 1280, 128],
  botol: [0, 1280, 1920, 256, 128],
  jendela: [0, 1536, 1920, 256, 128],
  plat3: [0, 1792, 1920, 256, 64],
  kawung: [1, 0, 0, 512, 512],
  parang: [1, 512, 0, 512, 512],
  mega: [1, 1024, 0, 512, 512],
  bunga: [1, 1536, 0, 512, 512],
  sarung: [1, 0, 512, 512, 512],
  sarung2: [1, 512, 512, 512, 512],
  lurik: [1, 1024, 512, 512, 512],
  gedek: [1, 1536, 512, 512, 512],
  truk: [1, 0, 1024, 1024, 512],
  truk2: [1, 1024, 1024, 1024, 512],
  samping: [1, 0, 1536, 1024, 256],
  samping2: [1, 1024, 1536, 1024, 256],
  tikar: [1, 0, 1792, 256, 256],
  terpal: [1, 256, 1792, 256, 256],
  ubin: [1, 512, 1792, 256, 256],
  karung: [1, 768, 1792, 256, 256],
  kaus: [1, 1024, 1792, 256, 256],
  loreng: [1, 1280, 1792, 256, 256],
  lukis: [1, 1536, 1792, 512, 256],
};
export const spot = (name) => {
  const p = PLACE[name];
  if (!p) throw new Error("gambar tidak ada: " + name);
  const [l, x, y, w, h] = p,
    e = 2.5;
  return {
    id: 4 + l,
    uv: (s, t) => [
      (x + e + s * (w - 2 * e)) / SIZE,
      (y + e + (1 - t) * (h - 2 * e)) / SIZE,
    ],
  };
};

const seeded = (a) => () => {
  a = (a + 0x6d2b79f5) | 0;
  let t = Math.imul(a ^ (a >>> 15), 1 | a);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const HEAVY = '"Arial Black", "Segoe UI Black", Impact, sans-serif',
  ROAD = '"Bahnschrift", "Arial Narrow", Arial, sans-serif',
  HAND = '"Segoe Print", "Comic Sans MS", cursive, sans-serif',
  SLAB = 'Rockwell, "Georgia", serif';

export function lukis(make) {
  const sheet = [0, 1].map(() => {
      const c = make(SIZE, SIZE),
        g = c.getContext("2d");
      g.fillStyle = "#777";
      g.fillRect(0, 0, SIZE, SIZE);
      return [c, g];
    }),
    // paints one picture in its own frame, origin at its upper left corner
    on = (name, f) => {
      const [l, x, y, w, h] = PLACE[name],
        g = sheet[l][1];
      g.save();
      g.beginPath();
      g.rect(x, y, w, h);
      g.clip();
      g.translate(x, y);
      f(g, w, h);
      g.restore();
    },
    fill = (g, c, w, h) => {
      g.fillStyle = c;
      g.fillRect(0, 0, w, h);
    },
    // one line of letters, as wide as allowed at most
    text = (g, s, x, y, px, c, { font = HEAVY, max = 0, align = "center", edge = 0, ink = "#111", bold = "", tilt = 0 } = {}) => {
      g.save();
      g.translate(x, y);
      if (tilt) g.rotate(tilt);
      g.font = `${bold} ${px}px ${font}`;
      g.textAlign = align;
      g.textBaseline = "middle";
      const w = g.measureText(s).width;
      if (max && w > max) g.scale(max / w, 1);
      if (edge) {
        g.lineWidth = edge;
        g.lineJoin = "round";
        g.strokeStyle = ink;
        g.strokeText(s, 0, 0);
      }
      g.fillStyle = c;
      g.fillText(s, 0, 0);
      g.restore();
    },
    // sun-bleached, streaked and dusty, so that nothing looks printed yesterday
    worn = (g, w, h, seed, k = 1) => {
      const r = seeded(seed);
      for (let i = 0; i < 60 * k; i++) {
        const x = r() * w,
          l = (0.2 + 0.8 * r()) * h;
        g.fillStyle = r() < 0.5 ? `rgba(70,52,34,${0.05 * r()})` : `rgba(255,250,235,${0.06 * r()})`;
        g.fillRect(x, r() * h * 0.4, 1 + 5 * r(), l);
      }
      const e = g.createLinearGradient(0, 0, 0, h);
      e.addColorStop(0, "rgba(255,248,230,.10)");
      e.addColorStop(0.6, "rgba(120,90,60,0)");
      e.addColorStop(1, "rgba(80,56,32,.22)");
      g.fillStyle = e;
      g.fillRect(0, 0, w, h);
    },
    disc = (g, x, y, r, c) => {
      g.fillStyle = c;
      g.beginPath();
      g.arc(x, y, r, 0, 7);
      g.fill();
    },
    poly = (g, P, c) => {
      g.fillStyle = c;
      g.beginPath();
      P.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
      g.closePath();
      g.fill();
    },
    frame = (g, w, h, c, b, i = 0) => {
      g.strokeStyle = c;
      g.lineWidth = b;
      g.strokeRect(i + b / 2, i + b / 2, w - 2 * i - b, h - 2 * i - b);
    },
    arrow = (g, x, y, s, a, c) => {
      g.save();
      g.translate(x, y);
      g.rotate(a);
      poly(g, [[-0.13 * s, 0.5 * s], [-0.13 * s, -0.1 * s], [-0.4 * s, 0.1 * s], [-0.4 * s, -0.12 * s], [0, -0.5 * s], [0.4 * s, -0.12 * s], [0.4 * s, 0.1 * s], [0.13 * s, -0.1 * s], [0.13 * s, 0.5 * s]], c);
      g.restore();
    },
    fish = (g, x, y, s, c) => {
      g.fillStyle = c;
      g.beginPath();
      g.ellipse(x, y, s, s * 0.42, 0, 0, 7);
      g.fill();
      poly(g, [[x + s * 0.8, y], [x + s * 1.45, y - s * 0.46], [x + s * 1.3, y], [x + s * 1.45, y + s * 0.46]], c);
      disc(g, x - s * 0.62, y - s * 0.1, s * 0.09, "#fff");
      disc(g, x - s * 0.62, y - s * 0.1, s * 0.05, "#111");
    },
    cup = (g, x, y, s) => {
      poly(g, [[x - s, y - s * 0.6], [x + s, y - s * 0.6], [x + s * 0.72, y + s * 0.8], [x - s * 0.72, y + s * 0.8]], "#f4efe2");
      g.fillStyle = "#3a1d0d";
      g.beginPath();
      g.ellipse(x, y - s * 0.6, s, s * 0.24, 0, 0, 7);
      g.fill();
      g.strokeStyle = "#f4efe2";
      g.lineWidth = s * 0.22;
      g.beginPath();
      g.arc(x + s * 1.02, y, s * 0.42, -1.3, 1.5);
      g.stroke();
    },
    palm = (g, x, y, s, c) => {
      g.strokeStyle = c;
      g.lineWidth = s * 0.09;
      g.beginPath();
      g.moveTo(x, y);
      g.quadraticCurveTo(x + s * 0.12, y - s * 0.6, x + s * 0.3, y - s);
      g.stroke();
      g.lineWidth = s * 0.07;
      for (let i = 0; i < 8; i++) {
        const a = -2.9 + i * 0.4;
        g.beginPath();
        g.moveTo(x + s * 0.3, y - s);
        g.quadraticCurveTo(x + s * 0.3 + Math.cos(a) * s * 0.4, y - s + Math.sin(a) * s * 0.4 - s * 0.08, x + s * 0.3 + Math.cos(a) * s * 0.66, y - s + Math.sin(a) * s * 0.5 + s * 0.22);
        g.stroke();
      }
    };

  on("gapura", (g, w, h) => {
    fill(g, "#0f5a2c", w, h);
    frame(g, w, h, "#e9c23a", 12, 8);
    text(g, "SELAMAT DATANG", w / 2, 84, 84, "#ffffff", { max: w - 120 });
    text(g, "DI PANTAI DLODO · TULUNGAGUNG", w / 2, 180, 66, "#f5d033", { max: w - 120 });
    worn(g, w, h, 1);
  });
  on("selamat", (g, w, h) => {
    fill(g, "#0f5a2c", w, h);
    text(g, "SELAMAT JALAN · HATI-HATI DI JALAN", w / 2, h / 2 + 4, 70, "#f5d033", { max: w - 80 });
    worn(g, w, h, 2);
  });
  on("warung", (g, w, h) => {
    fill(g, "#f2c21b", w, h);
    poly(g, [[0, 0], [w, 0], [w, 62], [0, 92]], "#b3150f");
    text(g, "WARUNG MBOK SRI", w / 2, 44, 60, "#fff", { max: w - 60 });
    text(g, "PECEL · RAWON · SOTO AYAM", w / 2, 138, 50, "#7a0f0a", { max: w - 60 });
    text(g, "KOPI · ES TEH · ES JERUK", w / 2, 208, 46, "#14502a", { max: w - 60 });
    worn(g, w, h, 3, 2);
  });
  on("kopi", (g, w, h) => {
    fill(g, "#2a1408", w, h);
    cup(g, 116, 132, 62);
    text(g, "WARUNG KOPI", w * 0.62, 82, 74, "#f7e3b0", { max: w * 0.66 });
    text(g, "TEBING SINE", w * 0.62, 164, 64, "#f2b01c", { max: w * 0.62 });
    text(g, "gorengan · mie rebus · es degan", w * 0.62, 222, 32, "#fff", { font: HAND, max: w * 0.66 });
    worn(g, w, h, 4);
  });
  on("ikan", (g, w, h) => {
    fill(g, "#0b4f8a", w, h);
    poly(g, [[0, h], [w, h], [w, 196], [0, 214]], "#e4d9b4");
    fish(g, 130, 100, 78, "#f28a1c");
    text(g, "IKAN BAKAR", w * 0.64, 70, 78, "#ffe14a", { max: w * 0.62, edge: 8, ink: "#062b4d" });
    text(g, "PAK NO", w * 0.64, 150, 66, "#fff", { max: w * 0.4 });
    text(g, "CUMI · UDANG · LOBSTER · KEPITING", w / 2, 230, 36, "#8a1410", { max: w - 50 });
    worn(g, w, h, 5);
  });
  on("degan", (g, w, h) => {
    fill(g, "#1c7a34", w, h);
    disc(g, 96, 146, 66, "#7fbf3f");
    disc(g, 96, 118, 34, "#f6f3e4");
    text(g, "ES DEGAN", w * 0.63, 92, 70, "#fff", { max: w * 0.62 });
    text(g, "KELAPA MUDA", w * 0.63, 162, 42, "#ffe45c", { max: w * 0.62 });
    text(g, "Rp10.000", w * 0.63, 218, 40, "#fff", { font: HAND, max: w * 0.5 });
    worn(g, w, h, 6);
  });
  on("tpi", (g, w, h) => {
    fill(g, "#e8eef2", w, h);
    poly(g, [[0, 0], [w, 0], [w, 24], [0, 24]], "#0d5b9c");
    poly(g, [[0, h], [w, h], [w, h - 24], [0, h - 24]], "#0d5b9c");
    text(g, "TEMPAT PELELANGAN IKAN", w / 2, 96, 78, "#0b3d6e", { max: w - 80 });
    text(g, "NELAYAN PANTAI SINE · KAB. TULUNGAGUNG", w / 2, 178, 44, "#1b1b1b", { max: w - 90, font: ROAD, bold: "bold" });
    worn(g, w, h, 7);
  });
  on("merdeka", (g, w, h) => {
    fill(g, "#f5f2ea", w, h);
    poly(g, [[0, 0], [w, 0], [w, 84], [w * 0.7, 108], [w * 0.35, 76], [0, 104]], "#c4120c");
    text(g, "DIRGAHAYU REPUBLIK INDONESIA", w / 2, 46, 62, "#fff", { max: w - 70 });
    text(g, "KE-81", w * 0.2, 172, 104, "#c4120c", { max: w * 0.32 });
    text(g, "17 AGUSTUS 1945 – 17 AGUSTUS 2026", w * 0.66, 148, 40, "#8b0f0a", { max: w * 0.6, font: ROAD, bold: "bold" });
    text(g, "KARANG TARUNA DESA KALIBATUR", w * 0.66, 206, 38, "#222", { max: w * 0.6, font: ROAD, bold: "bold" });
    worn(g, w, h, 8, 2);
  });
  on("ronda", (g, w, h) => {
    fill(g, "#f3f0e2", w, h);
    frame(g, w, h, "#0d6b34", 14, 6);
    text(g, "POS KAMLING", w / 2, 92, 72, "#0d5b2c", { max: w - 70 });
    text(g, "RT 02 / RW 01", w / 2, 176, 56, "#b3150f", { max: w - 110 });
    worn(g, w, h, 9);
  });
  on("musholla", (g, w, h) => {
    fill(g, "#0c5b3b", w, h);
    frame(g, w, h, "#e6c75a", 10, 10);
    for (const x of [92, w - 92]) {
      g.save();
      g.translate(x, h / 2);
      g.strokeStyle = "#e6c75a";
      g.lineWidth = 8;
      for (let i = 0; i < 2; i++) {
        g.rotate(Math.PI / 4);
        g.strokeRect(-38, -38, 76, 76);
      }
      disc(g, 0, 0, 16, "#e6c75a");
      g.restore();
    }
    text(g, "MUSHOLLA", w / 2, 92, 64, "#f8f3dc", { max: w - 300 });
    text(g, "AL-IKHLAS", w / 2, 172, 76, "#f0d468", { max: w - 300 });
    worn(g, w, h, 10);
  });
  on("toko", (g, w, h) => {
    fill(g, "#c31f1a", w, h);
    poly(g, [[0, 170], [w, 150], [w, h], [0, h]], "#fff");
    text(g, "TOKO SUMBER REJEKI", w / 2, 80, 70, "#fff", { max: w - 50 });
    text(g, "SEMBAKO · PULSA · GAS LPG · AIR GALON", w / 2, 208, 38, "#a51612", { max: w - 50, font: ROAD, bold: "bold" });
    worn(g, w, h, 11, 2);
  });
  const green = (g, w, h, rows) => {
    fill(g, "#0a6a3a", w, h);
    frame(g, w, h, "#f4f7f2", 9, 9);
    rows.forEach(([a, s, km], i) => {
      const y = 70 + (i * (h - 80)) / rows.length + (h - 80) / rows.length / 4;
      arrow(g, 74, y, 76, a, "#f7faf5");
      text(g, s, 134, y, 62, "#f7faf5", { font: ROAD, bold: "bold", align: "left", max: w - 134 - 130 });
      text(g, km, w - 36, y, 58, "#f7faf5", { font: ROAD, bold: "bold", align: "right", max: 110 });
      if (i) {
        g.fillStyle = "#f4f7f2";
        g.fillRect(9, y - (h - 80) / rows.length / 2, w - 18, 4);
      }
    });
  };
  on("arahkota", (g, w, h) => {
    green(g, w, h, [[-Math.PI / 2, "Tulungagung", "34"], [0, "Pantai Sine", "6"], [0, "Blitar", "58"]]);
  });
  on("arahpantai", (g, w, h) => {
    fill(g, "#6b3d1c", w, h);
    frame(g, w, h, "#f6f1e4", 9, 9);
    [[-Math.PI / 2, "PANTAI DLODO"], [0, "TEBING JLS"], [0, "PANTAI SINE"]].forEach(([a, s], i) => {
      arrow(g, 72, 78 + i * 114, 72, a, "#fbf6ea");
      text(g, s, 132, 78 + i * 114, 60, "#fbf6ea", { font: ROAD, bold: "bold", align: "left", max: w - 180 });
    });
  });
  on("evakuasi", (g, w, h) => {
    fill(g, "#e2650c", w, h);
    frame(g, w, h, "#fff", 9, 10);
    // the wave and the hill, and one who runs up it
    g.fillStyle = "#fff";
    g.beginPath();
    g.moveTo(26, 250);
    for (let i = 0; i <= 30; i++) g.lineTo(26 + i * 6, 250 - 90 * Math.sin((i / 30) * 2.2) * (i / 30));
    g.quadraticCurveTo(150, 178, 170, 250);
    g.fill();
    poly(g, [[200, 250], [356, 250], [356, 120]], "#fff");
    disc(g, 262, 100, 17, "#fff");
    g.strokeStyle = "#fff";
    g.lineWidth = 15;
    g.lineCap = "round";
    for (const P of [[[256, 122], [240, 172]], [[240, 172], [272, 192], [262, 216]], [[240, 172], [214, 196], [196, 190]], [[254, 132], [286, 150], [304, 134]], [[252, 134], [224, 142], [214, 162]]]) {
      g.beginPath();
      P.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
      g.stroke();
    }
    text(g, "JALUR EVAKUASI", w / 2, 294, 40, "#fff", { max: w - 50 });
    text(g, "TSUNAMI", w / 2, 342, 44, "#fff", { max: w - 90 });
  });
  on("ombak", (g, w, h) => {
    fill(g, "#f7f5ef", w, h);
    poly(g, [[0, 0], [w, 0], [w, 96], [0, 96]], "#c4120c");
    text(g, "BAHAYA!", w / 2, 50, 70, "#fff", { max: w - 40 });
    text(g, "DILARANG MANDI", w / 2, 148, 50, "#111", { max: w - 36 });
    text(g, "DI LAUT", w / 2, 208, 54, "#111", { max: w - 80 });
    text(g, "OMBAK BESAR", w / 2, 276, 52, "#c4120c", { max: w - 36 });
    text(g, "POKDARWIS KALIBATUR", w / 2, 342, 28, "#333", { max: w - 50, font: ROAD, bold: "bold" });
    worn(g, w, h, 12);
  });
  on("tebing", (g, w, h) => {
    fill(g, "#f6c515", w, h);
    frame(g, w, h, "#111", 12, 6);
    poly(g, [[34, 204], [98, 60], [162, 204]], "#111");
    poly(g, [[52, 193], [98, 88], [144, 193]], "#f6c515");
    text(g, "!", 98, 154, 84, "#111");
    text(g, "AWAS TEBING", w * 0.65, 76, 56, "#111", { max: w * 0.58 });
    text(g, "DILARANG MENDEKAT", w * 0.65, 142, 42, "#111", { max: w * 0.6 });
    text(g, "RAWAN LONGSOR", w * 0.65, 200, 44, "#b3150f", { max: w * 0.58 });
    worn(g, w, h, 13);
  });
  on("proyek", (g, w, h) => {
    fill(g, "#e56a10", w, h);
    frame(g, w, h, "#111", 12, 6);
    text(g, "HATI-HATI", w / 2, 62, 66, "#111", { max: w - 80 });
    text(g, "ADA PEKERJAAN JALAN", w / 2, 134, 50, "#111", { max: w - 60 });
    text(g, "MOHON MAAF PERJALANAN ANDA TERGANGGU", w / 2, 200, 30, "#111", { max: w - 60, font: ROAD, bold: "bold" });
    worn(g, w, h, 14);
  });
  on("parkir", (g, w, h) => {
    fill(g, "#f4f1e6", w, h);
    poly(g, [[0, 0], [w, 0], [w, 96], [0, 96]], "#0e4fa0");
    text(g, "PARKIR", w / 2, 52, 60, "#fff", { max: w - 30 });
    text(g, "MOTOR 3.000", w / 2, 144, 40, "#111", { font: HAND, bold: "bold", max: w - 30 });
    text(g, "MOBIL 5.000", w / 2, 206, 40, "#111", { font: HAND, bold: "bold", max: w - 30 });
    worn(g, w, h, 15);
  });
  on("bensin", (g, w, h) => {
    fill(g, "#fdfdf8", w, h);
    frame(g, w, h, "#c4120c", 10, 4);
    text(g, "BENSIN", w / 2, 74, 62, "#c4120c", { max: w - 40 });
    text(g, "ECERAN", w / 2, 134, 44, "#111", { max: w - 60 });
    text(g, "1 LT  12.000", w / 2, 200, 36, "#0d4a96", { font: HAND, bold: "bold", max: w - 40 });
    worn(g, w, h, 16);
  });
  // strips of sachets as they hang in every small shop
  on("renceng", (g, w, h) => {
    fill(g, "#2b2118", w, h);
    const C = [["#c4120c", "#fff", "KOPI"], ["#f2b01c", "#7a0f0a", "JAHE"], ["#0d6bb0", "#fff", "SUSU"], ["#13803a", "#ffe45c", "TEH"], ["#5a2a10", "#f7e3b0", "MOKA"], ["#e85a9a", "#fff", "SABUN"], ["#7b2fa0", "#fff", "BUBUK"], ["#f7f5ef", "#c4120c", "MICIN"]];
    for (let i = 0; i < 8; i++)
      for (let j = 0; j < 4; j++) {
        const [a, b, s] = C[(i * 3) % 8];
        g.fillStyle = a;
        g.fillRect(i * 64 + 3, j * 64 + 2, 58, 60);
        disc(g, i * 64 + 32, j * 64 + 40, 14, b);
        text(g, s, i * 64 + 32, j * 64 + 15, 17, b, { max: 52 });
        g.fillStyle = "rgba(255,255,255,.35)";
        g.fillRect(i * 64 + 8, j * 64 + 2, 7, 60);
      }
  });
  const round = (g, w, rim, face) => {
    fill(g, "#9a9a96", w, w);
    disc(g, w / 2, w / 2, w * 0.5, rim);
    disc(g, w / 2, w / 2, w * 0.38, face);
  };
  on("batas40", (g, w) => {
    round(g, w, "#c4120c", "#fdfdf8");
    text(g, "40", w / 2, w / 2 + 6, 128, "#111", { font: ROAD, bold: "bold" });
  });
  on("batas60", (g, w) => {
    round(g, w, "#c4120c", "#fdfdf8");
    text(g, "60", w / 2, w / 2 + 6, 128, "#111", { font: ROAD, bold: "bold" });
  });
  on("stop", (g, w) => {
    round(g, w, "#c4120c", "#fdfdf8");
    text(g, "S", w / 2, w / 2 + 8, 150, "#111", { font: ROAD, bold: "bold" });
    g.strokeStyle = "#c4120c";
    g.lineWidth = 24;
    g.beginPath();
    g.moveTo(w * 0.2, w * 0.2);
    g.lineTo(w * 0.8, w * 0.8);
    g.stroke();
  });
  on("bakso", (g, w, h) => {
    fill(g, "#0f63ad", w, h);
    text(g, "BAKSO", w / 2, 84, 104, "#ffe14a", { max: w - 60, edge: 10, ink: "#b3150f" });
    text(g, "MIE AYAM · CAK DI", w / 2, 188, 54, "#fff", { max: w - 50 });
    worn(g, w, h, 17);
  });
  on("jembatan", (g, w, h) => {
    fill(g, "#0a4f96", w, h);
    frame(g, w, h, "#fff", 8, 8);
    text(g, "JEMBATAN DLODO", w / 2, 88, 70, "#fff", { font: ROAD, bold: "bold", max: w - 70 });
    text(g, "JALUR LINTAS SELATAN", w / 2, 172, 48, "#fff", { font: ROAD, bold: "bold", max: w - 70 });
  });
  // the tape of the police round the cliff edge
  on("polisi", (g, w, h) => {
    fill(g, "#f7cf12", w, h);
    text(g, "DILARANG MELINTAS", w / 2, h / 2 + 3, 46, "#111", { max: w - 12 });
  });
  for (const [n, s, c, k] of [["plat", "AG 8127 RT", "#f4f4ee", "#15171a"], ["plat2", "AG 2946 SK", "#f4f4ee", "#15171a"], ["plat3", "AG 7305 UT", "#f2c21b", "#15171a"]])
    on(n, (g, w, h) => {
      fill(g, c, w, h);
      frame(g, w, h, k, 3, 2);
      text(g, s, w / 2, h / 2 - 3, 46, k, { font: ROAD, bold: "bold", max: w - 20 });
      text(g, "11·29", w / 2, h - 8, 12, k, { font: ROAD, bold: "bold" });
    });
  on("botol", (g, w, h) => {
    const C = ["#c4120c", "#13803a", "#e56a10", "#0d6bb0"];
    C.forEach((c, i) => {
      g.fillStyle = c;
      g.fillRect(i * 64, 0, 64, h);
      disc(g, i * 64 + 32, h / 2, 22, "#fff");
      text(g, ["KECAP", "SIRUP", "SAUS", "TEH"][i], i * 64 + 32, h / 2, 18, c, { max: 56 });
    });
  });
  on("jendela", (g, w, h) => {
    fill(g, "#e9e2cd", w, h);
    for (let i = 0; i < 9; i++) {
      g.fillStyle = i % 2 ? "#d9b8a4" : "#efe8d6";
      g.fillRect((i * w) / 9, 0, w / 9 + 1, h);
    }
    for (let i = 0; i < 18; i++) disc(g, (i * 53) % w, (i * 37) % h, 6, "#a8443a");
  });

  // ---------- the second sheet
  on("kawung", (g, w, h) => {
    fill(g, "#ecd9b0", w, h);
    const n = 8,
      s = w / n;
    for (let i = 0; i <= n; i++)
      for (let j = 0; j <= n; j++) {
        for (const a of [0.785, 2.356, 3.927, 5.498]) {
          g.save();
          g.translate(i * s, j * s);
          g.rotate(a);
          g.fillStyle = "#4a240e";
          g.beginPath();
          g.ellipse(s * 0.36, 0, s * 0.3, s * 0.17, 0, 0, 7);
          g.fill();
          g.fillStyle = "#c68b3e";
          g.beginPath();
          g.ellipse(s * 0.36, 0, s * 0.18, s * 0.07, 0, 0, 7);
          g.fill();
          g.restore();
        }
        disc(g, (i + 0.5) * s, j * s, 3, "#4a240e");
        disc(g, i * s, (j + 0.5) * s, 3, "#4a240e");
      }
  });
  on("parang", (g, w, h) => {
    fill(g, "#3b1c0c", w, h);
    // slanting bands that meet again at the edge of the picture
    for (let b = -4; b < 9; b++)
      for (let k = -1; k < 9; k++) {
        g.save();
        g.translate(b * 128 + k * 64 + 32, k * 64 + 32);
        g.rotate(0.785);
        g.fillStyle = "#e7cf9c";
        g.beginPath();
        g.ellipse(-8, 0, 40, 15, 0.5, 0, 7);
        g.fill();
        g.fillStyle = "#8a4a1c";
        g.beginPath();
        g.ellipse(-4, 0, 28, 7, 0.5, 0, 7);
        g.fill();
        disc(g, 26, 14, 8, "#e7cf9c");
        g.restore();
        disc(g, b * 128 + k * 64 + 96, k * 64 + 32, 6, "#c68b3e");
        disc(g, b * 128 + k * 64 + 64, k * 64, 6, "#c68b3e");
      }
  });
  on("mega", (g, w, h) => {
    fill(g, "#0d2f6b", w, h);
    const r = seeded(5),
      S = ["#dfe9f5", "#9cc0e6", "#5a8fd0", "#2c62ad", "#164488"];
    for (let k = 0; k < 14; k++) {
      const x = r() * w,
        y = r() * h,
        s = 40 + 34 * r();
      for (const dx of [-w, 0, w])
        for (const dy of [-h, 0, h])
          S.forEach((c, i) => {
            const q = 1.5 - i * 0.26;
            for (const [a, b, e] of [[-0.9, 0.1, 0.62], [0, -0.22, 0.8], [0.95, 0.12, 0.56]]) disc(g, x + dx + a * s, y + dy + b * s, e * s * q, c);
          });
    }
  });
  on("bunga", (g, w, h) => {
    fill(g, "#8e1e4c", w, h);
    const r = seeded(8);
    for (let k = 0; k < 90; k++) {
      const x = r() * w,
        y = r() * h,
        s = 12 + 14 * r(),
        c = ["#f7c7d6", "#ffd84f", "#fff3e6", "#f08a3c"][k % 4],
        a0 = r() * 6;
      for (const dx of [-w, 0, w])
        for (const dy of [-h, 0, h]) {
          if (k % 3 === 0) {
            g.fillStyle = "#2e7a46";
            g.beginPath();
            g.ellipse(x + dx + s, y + dy + s, s, s * 0.4, 0.8, 0, 7);
            g.fill();
          }
          for (let i = 0; i < 5; i++) disc(g, x + dx + Math.cos(a0 + i * 1.257) * s * 0.7, y + dy + Math.sin(a0 + i * 1.257) * s * 0.7, s * 0.5, c);
          disc(g, x + dx, y + dy, s * 0.32, "#7a2a10");
        }
    }
  });
  const plaid = (name, base, L) =>
    on(name, (g, w, h) => {
      fill(g, base, w, h);
      for (const v of [0, 1])
        for (let k = 0; k < 2; k++)
          for (const [x, b, c] of L) {
            g.fillStyle = c;
            if (v) g.fillRect(((k + x) * w) / 2, 0, b * w, h);
            else g.fillRect(0, ((k + x) * h) / 2, w, b * h);
          }
    });
  plaid("sarung", "#12472f", [[0.05, 0.05, "rgba(230,224,190,.55)"], [0.3, 0.12, "rgba(10,30,20,.6)"], [0.45, 0.012, "rgba(240,205,80,.9)"], [0.68, 0.05, "rgba(230,224,190,.4)"], [0.86, 0.012, "rgba(200,60,40,.9)"]]);
  plaid("sarung2", "#5b1220", [[0.05, 0.08, "rgba(20,14,40,.6)"], [0.26, 0.012, "rgba(240,225,190,.9)"], [0.4, 0.09, "rgba(225,160,90,.4)"], [0.62, 0.012, "rgba(240,225,190,.9)"], [0.78, 0.06, "rgba(20,14,40,.55)"]]);
  on("lurik", (g, w, h) => {
    fill(g, "#4b3a28", w, h);
    const r = seeded(4);
    for (let i = 0; i < 128; i++) {
      g.fillStyle = ["#2a1d12", "#7a603f", "#1e2a3a", "#a08a60", "#3a2a1c"][Math.floor(r() * 5)];
      g.fillRect(i * 4, 0, 1 + 3 * r(), h);
    }
  });
  // woven bamboo, the wall of the simple houses and stalls
  on("gedek", (g, w, h) => {
    fill(g, "#5c4425", w, h);
    const r = seeded(6),
      n = 16,
      s = w / n;
    for (let i = 0; i < n; i++)
      for (let j = 0; j < n; j++) {
        const up = (i + j) % 4 < 2,
          k = 0.8 + 0.34 * r(),
          c = `rgb(${190 * k | 0},${152 * k | 0},${92 * k | 0})`;
        const e = up ? g.createLinearGradient(i * s, 0, (i + 1) * s, 0) : g.createLinearGradient(0, j * s, 0, (j + 1) * s);
        e.addColorStop(0, "#6d5230");
        e.addColorStop(0.18, c);
        e.addColorStop(0.8, c);
        e.addColorStop(1, "#5c4425");
        g.fillStyle = e;
        if (up) g.fillRect(i * s + 1, j * s - 1, s - 2, s + 2);
        else g.fillRect(i * s - 1, j * s + 1, s + 2, s - 2);
      }
  });
  // what is painted on the tailgates of the trucks
  const view = (g, w, h, sky, hill, sea) => {
    const e = g.createLinearGradient(0, 0, 0, h * 0.62);
    sky.forEach((c, i) => e.addColorStop(i / (sky.length - 1), c));
    g.fillStyle = e;
    g.fillRect(0, 0, w, h);
    disc(g, w * 0.7, h * 0.4, h * 0.11, "#fff3b8");
    poly(g, [[0, h * 0.62], [w * 0.16, h * 0.3], [w * 0.24, h * 0.4], [w * 0.36, h * 0.2], [w * 0.52, h * 0.62]], hill);
    poly(g, [[w * 0.36, h * 0.2], [w * 0.31, h * 0.3], [w * 0.36, h * 0.28], [w * 0.4, h * 0.32]], "#f6efe6");
    poly(g, [[w * 0.44, h * 0.62], [w * 0.62, h * 0.42], [w, h * 0.62]], hill);
    g.fillStyle = sea;
    g.fillRect(0, h * 0.6, w, h * 0.4);
    g.fillStyle = "rgba(255,255,255,.55)";
    for (let i = 0; i < 26; i++) g.fillRect((i * 173) % w, h * (0.63 + 0.012 * (i % 13)), 40 + ((i * 37) % 60), 3);
  };
  on("truk", (g, w, h) => {
    view(g, w, h, ["#0d4ea2", "#f28a1c", "#ffd35c"], "#24506b", "#0f7a8c");
    palm(g, 70, h * 0.8, 210, "#12331e");
    palm(g, w - 160, h * 0.84, 230, "#12331e");
    text(g, "DOA IBU", w / 2, h * 0.22, 128, "#fff04a", { max: w * 0.72, edge: 20, ink: "#a3120d" });
    text(g, "alon-alon waton kelakon", w / 2, h * 0.9, 58, "#fff", { font: HAND, bold: "bold", max: w * 0.8, edge: 12, ink: "#0c2a3d" });
    frame(g, w, h, "#f4c21a", 16, 0);
    worn(g, w, h, 18, 2);
  });
  on("truk2", (g, w, h) => {
    view(g, w, h, ["#3a1a6b", "#d6336c", "#ffb35c"], "#3d2a5c", "#1f4fa0");
    // a fighting cock, the favourite of the painters
    g.fillStyle = "#c4120c";
    g.beginPath();
    g.ellipse(w * 0.24, h * 0.62, 96, 66, -0.3, 0, 7);
    g.fill();
    for (let i = 0; i < 6; i++) {
      g.strokeStyle = ["#0d3b2a", "#13603f", "#f2b01c"][i % 3];
      g.lineWidth = 16;
      g.beginPath();
      g.arc(w * 0.13 - i * 5, h * 0.6, 70 + i * 13, 3.4, 5.1);
      g.stroke();
    }
    disc(g, w * 0.33, h * 0.42, 38, "#f2b01c");
    poly(g, [[w * 0.36, h * 0.4], [w * 0.4, h * 0.44], [w * 0.36, h * 0.46]], "#fff3b8");
    poly(g, [[w * 0.3, h * 0.36], [w * 0.31, h * 0.27], [w * 0.33, h * 0.33], [w * 0.35, h * 0.27], [w * 0.36, h * 0.37]], "#e01b12");
    text(g, "JAGO SELATAN", w * 0.66, h * 0.24, 96, "#fff", { max: w * 0.6, edge: 18, ink: "#14205c" });
    text(g, "ojo dumeh, sing penting selamet", w * 0.64, h * 0.86, 50, "#ffe45c", { font: HAND, bold: "bold", max: w * 0.64, edge: 12, ink: "#14205c" });
    frame(g, w, h, "#19a05a", 16, 0);
    worn(g, w, h, 19, 2);
  });
  const side = (name, base, a, b, s) =>
    on(name, (g, w, h) => {
      fill(g, base, w, h);
      for (let i = 0; i < 9; i++) {
        poly(g, [[i * 120 - 40, h], [i * 120 + 30, h * 0.62], [i * 120 + 100, h]], i % 2 ? a : b);
        poly(g, [[i * 120 - 40, 0], [i * 120 + 30, h * 0.3], [i * 120 + 100, 0]], i % 2 ? b : a);
      }
      text(g, s, w / 2, h / 2, 88, "#fff", { max: w * 0.7, edge: 16, ink: "#1a1a1a" });
      worn(g, w, h, 20, 2);
    });
  side("samping", "#0f5fa8", "#f2c21b", "#c4120c", "PUTRA DLODO");
  side("samping2", "#137a3c", "#f2c21b", "#e56a10", "SUMBER BAROKAH");
  on("tikar", (g, w, h) => {
    const C = ["#c4120c", "#13803a", "#e9dcae", "#5a2a86"];
    for (let i = 0; i < 32; i++)
      for (let j = 0; j < 32; j++) {
        const q = Math.max(Math.abs((i % 16) - 7.5), Math.abs((j % 16) - 7.5));
        g.fillStyle = (i + j) % 2 ? "#e9dcae" : C[Math.floor(q / 2) % 4];
        g.fillRect(i * 8, j * 8, 8, 8);
      }
  });
  on("terpal", (g, w, h) => {
    for (let i = 0; i < 8; i++) {
      g.fillStyle = i % 2 ? "#e56a10" : "#0d5fae";
      g.fillRect(i * 32, 0, 32, h);
    }
    for (let i = 0; i < 64; i++) {
      g.fillStyle = "rgba(255,255,255,.07)";
      g.fillRect(0, i * 4, w, 1);
    }
  });
  // patterned floor tiles of the old houses
  on("ubin", (g, w, h) => {
    fill(g, "#d9c9a4", w, h);
    for (const [x, y] of [[0, 0], [1, 0], [0, 1], [1, 1]]) {
      const X = x * 128,
        Y = y * 128;
      poly(g, [[X + 64, Y + 4], [X + 124, Y + 64], [X + 64, Y + 124], [X + 4, Y + 64]], "#7a2418");
      poly(g, [[X + 64, Y + 26], [X + 102, Y + 64], [X + 64, Y + 102], [X + 26, Y + 64]], "#e8dcbc");
      disc(g, X + 64, Y + 64, 17, "#29505a");
      g.strokeStyle = "#6b6250";
      g.lineWidth = 3;
      g.strokeRect(X, Y, 128, 128);
    }
  });
  on("karung", (g, w, h) => {
    fill(g, "#e6e2d4", w, h);
    for (let i = 0; i < 64; i++) {
      g.fillStyle = "rgba(90,80,60,.16)";
      g.fillRect(i * 4, 0, 1, h);
      g.fillRect(0, i * 4, w, 1);
    }
    text(g, "BERAS", w / 2, 84, 56, "#13603a", { max: w - 40 });
    text(g, "25 KG", w / 2, 160, 48, "#c4120c", { max: w - 80 });
  });
  on("kaus", (g, w, h) => {
    fill(g, "#f2efe6", w, h);
    poly(g, [[0, 0], [w, 0], [w, h * 0.4], [0, h * 0.4]], "#c4120c");
    text(g, "GASS", w / 2, h * 0.58, 70, "#14202c", { max: w - 40 });
    text(g, "NYALIP", w / 2, h * 0.8, 52, "#c4120c", { max: w - 40 });
  });
  on("loreng", (g, w, h) => {
    fill(g, "#5a5b36", w, h);
    const r = seeded(3);
    for (let i = 0; i < 70; i++) {
      g.fillStyle = ["#2f3a20", "#7a6a42", "#1d2416"][i % 3];
      g.beginPath();
      g.ellipse(r() * w, r() * h, 12 + 22 * r(), 7 + 9 * r(), r() * 3, 0, 7);
      g.fill();
    }
  });
  on("lukis", (g, w, h) => {
    view(g, w, h, ["#5fb0dc", "#bfe3f2", "#f7efcf"], "#2b6b3d", "#1784a0");
    palm(g, 60, h * 0.95, 130, "#1c4a24");
    palm(g, 420, h * 0.98, 150, "#1c4a24");
  });
  return sheet.map((s) => s[0]);
}
