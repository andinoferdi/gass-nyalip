import { openRaceSocket, type Saved } from "./race-socket";
import { directControls, type Signal } from "./direct";

// The server owns the race clock. The browser predicts between ordered frames.
export type Player = { slot: number; ready: boolean; peer?: string; away?: boolean };
export type Room = {
  type: "room";
  code: string;
  host: number;
  players: Player[];
  phase: "lobby" | "grid" | "countdown" | "race" | "results";
  reason?: string;
};
export type Board = {
  type: "board";
  order: { slot: number; s: number; time: number }[];
  end: boolean;
  remaining: number | null;
};
export type Reaction = { type: "reaction"; slot: number; id: string };
export type Update = Room | Board | Reaction
  | { type: "error"; reason: string }
  | { type: "seat"; slot: number }
  | { type: "grid"; seats: number; seed: number }
  | { type: "reconnecting"; active: boolean }
  | { type: "move"; grid?: { seats: number }; reason?: string }
  | { type: "latency"; ms: number | null }
  | { type: "count"; n: number };

type Ride = {
  rear: boolean;
  grid: (slot: number, mask: number, seed: number) => void;
  predictStart: (seats: number, rtt: number) => void;
  peerControls: (slot: number, data: Uint8Array) => void;
  controls: () => Uint8Array;
  drive: (data: Uint8Array, rtt: number) => void;
  say: (slot: number, id: string) => void;
  wake: () => void;
  exitRoom: () => void;
};

const engine = () => (window as Window & { RIDE?: Ride }).RIDE;

// Camera changes are local and never enter the multiplayer input stream.
export function lookBack(held: boolean) {
  const ride = engine();
  if (ride) ride.rear = held;
}

export function playReaction({ slot, id }: Reaction) {
  engine()?.say(slot, id);
}

function streamControls(socket: ReturnType<typeof openRaceSocket>, ride: Ride, direct?: ReturnType<typeof directControls>) {
  let last: Uint8Array | undefined;
  let sent = -Infinity;
  let retry = 0;
  const sample = () => {
    // Always update local prediction. Coalesce rapid changes on the wire and
    // send only the newest state once a congested connection drains.
    const input = ride.controls();
    direct?.controls(input);
    const ws = socket.current;
    if (ws?.readyState !== WebSocket.OPEN) return;
    const elapsed = performance.now() - sent;
    if (ws.bufferedAmount > 32) return;
    const previous = last;
    if (previous && elapsed < 250 && input.every((v, i) => v === previous[i])) return;
    if (elapsed < 8) {
      if (!retry) retry = window.setTimeout(() => {
        retry = 0;
        sample();
      }, Math.ceil(8 - elapsed));
      return;
    }
    ws.send(input);
    last = input;
    sent = performance.now();
  };
  const events = new AbortController();
  const options = { signal: events.signal };
  for (const event of ["keydown", "keyup", "pointerdown", "pointerup", "pointercancel", "blur"]) {
    window.addEventListener(event, sample, options);
  }
  window.addEventListener("pointermove", (e) => { if (e.pointerType !== "mouse") sample(); }, options);
  document.addEventListener("visibilitychange", sample, options);
  // Gamepads have no change events. This also refreshes held controls.
  const poll = window.setInterval(sample, 1000 / 60);
  sample();
  return () => {
    events.abort();
    window.clearTimeout(retry);
    window.clearInterval(poll);
  };
}

export const engineReady = () =>
  !!engine() && !(document.getElementById("gas") as HTMLButtonElement).disabled;

