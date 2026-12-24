"use client";

import { useEffect, useRef, type CSSProperties } from "react";

// The band of the compass: a mark every 15 degrees with the eight winds by name, and half a turn more at either end, so that it never runs out.
const MATA_ANGIN = ["U", "TL", "T", "TG", "S", "BD", "B", "BL"];
const TANDA = Array.from({ length: 49 }, (_, i): [number, string] => {
  const d = i * 15 - 180;
  return [d, d % 45 ? "" : MATA_ANGIN[(d / 45 + 8) % 8]];
});

// The picture and everything on top of it. The engine (engine/, in Rust) finds the
// elements by their ids and writes the numbers itself, sixty times a second,
// so nothing here ever renders a second time.
export function Game() {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = canvas.current;
    if (c) void import("../engine/start").then((engine) => engine.start(c));
  }, []);

  return (
    <main>
      <canvas
        id="c"
        ref={canvas}
        aria-label="Gass Nyalip, balapan di Jalur Lintas Selatan Tulungono"
      />
      <div id="veil" />
      <div id="arah" className="hud" aria-hidden="true">
        <div id="kompas">
          {TANDA.map(([d, nama]) => (
            <i
              key={d}
              className={nama ? "nama" : undefined}
              style={{ "--d": d } as CSSProperties}
            >
              {nama}
            </i>
          ))}
          <i className="surya" />
          <i className="surya lagi" />
        </div>
        <span id="derajat" />
      </div>
      <div id="speed" className="hud">
        <span id="kmh">0</span>
        <small>km/h</small>
      </div>
      <div id="points" className="hud">
        <span id="x" />
        <span id="pts">0</span>
      </div>
      <div id="sl" className="hud">
        <span id="slm" />
      </div>
      <div id="map" className="hud" />
      <div id="clock" className="hud off">
        <b>0.0</b>
        <span />
      </div>
      {/* The letters stand here unseen from the start, or the first word of a race costs a frame while they are made. */}
      <div id="pop" className="hud" aria-live="polite">
        <b>Tahan ↑ ↓, Tikungan tajam, Supri celaka, +0123456789</b>
        <span>
          untuk mengerem, spasi rem tangan, Nyalip tipis, Supri tersalip
        </span>
      </div>
      <div id="end" className="hud off">
        <b id="e_who" />
        <span id="e_by" />
        <div id="e_sums">
          <div>
            <b id="e_t" />
            <span id="e_t_" />
          </div>
          <div>
            <b id="e_a" />
            <span id="e_a_" />
          </div>
          <div>
            <b id="e_b" />
            <span id="e_b_" />
          </div>
        </div>
        <p id="e_go">
          <kbd>spasi</kbd>
          <span className="touch">Ketuk untuk </span> <span id="e_do" />
        </p>
      </div>
      {/* What a thumb finds in each quarter of the screen (engine/src/jalan.rs, PEDAL_JARI). */}
      <div id="pedals" className="hud touch" aria-hidden="true">
        <i id="tl">◀</i>
        <i id="tr">▶</i>
        <i id="ts">
          rem
          <br />
          tangan
        </i>
        <i id="tb">rem</i>
      </div>
      <div id="tip" className="hud off">
        <p className="route">JLS Tulungono · Jawa Timur · 17.17 WIB</p>
        <h1>Gass Nyalip</h1>
        <p>Dlodo–Sine · 5,2 km. Salip Supri!</p>
        <p className="keys">
          <kbd>←</kbd> <kbd>→</kbd> belok &nbsp; <kbd>↑</kbd> gas &nbsp;{" "}
          <kbd>↓</kbd> rem dan mundur &nbsp; <kbd>spasi</kbd> rem tangan
        </p>
        <p>
          <span className="touch">
            Jempol kiri untuk belok, jempol kanan untuk mengerem. Gas jalan
            sendiri.
          </span>
        </p>
        <p className="more">
          <kbd>R</kbd> ulang &nbsp; <kbd>C</kbd> rekam &nbsp;{" "}
          <span id="hx" hidden>
            <kbd>X</kbd> HDR &nbsp;{" "}
          </span>
          <kbd>H</kbd> tutup petunjuk
        </p>
      </div>
      <div id="card" hidden>
        <span id="cardt" />
        <button id="save">Simpan</button>
        <button id="shut">Tutup</button>
      </div>
      <div id="hold" hidden>
        <b>Jeda</b>
        <span className="keys">Tekan tombol apa saja untuk lanjut</span>
        <span className="touch">Ketuk untuk lanjut</span>
      </div>
      <pre id="fps" hidden />
      <div id="msg" role="status">
        Memuat JLS Tulungono
      </div>
    </main>
  );
}
