// The gateway and the room each run inside one time-limited invocation.
// Keep the old connection usable until the room accepts the replacement.
type Session = { code: string; slot: number; token: string };
type Handshake = Session & { type: "seat"; lease?: boolean };
type Grid = { seats: number; seed: number };
type Seat = { slot: number; ready: boolean; peer?: string };
// What a new room instance needs to know to go on: who sat where, and what for.
type Table = { players: Seat[]; phase: string; grid?: Grid; last?: string };
type Move = { type: "move"; code: string; grid?: Grid; phase: string; reason?: string };
export type Saved = { session: Session; table: Table };

// A held seat outlives a reload of the page. The server gives it 45 s.
const store = "gass-ruang";
export function savedRace(): Saved | undefined {
  try {
    const saved = JSON.parse(sessionStorage.getItem(store) ?? "null");
    return saved && Date.now() - saved.at < 45000 ? saved : undefined;
  } catch {
    // Storage may be switched off. Then a reload means joining again.
  }
}

export function openRaceSocket<T extends { type: string }>(
  url: string,
  code: string | null,
  receive: (message: T) => void,
  drive: (frame: Uint8Array) => void,
  resumed: (phase: string) => void,
  reconnecting: (active: boolean) => void,
  fail: (reason: string) => void,
  direct = false,
  saved?: Saved,
) {
  if (saved) sessionStorage.removeItem(store);
  let active: WebSocket | undefined;
  let opening: WebSocket | undefined;
  let session = saved?.session;
  let table: Table = saved?.table ?? { players: [], phase: "lobby" };
  let fresh = !!saved;
  let moving = 0;
  let closed = false;
  let retry = 0;
  let deadline = 0;
  let renewal = 0;
  let timeout = 0;
  let attempts = 0;
  let patience = 4500;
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

  function close(reloading = false) {
    if (closed) return;
    closed = true;
    clearReplay();
    window.clearInterval(watch);
    window.clearTimeout(timeout);
    window.clearTimeout(deadline);
    window.clearTimeout(renewal);
    window.clearTimeout(retry);
    window.clearTimeout(moving);
    if (reloading && session) {
      try {
        sessionStorage.setItem(store, JSON.stringify({ session, table, at: Date.now() }));
      } catch {
        reloading = false;
      }
    }
    if (active?.readyState === WebSocket.OPEN) active.send(JSON.stringify({ type: reloading ? "away" : "leave" }));
    active?.close();
    opening?.close();
  }

  function lost() {
    if (closed || deadline) return;
    if (!session) return fail("Koneksi terputus. Coba masuk lagi.");
    reconnecting(true);
    // The room holds the seat for a minute.
    deadline = window.setTimeout(() => fail("Koneksi terputus. Masuk lagi dengan kode ruang."), 60000);
    if (!opening) {
      window.clearTimeout(retry);
      dial();
    }
  }

  function retryLater() {
    if (closed || !session) return;
    // A room that starts over answers again within three seconds.
    retry = window.setTimeout(dial, moving ? 300 : Math.min(2000, 200 * 2 ** attempts++));
  }

  // The room goes on in another instance. Take the seat and the roster there.
  function move(msg: Move) {
    if (!session) return;
    const same = msg.code === session.code;
    table = { players: table.players, phase: msg.phase, grid: msg.grid, last: session.code };
    session.code = msg.code;
    seed = tick = 0;
    clearReplay();
    const old = [active, opening];
    active = opening = undefined;
    for (const socket of old) socket?.close();
    window.clearTimeout(timeout);
    window.clearTimeout(retry);
    window.clearTimeout(renewal);
    window.clearTimeout(moving);
    window.clearTimeout(deadline);
    // Usually nobody notices. Say so if it takes longer.
    moving = window.setTimeout(() => reconnecting(true), 4000);
    deadline = window.setTimeout(() => fail("Koneksi terputus. Masuk lagi dengan kode ruang."), 60000);
    // The same code only answers once everybody has let go of the old instance.
    patience = same ? 2000 : 4500;
    if (same) retry = window.setTimeout(dial, 1000);
    else dial();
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
    }, session ? patience : 12000);
    socket.onopen = () => {
      if (opening !== socket || closed) return;
      socket.send(JSON.stringify(session
        ? {
            type: "resume", ...session, seed, tick, fresh, ...table,
            peer: table.players.find((p) => p.slot === session!.slot)?.peer,
          }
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
        // The room went on somewhere else while this line was down.
        if (msg.type === "move" && session) {
          move(msg);
          return receive(msg);
        }
        if (msg.type !== (session ? "resumed" : "seat")) return;
        if (msg.type === "seat") {
          const seat = msg as Handshake;
          if (seat.token) session = { code: seat.code, slot: seat.slot, token: seat.token };
        } else if (msg.phase === "race") {
          overlap = Math.max(0, tick - msg.from);
        }
        table.grid = table.last = undefined;
        const previous = active;
        active = socket;
        opening = undefined;
        previous?.close();
        window.clearTimeout(timeout);
        window.clearTimeout(deadline);
        window.clearTimeout(renewal);
        window.clearTimeout(moving);
        deadline = attempts = moving = 0;
        patience = 4500;
        lastMessage = performance.now();
        // A room on lent time says itself when to renew. A proxy may have a
        // limit of its own, so elsewhere do it now and then, one by one.
        if (session && !msg.lease) {
          renewal = window.setTimeout(dial, 210000 + session.slot * 15000);
        }
        if (msg.type === "resumed") {
          reconnecting(false);
          // A reloaded page has not heard yet where it sits.
          if (fresh) receive({ type: "seat", slot: session!.slot } as unknown as T);
          fresh = false;
          resumed(msg.phase);
          return;
        }
      }
      lastMessage = performance.now();
      if (msg.type === "beat") return;
      if (msg.type === "renew") return dial();
      if (msg.type === "move") {
        move(msg);
        return receive(msg);
      }
      if (msg.type === "room") table = { players: msg.players, phase: msg.phase };
      if (msg.type === "board" && msg.end) table.phase = "results";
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
    if (active && session && performance.now() - lastMessage > 2500) lost();
  }, 500);
  return { close, get current() { return active; } };
}
