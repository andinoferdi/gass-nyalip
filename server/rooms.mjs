import { randomBytes, randomInt } from "node:crypto";
import { readFileSync } from "node:fs";
import { WebSocket, WebSocketServer } from "ws";
import { initSync, RoomRace } from "../src/engine/pkg/mesin.js";

const alphabet = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
export const newRoomCode = () => Array.from({ length: 6 }, () => alphabet[randomInt(alphabet.length)]).join("");
export const missingRoom = "Kode ruang nggak ditemukan. Cek lagi, ya.";
const neutral = [128, 0, 0, 0];
const historyTicks = 20 * 60;
const send = (ws, data) => {
  if (ws.readyState !== WebSocket.OPEN) return;
  // An ordered input stream cannot drop frames to catch up.
  if (ws.bufferedAmount > 64 * 1024) return ws.terminate();
  ws.send(data instanceof Uint8Array ? data : JSON.stringify(data));
};

class Room {
  players = new Map();
  phase = "lobby";
  frame = new Uint8Array(13);
  tick = 0;
  history = new Array(historyTicks);

  constructor(code) {
    this.code = code;
  }

  get host() {
    return this.players.keys().next().value;
  }

  broadcast(message) {
    for (const ws of this.players.values()) send(ws, message);
  }

  roster(reason) {
    const players = Array.from(this.players, ([slot, ws]) => ({ slot, ready: ws.ready, peer: ws.peer }));
    this.broadcast({ type: "room", code: this.code, host: this.host, players, phase: this.phase, reason });
  }

  join(ws, options) {
    const slot = [0, 1, 2].find((i) => !this.players.has(i));
    this.players.set(slot, ws);
    this.frame[0] |= 1 << slot;
    ws.slot = slot;
    ws.room = this;
    if (options.resumable === true) ws.token = randomBytes(24).toString("base64url");
    // Public, per-occupant signaling address. Never share the resume token.
    if (options.direct === true) ws.peer = randomBytes(12).toString("base64url");
    send(ws, { type: "seat", slot, code: this.code, token: ws.token });
    this.roster();
  }

  resume(ws, msg) {
    const old = Array.from(this.players.values()).find((p) => p.token && p.token === msg.token);
    if (!old) return false;
    const racing = this.phase === "race" || this.phase === "countdown";
    if (racing && msg.seed !== this.grid.seed) return false;
    const from = this.grid && msg.seed === this.grid.seed ? msg.tick : 0;
    if (!Number.isInteger(from) || from < 0 || from > this.tick || this.tick - from > historyTicks) return false;

    // Replace the connection atomically. A late close from the old gateway
    // must never remove a player who's already on the new gateway.
    clearTimeout(old.expiry);
    const { slot, token, peer, ready, onGrid, lastInput } = old;
    Object.assign(ws, { room: this, slot, token, peer, ready, onGrid, lastInput });
    this.players.set(slot, ws);
    old.room = null;
    old.close();
    send(ws, { type: "resumed", from, phase: this.phase });
    this.roster();
    if (this.phase === "grid" && msg.seed !== this.grid.seed) send(ws, this.grid);
    if (racing) send(ws, { type: "count", n: this.count });
    if (this.tick > from && this.phase === "race") {
      const frames = new Uint8Array((this.tick - from) * 13);
      for (let i = from; i < this.tick; i++) frames.set(this.history[i % historyTicks], (i - from) * 13);
      send(ws, frames);
    }
    if (this.board) send(ws, this.board);
    return true;
  }

  signal(ws, msg) {
    if (!ws.peer || typeof msg.to !== "string" || typeof msg.value !== "string") return;
    const target = Array.from(this.players.values()).find((p) => p.peer === msg.to);
    if (!target || target === ws) return;
    if (msg.kind !== "sdp" && msg.kind !== "ice") return;
    // Only an opted-in pair can exchange descriptions. Tie the sender to
    // the authenticated socket, even when the client supplies a 'from'.
    send(target, { type: "signal", from: ws.peer, kind: msg.kind, value: msg.value });
  }

