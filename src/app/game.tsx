"use client";

import { useEffect, useRef } from "react";
import { Logo } from "./logo";
import { Multiplayer } from "./multiplayer";

const PUTAR = { kiri: 180, kanan: 0, atas: -90, bawah: 90 };

function Panah({ ke }: { ke: keyof typeof PUTAR }) {
  return (
    <svg
      viewBox="0 0 16 16"
      role="img"
      aria-label={`Panah ${ke}`}
      style={{ rotate: `${PUTAR[ke]}deg` }}
    >
      <path d="M2.5 8h11M9 3.500 13.500 8 9 12.500" />
    </svg>
  );
}

// Drawn by the game itself with ?step=1: GAME.eye, GAME.setSize(), GAME.shot() (engine/src/mulai.rs). Wide and upright.
function Foto({ n }: { n: number }) {
  return (
    <picture>
      <source
        media="(max-aspect-ratio: 4/5)"
        type="image/avif"
        srcSet={`/muat/tegak_${n}.avif`}
      />
      <img
        alt=""
        decoding="async"
        fetchPriority={n === 1 ? "high" : "low"}
        sizes="max(100vw, 178vh)"
        srcSet={`/muat/sedang_${n}.avif 1440w, /muat/lebar_${n}.avif 2560w`}
        src={`/muat/sedang_${n}.avif`}
      />
    </picture>
  );
}