export function connect(code: string | null, update: (message: Update) => void, saved?: Saved) {
  const url = process.env.NEXT_PUBLIC_RACE_URL ||
    (location.protocol === "https:" ? "wss://" : "ws://") + location.host + "/race";
  let slot = -1;
  let closed = false;
  let stopControls: (() => void) | undefined;
  let probe = 0;
  let startTimer = 0;
  let seats = 0;
  const samples: number[] = [];
  let rtt = 0;
  let lastReply = 0;
  const direct = typeof RTCPeerConnection === "function" ? directControls(
    (to, kind, value) => {
      const ws = socket.current;
      if (ws?.readyState === WebSocket.OPEN) ws.send(JSON.stringify({ type: "signal", to, kind, value }));
    },
    (from, input) => engine()?.peerControls(from, input),
    () => rtt,
  ) : undefined;
  const ping = () => {
    direct?.probe();
    if (lastReply && performance.now() - lastReply > 2500) {
      lastReply = 0;
      update({ type: "latency", ms: direct?.ping() ?? null });
    }
    const ws = socket.current;
    if (ws?.readyState === WebSocket.OPEN && !ws.bufferedAmount) {
      ws.send(JSON.stringify({ type: "ping", sent: performance.now() }));
    }
  };
  const gas = document.getElementById("gas") as HTMLButtonElement;
  const loading = document.getElementById("muat")!;
  const send = (type: string) => {
    const ws = socket.current;
    if (ws?.readyState === WebSocket.OPEN) ws.send(JSON.stringify({ type }));
  };
  const check = () => {
    if (loading.classList.contains("rusak")) return fail("Game gagal dimuat. Tutup lalu muat ulang halaman.");
    if (slot >= 0 && engine() && !gas.disabled) {
      send("ready");
      watch.disconnect();
    }
  };
  const watch = new MutationObserver(check);
  function stop() {
    direct?.race(0);
    stopControls?.();
    stopControls = undefined;
    window.clearTimeout(startTimer);
    startTimer = 0;
    seats = 0;
    samples.length = 0;
    rtt = lastReply = 0;
    engine()?.exitRoom();
  }
  function close(reloading = false) {
    if (closed) return;
    closed = true;
    watch.disconnect();
    window.clearInterval(probe);
    stop();
    direct?.close();
    socket.close(reloading);
    window.removeEventListener("pagehide", hide);
  }
  // A closing page and a reloading one look the same. Keep the seat for a bit.
  const hide = () => close(true);
  function fail(reason: string) {
    if (closed) return;
    close();
    update({ type: "error", reason });
  }
  function receive(msg: Update | Signal | { type: "pong"; sent: number }) {
    if (msg.type === "signal") return direct?.receive(msg);
    if (msg.type === "room") direct?.roster(slot, msg.players);
    if (msg.type === "pong") {
      const now = performance.now();
      const sample = now - msg.sent;
      if (!Number.isFinite(sample) || sample < 0) return;
      lastReply = now;
      // Prediction follows the room clock even when the displayed ping
      // comes from a faster direct link.
      samples.push(sample);
      if (samples.length > 3) samples.shift();
      rtt = [...samples].sort((a, b) => a - b)[Math.floor(samples.length / 2)];
      update({ type: "latency", ms: direct?.ping() ?? sample });
      return;
    }
    if (msg.type === "error") return fail(msg.reason);
    if (msg.type === "seat") {
      slot = msg.slot;
      probe = window.setInterval(ping, 1000);
      watch.observe(gas, { attributes: true, attributeFilter: ["disabled"] });
      watch.observe(loading, { attributes: true, attributeFilter: ["class"] });
      check();
    } else if (msg.type === "grid") {
      const ride = engine();
      if (!ride) return fail("Mesin belum siap. Coba gabung lagi.");
      samples.length = 0;
      rtt = 0;
      seats = msg.seats;
      ride.grid(slot, msg.seats, msg.seed);
      direct?.race(msg.seed);
      stopControls = streamControls(socket, ride, direct);
      send("loaded");
    } else if (msg.type === "count" && msg.n === 3) {
      ping();
    } else if (msg.type === "count" && msg.n === 1 && rtt > 0 && !startTimer) {
      // The countdown has already travelled downstream. Allow the upstream
      // trip as well so our first input reaches the room on its first tick.
      startTimer = window.setTimeout(() => {
        if (!seats || closed) return;
        engine()?.predictStart(seats, rtt);
        update({ type: "count", n: 0 });
      }, 1000 - Math.min(rtt, 600));
    } else if (msg.type === "count" && msg.n === 0) {
      window.clearTimeout(startTimer);
    } else if ((msg.type === "room" && msg.phase === "lobby") || (msg.type === "board" && msg.end)) {
      stop();
    }
    update(msg);
  }
  const socket = openRaceSocket(url, code, receive,
    (data) => engine()?.drive(data, rtt),
    (phase) => {
      if (phase === "lobby") check();
      if (phase === "grid" && seats) send("loaded");
      if (seats) {
        const input = engine()?.controls();
        if (input) socket.current?.send(input);
      }
      ping();
    },
    (active) => update({ type: "reconnecting", active }),
    fail,
    !!direct,
    saved,
  );
  window.addEventListener("pagehide", hide);
  engine()?.wake();
  function react(id: string) {
    const ws = socket.current;
    if (seats && ws?.readyState === WebSocket.OPEN) ws.send(JSON.stringify({ type: "reaction", id }));
  }
  return { send, react, close: () => close() };
}