  leave(slot) {
    this.players.delete(slot);
    this.frame[0] &= ~(1 << slot);
    if (!this.players.size) return this.stop();
    if (this.phase === "grid" || this.phase === "countdown" || (this.phase === "race" && this.players.size === 1)) {
      this.stop();
      this.phase = "lobby";
      this.board = null;
    }
    this.roster("Pemain keluar.");
  }

  stop() {
    clearTimeout(this.timer);
    clearTimeout(this.timeout);
    this.race?.free();
    this.race = null;
    this.grid = null;
    this.tick = 0;
  }

  message(ws, type) {
    if (type === "ready" && this.phase === "lobby" && !ws.ready) {
      ws.ready = true;
      this.roster();
      // Wait for the host to receive their seat before doing the one-time
      // course build. Normally this runs while they share the room code.
      if (ws.slot === this.host) setImmediate(() => RoomRace.warmup());
    } else if (type === "start" && ws.slot === this.host && this.phase === "lobby") {
      if (this.players.size < 2 || [...this.players.values()].some((p) => !p.ready)) return;
      const seed = randomInt(1, 2 ** 31);
      this.race = new RoomRace(this.frame[0], seed);
      this.grid = { type: "grid", seats: this.frame[0], seed };
      this.board = null;
      this.phase = "grid";
      for (const [i, p] of this.players) {
        p.onGrid = false;
        this.frame.set(neutral, 1 + 4 * i);
      }
      this.broadcast(this.grid);
      this.timeout = setTimeout(() => {
        this.stop();
        this.phase = "lobby";
        this.roster("Ada yang belum siap. Coba lagi.");
      }, 30000);
    } else if (type === "loaded" && this.phase === "grid") {
      ws.onGrid = true;
      if ([...this.players.values()].every((p) => p.onGrid)) this.start();
    } else if (type === "again" && ws.slot === this.host && this.phase === "results") {
      this.phase = "lobby";
      this.board = null;
      this.roster();
    }
  }

  start() {
    clearTimeout(this.timeout);
    this.phase = "countdown";
    const go = performance.now() + 3000;
    this.count = 3;
    this.broadcast({ type: "count", n: 3 });
    let deadline = null;
    // Schedule against absolute deadlines. A repeating 16.67 ms Node timer
    // rounds down to 16 ms, periodically leaving an entire interval empty.
    const schedule = (at) => {
      this.timer = setTimeout(run, Math.max(1, Math.ceil(at - performance.now())));
    };
    const run = () => {
      const elapsed = performance.now() - go;
      if (elapsed < 0) {
        const n = Math.ceil(-elapsed / 1000);
        if (n !== this.count) this.broadcast({ type: "count", n });
        this.count = n;
        return schedule(go - (n - 1) * 1000);
      }
      if (this.phase === "countdown") {
        this.phase = "race";
        this.count = 0;
        this.broadcast({ type: "count", n: 0 });
      }
      // Follow elapsed time, including when a Node timer fires a little late.
      const target = Math.min(this.tick + 6, Math.floor(elapsed * 60 / 1000) + 1);
      while (this.tick < target) {
        for (const [i, ws] of this.players) {
          if (performance.now() - ws.lastInput > 1000) this.frame.set(neutral, 1 + 4 * i);
        }
        // Only cross the Wasm boundary with standings on scoreboard ticks.
        const tick = ++this.tick;
        const board = tick % 6 === 0 ? this.race.advance(this.frame) : this.race.step(this.frame);
        const frame = this.frame.slice();
        this.history[(tick - 1) % historyTicks] = frame;
        this.broadcast(frame);
        if (!board) continue;
        const order = Array.from(this.players.keys(), (slot) => ({ slot, s: board[2 * slot], time: board[2 * slot + 1] }));
        order.sort((a, b) => (a.time || Infinity) - (b.time || Infinity) || b.s - a.s);
        if (order[0].time && deadline === null) deadline = tick + 45 * 60;
        const remaining = deadline === null ? null : Math.ceil((deadline - tick) / 60);
        const end = remaining === 0 || order.every((r) => r.time);
        this.board = { type: "board", order, end, remaining };
        this.broadcast(this.board);
        if (end) {
          this.stop();
          this.phase = "results";
          return;
        }
      }
      schedule(go + this.tick * 1000 / 60);
    };
    schedule(go - 2000);
  }
}

