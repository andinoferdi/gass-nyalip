import { randomBytes, randomInt } from "node:crypto";
import { readFileSync } from "node:fs";
import { WebSocket, WebSocketServer } from "ws";
import { horn, reactions } from "../src/engine/reactions.mjs";
import { initSync, RoomRace } from "../src/engine/pkg/mesin.js";

const alphabet = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
export const newRoomCode = () => Array.from({ length: 6 }, () => alphabet[randomInt(alphabet.length)]).join("");
export const missingRoom = "Kode ruang nggak ditemukan. Cek lagi, atau tunggu kalau temanmu sedang balapan.";
// A room code, and behind it the race when one runs in an instance of its own.
export const roomId = /^[A-Z2-9]{6}(-[A-Z2-9]{4})?$/;
const neutral = [128, 0, 0, 0];
// Ticks in one message, well below the gateway's payload limit.
const replayTicks = 4000;
const short = (v) => (typeof v === "string" && v.length <= 64 ? v : undefined);

// A Vercel instance takes no new connections for a room 300 s after the first
// one, however often they are renewed. Connections it already has live on for
// up to 300 s each. The room answers again, in a new instance, one to three
// seconds after everybody has let go of it. Measured on the Hobby plan, in ms
// of the room's age: when to renew connections (and how far apart), when an
// idle room starts over, and when a race has to be over.
const vercelLease = { renew: 225_000, gap: 10_000, closed: 295_000, restart: 308_000, last: 510_000 };

// An ordered input stream cannot drop frames to catch up. A whole race, sent
// again to a page that was reloaded, has to fit.
export const maxBuffered = 512 * 1024;
const send = (ws, data) => {
  if (ws.readyState !== WebSocket.OPEN) return;
  if (ws.bufferedAmount > maxBuffered) return ws.terminate();
  ws.send(data instanceof Uint8Array ? data : JSON.stringify(data));
};

class Room {
  players = new Map();
  phase = "lobby";
  frame = new Uint8Array(13);
  tick = 0;
  history = [];

  // born: when this instance first heard of the room. gone: forget the room.
  constructor(id, { graceMs, lease, born, gone }) {
    Object.assign(this, { id, code: id.slice(0, 6), graceMs, lease, born, gone });
    this.pulse = setInterval(() => this.beat(), 1000);
    this.pulse.unref();
  }

  get age() {
    return performance.now() - this.born;
  }

  get host() {
    return this.players.keys().next().value;
  }

  broadcast(message) {
    for (const ws of this.players.values()) send(ws, message);
  }

  roster(reason) {
    const players = Array.from(this.players, ([slot, ws]) => ({ slot, ready: ws.ready, peer: ws.peer, away: ws.away }));
    this.broadcast({ type: "room", code: this.code, host: this.host, players, phase: this.phase, reason });
  }

  // Tell browsers that the line is alive, even when their timers sleep.
  beat() {
    if (this.phase !== "race" && this.phase !== "countdown") this.broadcast({ type: "beat" });
    if (!this.lease) return;
    const { age, lease } = this;
    for (const [slot, ws] of this.players) {
      if (ws.nudged || ws.since > this.born + lease.renew || age < lease.renew + slot * lease.gap || age > lease.closed) continue;
      ws.nudged = true;
      send(ws, { type: "renew" });
    }
    if (age > lease.restart && (this.phase === "lobby" || this.phase === "results")) this.move(this.code, { phase: this.phase });
  }

  // Everybody goes on in another instance, or in a new one for the same code.
  // Each browser brings its seat and the roster along, see revive().
  move(id, { grid, phase = "lobby", reason } = {}) {
    this.stop();
    clearInterval(this.pulse);
    this.moved = { type: "move", code: id, grid, phase, reason };
    for (const ws of this.players.values()) {
      clearTimeout(ws.expiry);
      ws.room = null;
      send(ws, this.moved);
      ws.close?.();
    }
    if (id === this.id) return this.gone();
    // Whoever is reconnecting right now still has to hear where they went.
    setTimeout(this.gone, this.graceMs).unref();
  }

