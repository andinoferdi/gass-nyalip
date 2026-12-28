// The server owns the race clock. The browser predicts between ordered frames.
export type Player = { slot: number; ready: boolean };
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
  remaining: number;
};
export type Update = Room | Board
  | { type: "error"; reason: string }
  | { type: "seat"; slot: number }
  | { type: "grid"; seats: number; seed: number }
  | { type: "latency"; ms: number | null }
  | { type: "count"; n: number };

type Ride = {
  grid: (slot: number, mask: number, seed: number) => void;
  predictStart: (seats: number, rtt: number) => void;
  controls: () => Uint8Array;
  drive: (data: Uint8Array, rtt: number) => void;
  wake: () => void;
  exitRoom: () => void;
};

const engine = () => (window as Window & { RIDE?: Ride }).RIDE;
const offline = "Server balapan belum tersambung. Coba lagi sebentar.";

function streamControls(ws: WebSocket, ride: Ride) {
  let last: Uint8Array | undefined;
  let sent = -Infinity;
  let retry = 0;
  const sample = () => {
    if (ws.readyState !== WebSocket.OPEN) return;
    // Always update local prediction. Coalesce rapid changes on the wire and
    // send only the newest state once a congested connection drains.
    const input = ride.controls();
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

export function connect(code: string | null, update: (message: Update) => void) {
  const url = process.env.NEXT_PUBLIC_RACE_URL ||
    (location.protocol === "https:" ? "wss://" : "ws://") + location.host + "/race";
  const ws = new WebSocket(url);
  ws.binaryType = "arraybuffer";
  let slot = -1;
  let closed = false;
  let stopControls: (() => void) | undefined;
  let probe = 0;
  let startTimer = 0;
  let seats = 0;
  const samples: number[] = [];
  let rtt = 0;
  let lastReply = 0;
  const ping = () => {
    if (lastReply && performance.now() - lastReply > 2500) {
      lastReply = 0;
      update({ type: "latency", ms: null });
    }
    if (ws.readyState === WebSocket.OPEN && !ws.bufferedAmount) {
      ws.send(JSON.stringify({ type: "ping", sent: performance.now() }));
    }
  };
  const gas = document.getElementById("gas") as HTMLButtonElement;
  const loading = document.getElementById("muat")!;
  const send = (type: string) => {
    if (ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify(type === "join" ? { type, code } : { type }));
  };
  const timeout = window.setTimeout(() => fail(offline), 12000);
  const check = () => {
    if (loading.classList.contains("rusak")) return fail("Game gagal dimuat. Tutup lalu muat ulang halaman.");
    if (slot >= 0 && engine() && !gas.disabled) {
      send("ready");
      watch.disconnect();
    }
  };
  const watch = new MutationObserver(check);
  function stop() {
    stopControls?.();
    stopControls = undefined;
    window.clearInterval(probe);
    window.clearTimeout(startTimer);
    seats = 0;
    samples.length = 0;
    rtt = lastReply = 0;
    engine()?.exitRoom();
  }
  function close() {
    if (closed) return;
    closed = true;
    watch.disconnect();
    window.clearTimeout(timeout);
    stop();
    ws.close();
    window.removeEventListener("pagehide", close);
  }
  function fail(reason: string) {
    if (closed) return;
    close();
    update({ type: "error", reason });
  }
  window.addEventListener("pagehide", close);
  engine()?.wake();
  ws.onopen = () => send(code ? "join" : "create");
  ws.onclose = () => fail(slot < 0 ? offline : "Koneksi terputus. Masuk lagi dengan kode ruang.");
  ws.onmessage = ({ data }) => {
    if (closed) return;
    if (data instanceof ArrayBuffer) {
      engine()?.drive(new Uint8Array(data), rtt);
      return;
    }
    const msg: Update | { type: "pong"; sent: number } = JSON.parse(data);
    if (msg.type === "pong") {
      if (!seats) return;
      const now = performance.now();
      const sample = now - msg.sent;
      if (!Number.isFinite(sample) || sample < 0) return;
      lastReply = now;
      // Show the real sample. Use a short median for prediction so one
      // stalled browser frame doesn't change the car's projected time.
      samples.push(sample);
      if (samples.length > 3) samples.shift();
      rtt = [...samples].sort((a, b) => a - b)[Math.floor(samples.length / 2)];
      update({ type: "latency", ms: Math.round(sample) });
      return;
    }
    if (msg.type === "error") return fail(msg.reason);
    if (msg.type === "seat") {
      window.clearTimeout(timeout);
      slot = msg.slot;
      watch.observe(gas, { attributes: true, attributeFilter: ["disabled"] });
      watch.observe(loading, { attributes: true, attributeFilter: ["class"] });
      check();
    } else if (msg.type === "grid") {
      const ride = engine();
      if (!ride) return fail("Mesin belum siap. Coba gabung lagi.");
      seats = msg.seats;
      ride.grid(slot, msg.seats, msg.seed);
      stopControls = streamControls(ws, ride);
      send("loaded");
    } else if (msg.type === "count" && msg.n === 3) {
      ping();
      probe = window.setInterval(ping, 1000);
    } else if (msg.type === "count" && msg.n === 1 && rtt > 0) {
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
  };
  return { send, close };
}
