// The gateway and the room each run inside one time-limited invocation.
// Keep the old connection usable until the room accepts the replacement.
type Session = { code: string; slot: number; token: string };
type Handshake = Session & { type: "seat" };

export function openRaceSocket<T extends { type: string }>(
  url: string,
  code: string | null,
  receive: (message: T) => void,
  drive: (frame: Uint8Array) => void,
  resumed: (phase: string) => void,
  reconnecting: (active: boolean) => void,
  fail: (reason: string) => void,
  direct = false,
) {
  let active: WebSocket | undefined;
  let opening: WebSocket | undefined;
  let session: Session | undefined;
  let closed = false;
  let retry = 0;
  let deadline = 0;
  let renewal = 0;
  let timeout = 0;
  let attempts = 0;
  let lastMessage = 0;
  let seed = 0;
  let tick = 0;
  const backlog: Uint8Array[] = [];
  let drainTimer = 0;

  // Keep input and rendering responsive when several seconds of missed
  // physics arrive together. Normal live frames bypass this queue entirely.
  function drain() {
    const until = performance.now() + 4;
    while (backlog.length && performance.now() < until) drive(backlog.shift()!);
    drainTimer = backlog.length ? window.setTimeout(drain, 0) : 0;
  }

  function clearReplay() {
    window.clearTimeout(drainTimer);
    drainTimer = 0;
    backlog.length = 0;
  }

  function close() {
    if (closed) return;
    closed = true;
    clearReplay();
    window.clearInterval(watch);
    window.clearTimeout(timeout);
    window.clearTimeout(deadline);
    window.clearTimeout(renewal);
    window.clearTimeout(retry);
    if (active?.readyState === WebSocket.OPEN) active.send(JSON.stringify({ type: "leave" }));
    active?.close();
    opening?.close();
  }

  function lost() {
    if (closed || deadline) return;
    if (!session) return fail("Koneksi terputus. Coba masuk lagi.");
    reconnecting(true);
    deadline = window.setTimeout(() => fail("Koneksi terputus. Masuk lagi dengan kode ruang."), 14000);
    if (!opening) {
      window.clearTimeout(retry);
      dial();
    }
  }

  function retryLater() {
    if (closed || !session) return;
    retry = window.setTimeout(dial, Math.min(2000, 200 * 2 ** attempts++));
  }

  function dial() {
    if (closed || opening) return;
    window.clearTimeout(retry);
    let socket: WebSocket;
    try {
      socket = new WebSocket(url);
    } catch (error) {
      if (session) return retryLater();
      throw error;
    }
    opening = socket;
    socket.binaryType = "arraybuffer";
    let overlap = 0;
    timeout = window.setTimeout(() => {
      if (opening !== socket) return;
      opening = undefined;
      socket.close();
      if (session) retryLater();
      else fail("Server balapan belum tersambung. Coba lagi sebentar.");
    }, session ? 4500 : 12000);
    socket.onopen = () => {
      if (opening !== socket || closed) return;
      socket.send(JSON.stringify(session
        ? { type: "resume", code: session.code, token: session.token, seed, tick }
        : { type: code ? "join" : "create", code, resumable: true, direct }));
    };
    socket.onclose = () => {
      if (closed) return;
      if (opening === socket) {
        opening = undefined;
        window.clearTimeout(timeout);
        if (!session) return fail("Server balapan belum tersambung. Coba lagi sebentar.");
        retryLater();
      } else if (active === socket) {
        active = undefined;
        lost();
      }
    };
    socket.onmessage = ({ data }) => {
      if (closed || (active !== socket && opening !== socket)) return;
      if (socket === active && deadline) {
        window.clearTimeout(deadline);
        deadline = 0;
        reconnecting(false);
      }
      if (data instanceof ArrayBuffer) {
        if (active !== socket || data.byteLength % 13 !== 0) return;
        // A replay is one ordered batch. Frames already received through the
        // old socket while the handshake was in flight must be skipped.
        for (let i = 0; i < data.byteLength; i += 13) {
          if (overlap > 0) {
            overlap--;
            continue;
          }
          const frame = new Uint8Array(data, i, 13);
          if (backlog.length || data.byteLength > 13) backlog.push(frame);
          else drive(frame);
          tick++;
        }
        if (backlog.length && !drainTimer) drain();
        lastMessage = performance.now();
        return;
      }
      const msg = JSON.parse(data);
      if (opening === socket) {
        if (msg.type === "error") {
          // A failed early renewal must not tear down a healthy race.
          if (active?.readyState === WebSocket.OPEN) return socket.close();
          return fail(msg.reason);
        }
        if (msg.type !== (session ? "resumed" : "seat")) return;
        if (msg.type === "seat") {
          const seat = msg as Handshake;
          if (seat.token) session = { code: seat.code, slot: seat.slot, token: seat.token };
        } else if (msg.phase === "race") {
          overlap = Math.max(0, tick - msg.from);
        }
        const previous = active;
        active = socket;
        opening = undefined;
        previous?.close();
        window.clearTimeout(timeout);
        window.clearTimeout(deadline);
        window.clearTimeout(renewal);
        deadline = attempts = 0;
        lastMessage = performance.now();
        if (session) {
          // Stagger players so at least one invocation keeps the room alive.
          renewal = window.setTimeout(dial, 210000 + session.slot * 15000);
        }
        if (msg.type === "resumed") {
          reconnecting(false);
          resumed(msg.phase);
          return;
        }
      }
      lastMessage = performance.now();
      if (msg.type === "grid") {
        clearReplay();
        overlap = 0;
        seed = msg.seed;
        tick = 0;
      } else if ((msg.type === "room" && msg.phase === "lobby") || (msg.type === "board" && msg.end)) {
        clearReplay();
        seed = tick = 0;
      }
      receive(msg);
    };
  }

  // Some broken mobile paths never deliver a WebSocket close event.
  dial();
  const watch = window.setInterval(() => {
    if (active && session && performance.now() - lastMessage > 5000) lost();
  }, 1000);
  return { close, get current() { return active; } };
}