  // The first one back sets the table for all: the others' seats wait for them.
  revive(msg) {
    if (typeof msg.token !== "string" || msg.token.length !== 32 || !Array.isArray(msg.players)) return false;
    if (msg.players.length > 3 || !msg.players.some((p) => p?.slot === msg.slot)) return false;
    for (const p of msg.players) {
      if (![0, 1, 2].includes(p?.slot) || this.players.has(p.slot)) return false;
      const seat = { room: this, slot: p.slot, ready: p.ready === true, peer: short(p.peer), away: true, lastInput: 0 };
      this.players.set(p.slot, seat);
      this.frame[0] |= 1 << p.slot;
      this.hold(seat, this.graceMs);
    }
    const { grid } = msg;
    if (grid && this.id !== this.code && grid.seats === this.frame[0] && Number.isInteger(grid.seed) && grid.seed > 0) {
      this.prepare(grid.seed);
      setImmediate(() => RoomRace.warmup());
    } else if (msg.phase === "results") {
      this.phase = "results";
    } else if (msg.phase !== "lobby") {
      this.reason = "Server balapan terputus. Mulai lagi, ya.";
    }
    return true;
  }

  // Keep a seat for a while when its connection is gone.
  hold(seat, ms) {
    seat.expiry = setTimeout(() => {
      if (this.players.get(seat.slot) === seat) this.leave(seat.slot);
    }, ms);
    seat.expiry.unref();
  }

  join(ws, options) {
    const slot = [0, 1, 2].find((i) => !this.players.has(i));
    this.players.set(slot, ws);
    this.frame[0] |= 1 << slot;
    ws.slot = slot;
    ws.room = this;
    ws.since = performance.now();
    if (options.resumable === true) ws.token = randomBytes(24).toString("base64url");
    // Public, per-occupant signaling address. Never share the resume token.
    if (options.direct === true) ws.peer = randomBytes(12).toString("base64url");
    send(ws, { type: "seat", slot, code: this.code, token: ws.token, lease: !!this.lease });
    this.roster();
  }

  resume(ws, msg) {
    let old = Array.from(this.players.values()).find((p) => p.token && p.token === msg.token);
    if (!old) {
      // After a move the first claim of a waiting seat sets its token.
      old = this.players.get(msg.slot);
      if (!old?.away || old.token || old.peer !== short(msg.peer)) return false;
      old.token = msg.token;
    }
    if (this.moved) {
      send(ws, this.moved);
      ws.close();
      return true;
    }
    const racing = this.phase === "race" || this.phase === "countdown";
    const known = this.grid && msg.seed === this.grid.seed;
    const from = known ? msg.tick : 0;
    if (!Number.isInteger(from) || from < 0 || from > this.tick) return false;

    // Replace the connection atomically. A late close from the old gateway
    // must never remove a player who's already on the new gateway.
    clearTimeout(old.expiry);
    const { slot, token, ready, onGrid, lastInput } = old;
    // A reloaded page has to set up its direct links anew, under a new address.
    const peer = old.peer && msg.fresh === true ? randomBytes(12).toString("base64url") : old.peer;
    Object.assign(ws, { room: this, slot, token, peer, ready, onGrid, lastInput, since: performance.now() });
    this.players.set(slot, ws);
    old.room = null;
    old.close?.();
    send(ws, { type: "resumed", from, phase: this.phase, lease: !!this.lease });
    this.roster();
    if (this.grid && !known) send(ws, this.grid);
    if (racing) send(ws, { type: "count", n: this.count });
    for (let i = from; i < this.tick && this.phase === "race"; i += replayTicks) {
      const part = this.history.slice(i, i + replayTicks);
      const frames = new Uint8Array(part.length * 13);
      part.forEach((frame, k) => frames.set(frame, k * 13));
      ws.send(frames);
    }
    if (this.board) send(ws, this.board);
    return true;
  }

  // Ephemeral, never part of a physics frame or a replay on reconnect.
  react(ws, id) {
    if (this.phase !== "race" || this.players.get(ws.slot) !== ws) return;
    const now = performance.now();
    if (id === horn.id) {
      if (now < this.nextHorn[ws.slot]) return;
      this.nextHorn[ws.slot] = now + horn.ms;
    } else {
      const reaction = reactions.find((item) => item.id === id);
      if (!reaction || now < this.nextReaction[ws.slot]) return;
      this.nextReaction[ws.slot] = now + reaction.ms;
    }
    this.broadcast({ type: "reaction", slot: ws.slot, id });
  }