// The picture and everything on top of it. The engine (engine/, in Rust) finds the
// elements by their ids and writes into them itself (papan.rs, jalan.rs, web.rs),
// so nothing here ever renders a second time.
export function Game() {
  const kanvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = kanvas.current;
    if (c) void import("../engine/start").then((engine) => engine.start(c));
  }, []);

  return (
    <main>
      <canvas
        id="kanvas"
        ref={kanvas}
        aria-label="Gass Nyalip, balapan di Jalur Lintas Selatan Tulungono"
      />
      <div id="tirai" />

      <div id="posisi" className="papan off" aria-hidden="true">
        <b id="urut">2</b>
        <span>/ 2</span>
        <div className="jarak">
          <i id="balok_aku" />
          <i />
          <span id="selisih">0,0 dtk</span>
        </div>
      </div>
      <div id="laju" className="papan" aria-hidden="true">
        <b id="angka_laju">0</b>
        <div>
          <span id="mata_angin">B</span>
          <span>km/jam</span>
        </div>
        <i id="putaran" />
      </div>
      <div id="ngepot" className="papan" aria-hidden="true">
        <span id="ngepot_isi" />
      </div>
      {/* The letters stand here unseen from the start, or the first word of a race costs a frame while they are made. */}
      <div id="kabar" className="papan" aria-live="polite">
        <div>
          <b>Mepet! Nabrak Supri</b>
          <span>+0123456789, beruntun. Spasi untuk ulang</span>
        </div>
      </div>

      {/* What a thumb finds in each quarter of the screen (engine/src/jalan.rs, PEDAL_JARI). */}
      <div id="pedal" className="papan jari" aria-hidden="true">
        <i id="p_kiri">
          <Panah ke="kiri" />
        </i>
        <i id="p_kanan">
          <Panah ke="kanan" />
        </i>
        <i id="p_tangan">
          Rem
          <br />
          tangan
        </i>
        <i id="p_rem">Rem</i>
      </div>

      <section id="hasil" className="papan off" aria-live="polite">
        <h2 id="h_kata" />
        <dl>
          <div>
            <dd id="h_waktu" />
            <dt>Waktu tempuh</dt>
          </div>
          <div id="h_lawan">
            <dd id="h_selisih" />
            <dt id="h_letak" />
          </div>
        </dl>
        <button id="lagi" className="tombol">
          Lagi
        </button>
        <p id="h_ket" />
      </section>

      <section id="jeda" hidden>
        <h2>Jeda</h2>
        <p className="kunci">
          <span>
            <kbd>R</kbd> ulang
          </span>
          <span>
            <kbd>M</kbd> suara
          </span>
          <span>
            <kbd>C</kbd> rekam klip
          </span>
          <span>
            <kbd>H</kbd> sembunyikan angka
          </span>
          <span id="ada_hdr" hidden>
            <kbd>X</kbd> HDR
          </span>
        </p>
        <div className="pilihan">
          <button id="ulang" className="tombol garis">
            Ulang
          </button>
          <button id="lanjut" className="tombol">
            Lanjut
          </button>
        </div>
      </section>

      <div id="klip" role="status" hidden>
        <span id="klip_isi" />
        <button id="simpan" className="tombol">
          Simpan
        </button>
        <button id="tutup" className="tombol garis">
          Tutup
        </button>
      </div>
      <pre id="ukur" hidden />

      {/* What covers everything while the world is built: pictures that the game itself has drawn. The white bar is the share that is done, and it overtakes Supri's red one. */}
      <div id="muat">
        <div className="lembar">
          <div className="foto" aria-hidden="true">
            {[1, 2, 3].map((n) => (
              <Foto key={n} n={n} />
            ))}
          </div>
          <div className="isi">
            <header>
              <h1>
                <Logo />
              </h1>
              <p>
                JLS Tulungono, 5,2 km, 17.17 WIB
                <br />
                Salip Supri.
                <br />
                {/* A full load, so that the engine stops. */}
                <a href="/tentang">Tentang game ini</a>
              </p>
            </header>
            <div className="lajur" aria-hidden="true">
              <i className="aku" />
              <i className="dia" />
            </div>
            <div className="kendali">
              <p className="kunci">
                <span>
                  <kbd>
                    <Panah ke="kiri" />
                  </kbd>
                  <kbd>
                    <Panah ke="kanan" />
                  </kbd>
                  belok
                </span>
                <span>
                  <kbd>
                    <Panah ke="atas" />
                  </kbd>
                  gas
                </span>
                <span>
                  <kbd>
                    <Panah ke="bawah" />
                  </kbd>
                  rem, mundur
                </span>
                <span>
                  <kbd>Spasi</kbd> rem tangan
                </span>
                <span>
                  <kbd>P</kbd> jeda
                </span>
              </p>
              <p className="jari">
                Jempol kiri untuk belok, jempol kanan untuk rem. Gas jalan
                sendiri.
              </p>
            </div>
            <div className="maju">
              <b id="persen" aria-hidden="true">
                0%
              </b>
              <span id="tahap" role="status">
                Membuka halaman
              </span>
            </div>
            <div className="pilih-mode">
              <button id="bersama" className="tombol garis" aria-haspopup="dialog">
                <svg viewBox="0 0 24 24" aria-hidden="true">
                  <circle cx="9" cy="8" r="3.5" />
                  <path d="M2 21v-2a5 5 0 0 1 5-5h4a5 5 0 0 1 5 5v2M16 5a3.5 3.5 0 0 1 0 6.5M18 14a5 5 0 0 1 4 5v2" />
                </svg>
                Multiplayer
              </button>
              <button id="gas" className="tombol" disabled>
                Gas
              </button>
            </div>
            <div className="gagal">
              <pre id="galat" role="alert" />
              <div className="pilihan">
                <button
                  className="tombol garis"
                  onClick={(e) => {
                    const b = e.currentTarget;
                    const t = document.getElementById("galat")?.textContent ?? "";
                    navigator.clipboard?.writeText(t).then(
                      () => (b.textContent = "Tersalin"),
                      () => getSelection()?.selectAllChildren(document.getElementById("galat")!),
                    );
                  }}
                >
                  Salin info
                </button>
                <button className="tombol" onClick={() => location.reload()}>
                  Muat ulang
                </button>
              </div>
            </div>
          </div>
        </div>
        <i className="sapu" />
      </div>
      <Multiplayer />
    </main>
  );
}