// Session descriptions need more space than the four-byte controls.
export const maxPayload = 8192;

export function watchSocket(ws, connected) {
  let alive = true;
  const heartbeat = setInterval(() => {
    if (!alive || !connected()) return ws.terminate();
    alive = false;
    ws.ping();
  }, 20000);
  heartbeat.unref();
  ws.on("pong", () => { alive = true; });
  ws.on("message", () => { alive = true; });
  ws.on("error", () => ws.terminate());
  ws.on("close", () => clearInterval(heartbeat));
}

// One registry per server or warm function instance, shared across upgrades.
export function createRoomHandler({ graceMs = 15000 } = {}) {
  initSync({ module: readFileSync(new URL("../src/engine/pkg/mesin_bg.wasm", import.meta.url)) });
  const rooms = new Map();
  return (ws, assignedCode = "") => {
    watchSocket(ws, () => ws.room);
    const leave = () => {
      const room = ws.room;
      if (!room || room.players.get(ws.slot) !== ws) return;
      ws.room = null;
      room.leave(ws.slot);
      if (!room.players.size) rooms.delete(room.code);
    };
    ws.on("close", () => {
      if (!ws.room || !ws.token) return leave();
      ws.expiry = setTimeout(leave, graceMs);
      ws.expiry.unref();
    });
    // Allow a brief burst of queued inputs when a mobile connection recovers.
    let last = performance.now();
    let budget = 300;
    ws.on("message", (data, binary) => {
      if (ws.readyState !== WebSocket.OPEN) return;
      const now = performance.now();
      budget = Math.min(300, budget + (now - last) * 0.15) - Math.ceil(Math.max(1, data.length) / 256);
      last = now;
      if (budget < 0) return ws.close(1008);
      if (binary) {
        if (ws.room?.race && data.length === 4) {
          ws.lastInput = now;
          ws.room.frame.set(data, 1 + 4 * ws.slot);
        }
        return;
      }
      let msg;
      try {
        msg = JSON.parse(data);
      } catch {
        return ws.close(1007);
      }
      if (ws.room && msg?.type === "signal") return ws.room.signal(ws, msg);
      if (ws.room && msg?.type === "ping" && Number.isFinite(msg.sent)) {
        return send(ws, { type: "pong", sent: msg.sent, region: process.env.VERCEL_REGION });
      }
      if (ws.room && msg?.type === "leave") {
        leave();
        return ws.close(1000);
      }
      if (ws.room) return ws.room.message(ws, msg?.type);
      const fail = (reason) => {
        send(ws, { type: "error", reason });
        ws.close();
      };
      if (msg?.type === "create") {
        // A routed connection must stay on its affinity key, even on collision.
        if (assignedCode && rooms.has(assignedCode)) return fail("Kode ruang sudah dipakai. Coba buat ruang lagi.");
        let id = assignedCode || newRoomCode();
        while (rooms.has(id)) id = newRoomCode();
        rooms.set(id, new Room(id));
        rooms.get(id).join(ws, msg);
      } else if (msg?.type === "join" || msg?.type === "resume") {
        const id = typeof msg.code === "string" && msg.code.trim().toUpperCase();
        const room = rooms.get(id);
        if (!room || (assignedCode && id !== assignedCode)) return fail(missingRoom);
        if (msg.type === "resume") {
          if (!room.resume(ws, msg)) return fail("Sesi balapan berakhir. Gabung lagi dengan kode ruang.");
          return;
        }
        if (room.players.size >= 3) return fail("Ruang penuh. Maksimal 3 pemain.");
        if (room.phase !== "lobby") return fail("Balapan sudah mulai. Tunggu putaran berikutnya.");
        room.join(ws, msg);
      } else ws.close(1008);
    });
  };
}

export function attachRooms(server) {
  const sockets = new WebSocketServer({ noServer: true, maxPayload });
  sockets.on("connection", createRoomHandler());
  server.on("upgrade", (req, socket, head) => {
    if (req.url !== "/race") return;
    sockets.handleUpgrade(req, socket, head, (ws) => sockets.emit("connection", ws));
  });
  server.on("close", () => sockets.close());
  return sockets;
}