  signal(ws, msg) {
    if (!ws.peer || typeof msg.to !== "string" || typeof msg.value !== "string") return;
    const target = Array.from(this.players.values()).find((p) => p.peer === msg.to);
    if (!target || target === ws) return;
    if (msg.kind !== "sdp" && msg.kind !== "ice") return;
    // Only a WebRTC-capable pair can exchange descriptions. Tie the sender to
    // the authenticated socket, even when the client supplies a 'from'.
    send(target, { type: "signal", from: ws.peer, kind: msg.kind, value: msg.value });
  }

  leave(slot) {
    this.players.delete(slot);
    this.frame[0] &= ~(1 << slot);
    if (!this.players.size) return this.discard();
    if (this.phase === "grid" || this.phase === "countdown" || (this.phase === "race" && this.players.size === 1)) {
      return this.lobby("Pemain keluar.");
    }
    this.roster("Pemain keluar.");
  }

  discard() {
    this.stop();
    clearInterval(this.pulse);
    for (const p of this.players.values()) clearTimeout(p.expiry);
    this.gone();
  }

  // Back to the instance that newcomers reach with the code.
  lobby(reason) {
    if (this.id !== this.code) return this.move(this.code, { reason });
    this.stop();
    this.phase = "lobby";
    this.board = null;
    this.roster(reason);
  }

  stop() {
    clearTimeout(this.timer);
    clearTimeout(this.timeout);
    this.race?.free();
    this.race = null;
    this.grid = null;
    this.tick = 0;
    this.history = [];
  }

  prepare(seed) {
    this.nextReaction = [0, 0, 0];
    this.nextHorn = [0, 0, 0];
    this.grid = { type: "grid", seats: this.frame[0], seed };
    this.board = null;
    this.phase = "grid";
    for (const [i, p] of this.players) {
      p.onGrid = false;
      this.frame.set(neutral, 1 + 4 * i);
    }
    this.timeout = setTimeout(() => this.lobby("Ada yang belum siap. Coba lagi."), 30000);
  }

  message(ws, type) {
    if (type === "ready" && this.phase === "lobby" && !ws.ready) {
      ws.ready = true;
      this.roster();
      // Wait for the host to receive their seat before doing the one-time
      // course build. Normally this runs while they share the room code.
      if (ws.slot === this.host && !this.lease) setImmediate(() => RoomRace.warmup());
    } else if (type === "start" && ws.slot === this.host && this.phase === "lobby") {
      if (this.players.size < 2 || [...this.players.values()].some((p) => !p.ready || p.away)) return;
      const seed = randomInt(1, 2 ** 31);
      if (this.lease) {
        // A new instance can take back a lost connection during the whole race.
        const id = this.code + "-" + newRoomCode().slice(0, 4);
        return this.move(id, { grid: { seats: this.frame[0], seed }, phase: "grid" });
      }
      this.prepare(seed);
      this.broadcast(this.grid);
    } else if (type === "loaded" && this.phase === "grid") {
      ws.onGrid = true;
      if ([...this.players.values()].every((p) => p.onGrid)) this.start();
    } else if (type === "again" && ws.slot === this.host && this.phase === "results") {
      this.lobby();
    }
  }

