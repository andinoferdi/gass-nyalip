"use client";

import { useEffect, useRef } from "react";

// The picture and everything on top of it. The engine (src/engine) finds the
// elements by their ids and writes the numbers itself, sixty times a second,
// so nothing here ever renders a second time.
export function Game() {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = canvas.current;
    if (c) void import("../engine/main.js").then((engine) => engine.start(c));
  }, []);

  return (
    <main>
      <canvas
        id="c"
        ref={canvas}
        aria-label="Gass Nyalip, balapan di Jalur Lintas Selatan Tulungagung"
      />
      <div id="veil" />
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
        <b>Tahan spasi, Tikungan tajam, +0123456789</b>
        <span>untuk ngepot di tikungan, Nyalip tipis, Nico tersalip</span>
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
      <div id="tip" className="hud off">
        <p className="route">JLS Tulungagung · Jawa Timur · 17.10 WIB</p>
        <h1>Gass Nyalip</h1>
        <p>Dlodo–Klatak · 2,4 km. Salip Nico!</p>
        <p className="keys">
          <kbd>←</kbd> <kbd>→</kbd> belok &nbsp; tahan <kbd>↑</kbd> gas penuh
          &nbsp; <kbd>spasi</kbd> ketuk untuk ngepot, tahan untuk mengerem
        </p>
        <p>
          <span className="touch">
            Sentuh kiri atau kanan untuk belok, tengah untuk ngepot. Lepas untuk
            gas penuh.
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
        Memuat JLS Tulungagung
      </div>
    </main>
  );
}
