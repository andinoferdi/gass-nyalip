"use client";

import { useEffect, useEffectEvent, useRef, useState } from "react";
import { savedRace, type Saved } from "../engine/race-socket";
import { connect, engineReady, type Board, type Room, type Update } from "../engine/room";
import { Soundboard, type SoundboardHandle } from "./soundboard";
import styles from "./multiplayer.module.css";

const cars = [
  { name: "MPV putih", image: "mpv", color: "#fff" },
  { name: "Hatchback merah", image: "hatch", color: "#ff5745" },
  { name: "Sedan biru", image: "sedan", color: "#69bcff" },
];

function time(t: number) {
  const ms = Math.round(t * 1000);
  return Math.floor(ms / 60000) + "." + String(Math.floor(ms / 1000) % 60).padStart(2, "0")
    + "," + String(ms % 1000).padStart(3, "0");
}

export function Multiplayer() {
  const soundboard = useRef<SoundboardHandle>(null);
  const dialog = useRef<HTMLDialogElement>(null);
  const connection = useRef<ReturnType<typeof connect> | null>(null);
  // Until when a notice stays, though the roster is sent again and again.
  const notice = useRef(0);
  const [code, setCode] = useState("");
  const [pending, setPending] = useState(false);
  const [message, setMessage] = useState("");
  const [room, setRoom] = useState<Room | null>(null);
  const [slot, setSlot] = useState(-1);
  const [count, setCount] = useState<number | null>(null);
  const [ping, setPing] = useState<number | null>(null);
  const [reconnecting, setReconnecting] = useState(false);
  const [board, setBoard] = useState<Board | null>(null);
  const [copied, setCopied] = useState(false);

  function menu(show: boolean) {
    document.body.classList.toggle("di-ruang", show);
    if (!show) dialog.current?.close();
    else if (!dialog.current?.open) dialog.current?.showModal();
  }

  const rejoin = useEffectEvent((saved: Saved) => {
    menu(true);
    enter(null, saved);
  });

  useEffect(() => {
    const button = document.getElementById("bersama")!;
    const open = () => menu(true);
    button.addEventListener("click", open);
    // Back in the same seat after a reload, as soon as the game has loaded.
    const saved = savedRace();
    const wait = saved && window.setInterval(() => {
      if (!engineReady()) return;
      window.clearInterval(wait);
      rejoin(saved);
    }, 200);
    return () => {
      window.clearInterval(wait);
      button.removeEventListener("click", open);
      connection.current?.close();
      document.body.classList.remove("di-ruang");
    };
  }, []);

  function leave(reason = "") {
    connection.current?.close();
    connection.current = null;
    setReconnecting(false);
    setPing(null);
    setSlot(-1);
    setRoom(null);
    setBoard(null);
    setCount(null);
    setCopied(false);
    setPending(false);
    setMessage(reason);
    menu(!!reason);
  }

  function say(reason: string) {
    notice.current = performance.now() + 6000;
    setMessage(reason);
  }

  function receive(msg: Update) {
    switch (msg.type) {
      case "reaction":
        soundboard.current?.receive(msg);
        break;
      case "error":
        leave(msg.reason);
        break;
      case "seat":
        setSlot(msg.slot);
        break;
      case "room":
        setPending(false);
        setRoom(msg);
        if (msg.reason) say(msg.reason);
        else if (performance.now() > notice.current) setMessage("");
        if (msg.phase === "lobby") {
          setCount(null);
          setBoard(null);
          menu(true);
        }
        break;
      case "grid":
        setPing(null);
        setPending(true);
        setMessage("Menyiapkan garis start…");
        break;
      case "move":
        if (msg.grid) {
          setPending(true);
          setMessage("Menyiapkan garis start…");
        } else if (msg.reason) say(msg.reason);
        break;
      case "reconnecting":
        setReconnecting(msg.active);
        break;
      case "latency":
        setPing(msg.ms);
        break;
      case "count":
        menu(false);
        setCount(msg.n);
        setMessage("");
        break;
      case "board":
        setBoard(msg);
        if (msg.end) {
          setPending(false);
          setCount(null);
          menu(true);
        }
        break;
    }
  }

  function enter(id: string | null, saved?: Saved) {
    setPending(true);
    setMessage("Menyambungkan…");
    try {
      connection.current = connect(id, receive, saved);
    } catch {
      leave("Server balapan nggak bisa dihubungi.");
    }
  }

  async function copy() {
    if (!room) return;
    try {
      await navigator.clipboard.writeText(room.code);
      setCopied(true);
    } catch {
      const element = document.getElementById("kode-ruang");
      if (!element) return;
      getSelection()?.selectAllChildren(element);
      setMessage("Salin kode yang disorot.");
    }
  }

  const host = room?.host === slot;
  const players = room?.players ?? [];
  const ready = players.length >= 2 && players.every((p) => p.ready && !p.away);
  const mine = board?.order.find((r) => r.slot === slot);
  const won = !!mine?.time && board?.order[0] === mine;
  const network = reconnecting ? "Menyambungkan kembali…" :
    ping === null ? "Ping –" : `Ping ${ping < 1 ? "<1" : Math.round(ping)} ms`;

  return (
    <>
      <Soundboard
        ref={soundboard}
        cars={cars}
        slot={slot}
        enabled={slot < 0 || (count === 0 && !reconnecting)}
        send={(id) => connection.current?.react(id)}
      />
      <dialog ref={dialog} className={styles.modal} aria-labelledby="ruang-judul"
        onCancel={(e) => { e.preventDefault(); leave(); }}>
        <div className={styles.top}>
          <span className={styles.label}>Multiplayer</span>
          <button className={styles.close} aria-label={room ? "Keluar ruang" : "Kembali"} onClick={() => leave()}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d="m5 5 14 14M5 19 19 5" /></svg>
          </button>
        </div>
        <h2 id="ruang-judul">
          {board?.end ? (won ? "Kamu menang!" : "Hasil balapan") : room ? "Ruang balap" : "Balap bareng"}
        </h2>
        {!room ? (
          <p>Buat ruang atau masukkan kode dari teman. Maksimal 3 pemain.</p>
        ) : !board?.end && (
          <div className={styles.invite}>
            <div><span>Kode ruang</span><strong id="kode-ruang">{room.code}</strong></div>
            <button className={styles.copy} onClick={copy}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 8h12v13H8zM4 16V3h12" /></svg>
              {copied ? "Tersalin" : "Salin kode"}
            </button>
          </div>
        )}

        {board?.end ? (
          <ol className={styles.results}>
            {board.order.map((r, i) => (
              <li key={r.slot}>
                <b>{r.time ? i + 1 : "–"}</b>
                <span style={{ color: cars[r.slot].color }}>{cars[r.slot].name}{slot === r.slot && " (kamu)"}</span>
                <strong>{r.time ? time(r.time) : "Belum finis"}</strong>
              </li>
            ))}
          </ol>
        ) : (
          <div className={styles.cars}>
            {cars.map((car, i) => {
              const player = players.find((p) => p.slot === i);
              return (
                <div key={car.name} className={room && !player ? styles.empty : ""}>
                  <div className={styles.car} style={{ backgroundImage: `url(/muat/${car.image}.webp)` }} />
                  <b>{car.name}</b>
                  {room && <span style={{ color: car.color }}>{player ? (slot === i ? "Kamu" : room.host === i ? "Host" : "Pemain " + (i + 1)) : "Kosong"}</span>}
                  {room && <small>{player && (player.away ? "Menyambung…" : player.ready ? "Siap" : "Memuat…")}</small>}
                </div>
              );
            })}
          </div>
        )}

        {!room ? (
          <>
            <button className="tombol" disabled={pending} onClick={() => enter(null)}>Buat ruang</button>
            <div className={styles.or}>atau</div>
            <form className={styles.join} onSubmit={(e) => { e.preventDefault(); if (code.length === 6 && !pending) enter(code); }}>
              <input value={code} aria-label="Kode ruang" autoComplete="off" autoCapitalize="characters"
                placeholder="Kode ruang" spellCheck={false} disabled={pending}
                onChange={(e) => setCode(e.target.value.toUpperCase().replace(/[^A-Z0-9]/g, "").slice(0, 6))} />
              <button className="tombol garis" disabled={pending || code.length !== 6}>Gabung</button>
            </form>
          </>
        ) : (
          <>
            {!reconnecting && <small>{network}</small>}
            {!board?.end && <p>{players.length} / 3 pemain · {players.length === 1 ? "Bagikan kode ke temanmu." :
              !ready ? "Menunggu semua siap…" : host ? "Siap balapan!" : "Menunggu host mulai…"}</p>}
            {board?.end && !host && <p>Menunggu host membuka ruang lagi…</p>}
            <div className={styles.actions}>
              <button className="tombol garis" onClick={() => leave()}>Keluar</button>
              {host && <button className="tombol" disabled={pending || (!board?.end && !ready)}
                onClick={() => { setPending(true); connection.current?.send(board?.end ? "again" : "start"); }}>
                {board?.end ? "Main lagi" : "Mulai balapan"}
              </button>}
            </div>
          </>
        )}
        {(reconnecting || message) && <p role="status">{reconnecting ? "Menyambungkan kembali…" : message}</p>}
      </dialog>
      {count !== null && room && (
        <>
          <div className={`papan ${styles.standings}`}>
            <b>{mine && board ? board.order.indexOf(mine) + 1 : "–"} <small>/ {players.length}</small></b>
            <span>{cars[slot].name}</span>
            <span>{network}</span>
            {board?.order.map((r, i) => (
              <div key={r.slot}>
                <i style={{ background: cars[r.slot].color }} />
                {r.time ? time(r.time) : r.slot === slot ? "Kamu" : (i + 1) + " · " + Math.round(r.s - (mine?.s ?? 0)) + " m"}
              </div>
            ))}
            {board?.remaining != null && <span>Sisa {board.remaining} dtk</span>}
          </div>
          <button aria-label="Keluar balapan" className={styles.exit} onClick={() => leave()}>Keluar</button>
          {count > 0 && <div key={count} className={styles.count} role="status">{count}</div>}
          {mine?.time ? <div className={styles.finished}>Finis · {time(mine.time)}</div> : null}
        </>
      )}
    </>
  );
}