  start() {
    clearTimeout(this.timeout);
    this.race = new RoomRace(this.grid.seats, this.grid.seed);
    this.phase = "countdown";
    const go = performance.now() + 3000;
    this.count = 3;
    this.broadcast({ type: "count", n: 3 });
    let deadline = null;
    const last = this.lease ? Math.floor((this.lease.last - this.age - 48000) * 60 / 1000) : Infinity;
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
        this.history.push(frame);
        this.broadcast(frame);
        if (!board) continue;
        const order = Array.from(this.players.keys(), (slot) => ({ slot, s: board[2 * slot], time: board[2 * slot + 1] }));
        order.sort((a, b) => (a.time || Infinity) - (b.time || Infinity) || b.s - a.s);
        if ((order[0].time || tick > last) && deadline === null) deadline = tick + 45 * 60;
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
// lease: the limits of an instance that is only lent for a while, true on Vercel.
/** @param {{ graceMs?: number, awayMs?: number, lease?: typeof vercelLease | boolean }} [options] */
export function createRoomHandler({ graceMs = 60000, awayMs = 45000, lease } = {}) {
  if (lease === true) lease = vercelLease;
  initSync({ module: readFileSync(new URL("../src/engine/pkg/mesin_bg.wasm", import.meta.url)) });
  const rooms = new Map();
  const seen = new Map();
  function open(id) {
    // An instance that answers after its time is up has got a new lease.
    const now = performance.now();
    if (!(now - seen.get(id) < (lease?.restart ?? 0))) seen.set(id, now);
    const room = new Room(id, {
      graceMs, lease, born: seen.get(id),
      gone: () => { if (rooms.get(id) === room) rooms.delete(id); },
    });
    rooms.set(id, room);
    return room;
  }
  // Between two instances a room is nowhere for a moment. Newcomers wait for it.
  async function find(id) {
    for (let i = 0; lease && i < 30 && !rooms.has(id); i++) await new Promise((resolve) => setTimeout(resolve, 100));
    return rooms.get(id);
  }
  return (ws, assignedCode = "") => {
    watchSocket(ws, () => ws.room);
    const leave = () => {
      const room = ws.room;
      if (!room || room.players.get(ws.slot) !== ws) return;
      ws.room = null;
      room.leave(ws.slot);
    };
    ws.on("close", () => {
      if (!ws.room || !ws.token) return leave();
      ws.away = true;
      ws.room.hold(ws, ws.reloads ? awayMs : graceMs);
      ws.room.roster();
    });
    // Inputs queue up while a connection stalls and arrive all at once: up to
    // 20 s of them are fine.
    const burst = 1200;
    let last = performance.now();
    let budget = burst;
    let waiting = false;
    ws.on("message", async (data, binary) => {
      if (ws.readyState !== WebSocket.OPEN) return;
      const now = performance.now();
      budget = Math.min(burst, budget + (now - last) * 0.15) - Math.ceil(Math.max(1, data.length) / 256);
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
      if (ws.room && msg?.type === "reaction") return ws.room.react(ws, msg.id);
      if (ws.room && msg?.type === "signal") return ws.room.signal(ws, msg);
      if (ws.room && msg?.type === "ping" && Number.isFinite(msg.sent)) {
        return send(ws, { type: "pong", sent: msg.sent });
      }
      if (ws.room && msg?.type === "leave") {
        leave();
        return ws.close(1000);
      }
      if (ws.room && msg?.type === "away") {
        ws.reloads = true;
        return ws.close(1000);
      }
      if (waiting) return;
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
        open(id).join(ws, msg);
      } else if (msg?.type === "join" || msg?.type === "resume") {
        const id = typeof msg.code === "string" && msg.code.trim().toUpperCase();
        let room = rooms.get(id);
        if (msg.type === "resume" && roomId.test(id) && (!assignedCode || id === assignedCode)) {
          // They have been somewhere else since this room sent them off.
          if (room?.moved && room.moved.code === msg.last) room = undefined;
          if (!room) {
            room = open(id);
            if (!room.revive(msg)) {
              room.discard();
              room = undefined;
            }
          }
        } else if (msg.type === "join" && !room) {
          waiting = true;
          room = await find(id);
          waiting = false;
          if (ws.readyState !== WebSocket.OPEN) return;
        }
        if (!room || (assignedCode && id !== assignedCode)) return fail(missingRoom);
        if (msg.type === "resume") {
          if (!room.resume(ws, msg)) return fail("Sesi balapan berakhir. Gabung lagi dengan kode ruang.");
          // This instance does not know the race that was going on.
          const { reason } = room;
          room.reason = undefined;
          if (reason) room.lobby(reason);
          return;
        }
        if (room.moved) return fail("Balapan sudah mulai. Tunggu putaran berikutnya.");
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
