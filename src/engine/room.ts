// The race clock lives on the server. The browser only sends its four controls,
// and advances the Rust simulation once for each ordered input frame.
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
  | { type: "count"; n: number };

type Ride = {
  grid: (slot: number, mask: number, seed: number) => void;
  controls: () => Uint8Array;
  drive: (data: Uint8Array) => void;
  wake: () => void;
  exitRoom: () => void;
};

const engine = () => (window as Window & { RIDE?: Ride }).RIDE;
const offline = "Server balapan belum tersambung. Coba lagi sebentar.";

export function connect(code: string | null, update: (message: Update) => void) {
  const url = process.env.NEXT_PUBLIC_RACE_URL ||
    (location.protocol === "https:" ? "wss://" : "ws://") + location.host + "/race";
  const ws = new WebSocket(url);
  ws.binaryType = "arraybuffer";
  let slot = -1;
  let closed = false;
  let controls = 0;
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
    window.clearInterval(controls);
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
      engine()?.drive(new Uint8Array(data));
      return;
    }
    const msg: Update = JSON.parse(data);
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
      ride.grid(slot, msg.seats, msg.seed);
      let last = "";
      let sent = 0;
      controls = window.setInterval(() => {
        if (ws.readyState !== WebSocket.OPEN || ws.bufferedAmount > 4096) return;
        const input = ride.controls();
        const key = input.join();
        if (key === last && performance.now() - sent < 250) return;
        ws.send(input);
        last = key;
        sent = performance.now();
      }, 1000 / 60);
      send("loaded");
    } else if ((msg.type === "room" && msg.phase === "lobby") || (msg.type === "board" && msg.end)) {
      stop();
    }
    update(msg);
  };
  return { send, close };
}
