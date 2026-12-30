import assert from "node:assert/strict";
import { once } from "node:events";
import { createServer } from "node:http";
import { test } from "node:test";
import { WebSocket, WebSocketServer } from "ws";
import { relayPlayer } from "../server/relay.mjs";
import { attachRooms, createRoomHandler } from "../server/rooms.mjs";
import { RoomRace } from "../src/engine/pkg/mesin.js";

async function setup(t, relay) {
  const server = createServer();
  const sockets = relay ? new WebSocketServer({ server, path: "/race" }).on("connection", relay) : attachRooms(server);
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(() => {
    for (const ws of sockets.clients) ws.terminate();
    server.close();
  });
  return async (code, direct = false) => {
    const ws = new WebSocket(`ws://127.0.0.1:${server.address().port}/race`);
    const queue = [];
    const send = (type) => ws.send(JSON.stringify({ type, code, direct }));
    const next = async (type) => {
      while (true) {
        if (!queue.length) {
          const signal = AbortSignal.timeout(12000);
          await once(ws, "message", { signal });
        }
        const msg = queue.shift();
        // The browser consumes heartbeats before delivering room messages.
        if (msg.type === "beat" && type !== "beat") continue;
        if (type === undefined || msg.type === type) return msg;
      }
    };
    ws.on("message", (data, binary) => queue.push(binary ? data : JSON.parse(data)));
    await once(ws, "open");
    send(code ? "join" : "create");
    return { ws, next, send };
  };
}

test("separate gateways route a code to one room and release it after the last player leaves", async (t) => {
  const owner = createRoomHandler();
  const upstream = new WebSocketServer({ host: "127.0.0.1", port: 0 });
  await once(upstream, "listening");
  t.after(() => upstream.close());
  const routed = [];
  upstream.on("connection", (ws, request) => {
    const code = request.url.slice(1);
    routed.push(code);
    owner(ws, code);
  });
  const relay = (ws) => relayPlayer(ws, (code) => new WebSocket(`ws://127.0.0.1:${upstream.address().port}/${code}`));
  const first = await setup(t, relay);
  const second = await setup(t, relay);
  const host = await first();
  const { code } = await host.next("room");
  const guest = await second(code.toLowerCase());
  assert.equal((await guest.next("seat")).slot, 1);
  assert.deepEqual(routed, [code, code]);
  assert.deepEqual(await guest.next("room"), await host.next("room"));
  guest.ws.send(JSON.stringify({ type: "ping", sent: 123.5 }));
  const pong = await guest.next();
  assert.equal(pong.type, "pong");
  assert.equal(pong.sent, 123.5);
  guest.send("ready");
  // The latency probe goes to the room owner and back to its sender only.
  assert.equal((await host.next()).players[1].ready, true);
  await guest.next("room");
  host.ws.close();
  assert.equal((await guest.next("room")).host, 1);
  const [last] = upstream.clients;
  guest.ws.close();
  await once(last, "close");
  assert.match((await (await first(code)).next("error")).reason, /nggak ditemukan/);
});

test("only clients advertising WebRTC support in the same room can exchange WebRTC signals", async (t) => {
  const connect = await setup(t);
  const host = await connect(null, true);
  const { code } = await host.next("room");
  const guest = await connect(code, true);
  await guest.next("room");
  const third = await connect(code);
  const { players: [a, b, c] } = await third.next("room");
  await guest.next("room");
  assert.ok(a.peer && b.peer && a.peer !== b.peer);
  assert.equal(c.peer, undefined);
  const signal = { type: "signal", kind: "sdp", value: "x".repeat(1024) };
  host.ws.send(JSON.stringify({ ...signal, to: b.peer, from: "spoof" }));
  assert.deepEqual(await guest.next(), { ...signal, from: a.peer });

  third.ws.send(JSON.stringify({ ...signal, to: b.peer }));
  third.send("ready");
  assert.equal((await guest.next()).type, "room");
  assert.equal((await third.next()).type, "room");

  const other = await connect(null, true);
  const outsider = (await other.next("room")).players[0];
  host.ws.send(JSON.stringify({ ...signal, to: outsider.peer }));
  host.send("ready");
  assert.equal((await guest.next()).type, "room");
  other.send("ready");
  assert.equal((await other.next()).type, "room");
});

test("room codes, three distinct seats, capacity, host transfer and cleanup", async (t) => {
  const connect = await setup(t);
  const a = await connect();
  assert.equal((await a.next()).slot, 0);
  const { code } = await a.next();
  assert.match(code, /^[A-Z2-9]{6}$/);
  const other = await connect();
  assert.notEqual((await other.next("room")).code, code);
  assert.match((await (await connect("000000")).next()).reason, /nggak ditemukan/);
  const b = await connect(code.toLowerCase());
  assert.equal((await b.next()).slot, 1);
  const c = await connect(code);
  assert.equal((await c.next()).slot, 2);
  const full = await c.next();
  assert.deepEqual(full.players.map((p) => p.slot), [0, 1, 2]);
  assert.match((await (await connect(code)).next()).reason, /penuh/);
  a.ws.close();
  const after = await c.next();
  assert.equal(after.host, 1);
  assert.equal(after.players.length, 2);
  const d = await connect(code);
  assert.equal((await d.next()).slot, 0);
  assert.equal((await d.next()).host, 1);
  for (const p of [b, c, d]) {
    p.ws.close();
    await once(p.ws, "close");
  }
  assert.match((await (await connect(code)).next()).reason, /nggak ditemukan/);
});

test("only a ready host can launch a shared race, which survives a departure", async (t) => {
  const connect = await setup(t);
  const a = await connect();
  const { code } = await a.next("room");
  a.send("ready");
  a.send("start");
  const b = await connect(code);
  assert.equal((await b.next()).slot, 1);
  b.send("ready");
  const c = await connect(code);
  assert.equal((await c.next()).slot, 2);
  assert.equal((await c.next()).phase, "lobby");
  a.send("start");
  b.send("start");
  c.send("ready");
  const ready = await c.next();
  assert.equal(ready.phase, "lobby");
  assert.ok(ready.players.every((p) => p.ready));
  a.send("start");
  const grid = await a.next("grid");
  assert.equal(grid.seats, 7);
  const reference = new RoomRace(grid.seats, grid.seed);
  t.after(() => reference.free());
  for (const player of [b, c]) assert.deepEqual(await player.next("grid"), grid);
  for (const player of [a, b, c]) player.send("loaded");
  for (const n of [3, 2, 1, 0]) {
    for (const player of [a, b, c]) assert.equal((await player.next()).n, n);
    if (n === 1) b.ws.send(Uint8Array.of(128, 255, 0, 0));
  }
  b.ws.send(Uint8Array.of(128, 255, 0, 0));
  let sawGas = false;
  for (let tick = 1; tick <= 30; tick++) {
    const packet = await a.next();
    assert.equal(packet.length, 13);
    assert.equal(packet[0], 7);
    assert.deepEqual(await b.next(), packet);
    assert.deepEqual(await c.next(), packet);
    if (packet[6] === 255) sawGas = true;
    const standings = reference.advance(packet);
    if (tick % 6 === 0) {
      const board = await a.next();
      assert.deepEqual(await b.next(), board);
      assert.deepEqual(await c.next(), board);
      for (const { slot, s } of board.order) assert.equal(s, standings[slot * 2]);
    }
  }
  assert.ok(sawGas);
  a.ws.close();
  const smaller = await b.next("room");
  assert.equal(smaller.host, 1);
  assert.equal(smaller.phase, "race");
  assert.equal((await b.next("board")).order.length, 2);
  assert.match((await (await connect(code)).next()).reason, /sudah mulai/);
  c.ws.close();
  assert.equal((await b.next("room")).phase, "lobby");
});

test("the host can reopen the same code for a rematch after the last finish", async (t) => {
  const connect = await setup(t);
  const a = await connect();
  const { code } = await a.next("room");
  const b = await connect(code);
  a.send("ready");
  b.send("ready");
  let lobby;
  do {
    lobby = await b.next("room");
  } while (!lobby.players.every((p) => p.ready));
  // Simulate the last few frames of a race. The engine tests cover crossing the line.
  t.mock.method(RoomRace.prototype, "advance", () => [5273, 194.2, 5286, 193.7, -1, -1]);
  a.send("start");
  for (const player of [a, b]) {
    await player.next("grid");
    player.send("loaded");
  }
  const result = await a.next("board");
  assert.equal(result.end, true);
  assert.deepEqual(result.order.map((r) => r.slot), [1, 0]);
  assert.deepEqual(await b.next("board"), result);
  a.send("again");
  for (const player of [a, b]) {
    const reopened = await player.next("room");
    assert.equal(reopened.code, code);
    assert.equal(reopened.phase, "lobby");
    assert.deepEqual(reopened.players, lobby.players);
  }
  const c = await connect(code);
  assert.equal((await c.next()).slot, 2);
});

test("a resumable seat is private and released when its owner stays offline", async (t) => {
  const owner = createRoomHandler({ graceMs: 150 });
  const connect = await setup(t, (ws) => owner(ws));
  const a = await connect();
  const { code } = await a.next("room");
  const b = new WebSocket(a.ws.url);
  await once(b, "open");
  b.send(JSON.stringify({ type: "join", code, resumable: true }));
  const { token } = JSON.parse((await once(b, "message"))[0]);
  assert.ok(token);
  const roster = await a.next("room");
  assert.ok(!JSON.stringify(roster).includes(token));
  const other = new WebSocket(a.ws.url);
  await once(other, "open");
  other.send(JSON.stringify({ type: "resume", code, token: "wrong", tick: 0 }));
  assert.equal(JSON.parse((await once(other, "message"))[0]).type, "error");
  b.terminate();
  // The others see at once that he is trying to get back in.
  assert.equal((await a.next("room")).players[1].away, true);
  assert.equal((await a.next("room")).players.length, 1);
});

test("browser renews through a gateway and recovers a broken socket without repeating a tick", { timeout: 25000 }, async (t) => {
  // Run the browser transport with real sockets and trigger its renewal timer early.
  const { readFileSync } = await import("node:fs");
  const { runInNewContext } = await import("node:vm");
  const { default: ts } = await import("typescript");
  const source = readFileSync(new URL("../src/engine/race-socket.ts", import.meta.url), "utf8");
  const js = ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.CommonJS } });
  let renew;
  const window = {
    setInterval, clearInterval, clearTimeout,
    setTimeout(fn, ms) {
      if (ms > 180000 && ms < 300000) renew = fn;
      return setTimeout(fn, ms);
    },
  };
  const exports = {};
  runInNewContext(js.outputText, { exports, WebSocket, window, performance, ArrayBuffer, Uint8Array });
  const owner = createRoomHandler();
  const upstream = new WebSocketServer({ host: "127.0.0.1", port: 0 });
  await once(upstream, "listening");
  upstream.on("connection", (ws, req) => owner(ws, req.url.slice(1)));
  t.after(() => upstream.close());
  let dials = 0;
  const connect = await setup(t, (ws) => relayPlayer(ws, async (code) => {
    // Force overlap on planned renewal and missed frames on a network failure.
    if (++dials > 2) await new Promise((resolve) => setTimeout(resolve, 130));
    return new WebSocket(`ws://127.0.0.1:${upstream.address().port}/${code}`);
  }));
  const host = await connect();
  const { code } = await host.next("room");
  host.send("ready");
  const expected = [];
  host.ws.on("message", (data, binary) => {
    if (binary) {
      expected.push(data);
      host.ws.send(Uint8Array.of(128, expected.length % 256, 0, 0));
    }
  });
  let handoffs = 0;
  const actual = [];
  const guest = exports.openRaceSocket(host.ws.url, code, (msg) => {
    if (msg.type === "seat") guest.current.send('{"type":"ready"}');
    if (msg.type === "grid") guest.current.send('{"type":"loaded"}');
    if (msg.type === "board") assert.equal(msg.remaining, null);
  }, (frame) => actual.push(Buffer.from(frame)), (phase) => {
    assert.equal(phase, "race");
    handoffs++;
  }, () => {}, assert.fail);
  t.after(() => guest.close());
  let ready;
  do { ready = await host.next("room"); } while (ready.players.length !== 2 || !ready.players.every((p) => p.ready));
  host.send("start");
  await host.next("grid");
  host.send("loaded");
  await host.next("board");
  renew();
  while (handoffs < 1) await host.next("board");
  guest.current.terminate();
  while (handoffs < 2) await host.next("board");
  await host.next("board");
  const n = Math.min(expected.length, actual.length);
  assert.ok(n > 12);
  assert.ok(Math.abs(expected.length - actual.length) < 6);
  assert.deepEqual(actual.slice(0, n), expected.slice(0, n));
  guest.close();
  let lobby;
  do { lobby = await host.next("room"); } while (lobby.phase !== "lobby");
  assert.equal(lobby.players.length, 1);
});

// Behaves like Vercel as measured on the live site, only faster: an instance
// answers no new connection once it is a life old, every connection ends when
// it is a life old itself, and a new instance starts after all have let go.
async function platform(t, life, lease) {
  const instances = new Map();
  const upstream = new WebSocketServer({ host: "127.0.0.1", port: 0 });
  await once(upstream, "listening");
  t.after(() => {
    for (const ws of upstream.clients) ws.terminate();
    upstream.close();
  });
  const limit = (ws) => {
    const end = setTimeout(() => ws.terminate(), life).unref();
    ws.on("close", () => clearTimeout(end));
  };
  upstream.on("connection", (ws, req) => {
    const id = req.url.slice(1);
    let it = instances.get(id);
    if (!it || it.dead || (performance.now() - it.born > life && !it.open && performance.now() - it.left > life / 30)) {
      it = { born: performance.now(), open: 0, left: 0, accept: createRoomHandler({ lease, graceMs: 6000 }), started: (it?.started ?? 0) + 1 };
      instances.set(id, it);
    }
    limit(ws);
    if (performance.now() - it.born > life) return;
    it.open++;
    ws.on("close", () => {
      it.open--;
      it.left = performance.now();
    });
    it.accept(ws, id);
  });
  const connect = await setup(t, (ws) => {
    limit(ws);
    relayPlayer(ws, (id) => new WebSocket(`ws://127.0.0.1:${upstream.address().port}/${id}`));
  });
  return { connect, instances, upstream };
}

async function browserTransport() {
  const { readFileSync } = await import("node:fs");
  const { runInNewContext } = await import("node:vm");
  const { default: ts } = await import("typescript");
  const source = readFileSync(new URL("../src/engine/race-socket.ts", import.meta.url), "utf8");
  const js = ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.CommonJS } });
  const exports = {};
  const window = { setInterval, clearInterval, setTimeout, clearTimeout };
  const kept = new Map();
  const sessionStorage = {
    getItem: (k) => kept.get(k) ?? null, setItem: (k, v) => kept.set(k, v), removeItem: (k) => kept.delete(k),
  };
  runInNewContext(js.outputText, { exports, WebSocket, window, performance, ArrayBuffer, Uint8Array, sessionStorage });
  return exports;
}

test("a room and its races outlive the instances they run in", { timeout: 60000 }, async (t) => {
  const life = 7000;
  const lease = { renew: 3500, gap: 400, closed: 6700, restart: 7200, last: 1e9 };
  const { connect, instances, upstream } = await platform(t, life, lease);
  const { advance } = RoomRace.prototype;
  t.after(() => { RoomRace.prototype.advance = advance; });
  let finish = false;
  RoomRace.prototype.advance = function (frame) {
    const board = advance.call(this, frame);
    return finish ? board.map((v, i) => (i % 2 ? 60 : v)) : board;
  };
  const probe = await connect("AAAAAA");
  const url = probe.ws.url;
  probe.ws.close();
  const { openRaceSocket: open } = await browserTransport();
  const lost = [];
  function player(code) {
    const p = { ticks: [], grids: 0, waits: 0 };
    p.socket = open(url, code, (msg) => {
      if (msg.type === "seat") {
        p.slot = msg.slot;
        p.socket.current.send('{"type":"ready"}');
      }
      if (msg.type === "room") p.room = msg;
      if (msg.type === "board") p.board = msg;
      if (msg.type === "grid") {
        p.grids++;
        p.ticks = [];
        p.socket.current.send('{"type":"loaded"}');
      }
    }, (frame) => p.ticks.push(Buffer.from(frame).toString("hex")), () => {}, (on) => { p.waits += on; },
    (reason) => lost.push([p.slot, reason]));
    t.after(() => p.socket.close());
    return p;
  }
  const until = async (ok, what) => {
    const end = performance.now() + 15000;
    while (!ok()) {
      assert.deepEqual(lost, [], "thrown out while waiting for " + what);
      assert.ok(performance.now() < end, "no " + what);
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
  };
  const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const a = player(null);
  await until(() => a.room, "room");
  const { code } = a.room;
  const b = player(code);
  await until(() => a.room.players.length === 2 && a.room.players.every((p) => p.ready), "second player");

  // They wait in the lobby for longer than one instance lives.
  await pause(life * 1.7);
  assert.deepEqual(lost, []);
  assert.ok(instances.get(code).started > 1, "still the first instance");
  const c = player(code);
  await until(() => [a, b, c].every((p) => p.room?.players.length === 3 && p.room.players.every((q) => q.ready && !q.away)), "third player");
  assert.deepEqual([a.slot, b.slot, c.slot, c.room.host], [0, 1, 2, 0]);
  assert.equal(a.waits + b.waits, 0, "nobody saw a lost connection");

  // Somebody loses his line in the middle of a race and comes back into it.
  a.socket.current.send('{"type":"start"}');
  await until(() => [a, b, c].every((p) => p.ticks.length > 60), "race");
  b.socket.current.terminate();
  const at = a.ticks.length;
  await until(() => a.ticks.length > at + 60 && b.ticks.length > at + 60, "the rest of the race");
  assert.equal(b.grids, 1);
  // After the countdown of 3 s this is past the life of the instance.
  await until(() => a.ticks.length > (life / 1000 - 1.5) * 60, "a long race");
  const n = Math.min(a.ticks.length, b.ticks.length, c.ticks.length);
  assert.deepEqual(b.ticks.slice(0, n), a.ticks.slice(0, n));
  assert.deepEqual(c.ticks.slice(0, n), a.ticks.slice(0, n));
  finish = true;
  await until(() => [a, b, c].every((p) => p.board?.end), "results");
  a.socket.current.send('{"type":"again"}');
  await until(() => [a, b, c].every((p) => p.room.phase === "lobby" && p.room.players.length === 3 && p.room.players.every((q) => q.ready && !q.away)), "lobby");
  assert.equal(a.room.code, code);

  // The instance of the next race dies with everything it knew.
  finish = false;
  a.socket.current.send('{"type":"start"}');
  await until(() => a.grids === 2 && a.ticks.length > 30, "second race");
  for (const [id, it] of instances) if (id !== code) it.dead = true;
  for (const ws of upstream.clients) ws.terminate();
  await until(() => [a, b, c].every((p) => p.room.phase === "lobby" && p.room.players.length === 3 && p.room.players.every((q) => !q.away)), "lobby after a crash");
  assert.deepEqual([a.slot, b.slot, c.slot, a.room.code], [0, 1, 2, code]);
  assert.deepEqual(lost, []);
});

test("a race that would outlive its instance is brought to an end with standings", { timeout: 30000 }, async (t) => {
  const { connect } = await platform(t, 60000, { renew: 30000, gap: 1000, closed: 50000, restart: 61000, last: 48000 });
  const url = (await connect("AAAAAA")).ws.url;
  const { openRaceSocket: open } = await browserTransport();
  const boards = [];
  let room;
  const enter = (code) => {
    const socket = open(url, code, (msg) => {
      if (msg.type === "seat") socket.current.send('{"type":"ready"}');
      if (msg.type === "grid") socket.current.send('{"type":"loaded"}');
      if (msg.type === "room") room = msg;
      if (msg.type === "board") boards.push(msg);
    }, () => {}, () => {}, () => {}, assert.fail);
    t.after(() => socket.close());
    return socket;
  };
  const wait = async (ok) => { while (!ok()) await new Promise((resolve) => setTimeout(resolve, 20)); };
  const host = enter(null);
  await wait(() => room);
  enter(room.code);
  await wait(() => room.players.length === 2 && room.players.every((p) => p.ready));
  host.current.send('{"type":"start"}');
  await wait(() => boards.length);
  assert.equal(boards[0].remaining, 45);
});

test("a page that is reloaded during a race gets its seat and the whole race back", { timeout: 30000 }, async (t) => {
  const connect = await setup(t);
  const host = await connect();
  const { code } = await host.next("room");
  host.send("ready");
  const expected = [];
  host.ws.on("message", (data, binary) => { if (binary) expected.push(data.toString("hex")); });
  const { openRaceSocket, savedRace } = await browserTransport();
  assert.equal(savedRace(), undefined);
  const page = (id, saved) => {
    const p = { ticks: [], got: [] };
    p.socket = openRaceSocket(host.ws.url, id, (msg) => {
      p.got.push(msg.type);
      if (msg.type === "seat") {
        p.slot = msg.slot;
        p.socket.current.send('{"type":"ready"}');
      }
      if (msg.type === "grid") p.socket.current.send('{"type":"loaded"}');
    }, (frame) => p.ticks.push(Buffer.from(frame).toString("hex")), () => {}, () => {}, assert.fail, false, saved);
    t.after(() => p.socket.close());
    return p;
  };
  const wait = async (ok) => { while (!ok()) await new Promise((resolve) => setTimeout(resolve, 10)); };
  const before = page(code);
  let room;
  do { room = await host.next("room"); } while (room.players.length < 2 || !room.players.every((p) => p.ready));
  host.send("start");
  await host.next("grid");
  host.send("loaded");
  await wait(() => before.ticks.length > 60);
  before.socket.close(true);
  await wait(() => expected.length > 120);
  const after = page(null, savedRace());
  await wait(() => after.ticks.length > 150);
  assert.equal(after.slot, 1);
  assert.deepEqual(after.got.slice(0, 3), ["seat", "room", "grid"]);
  const n = Math.min(after.ticks.length, expected.length);
  assert.deepEqual(after.ticks.slice(0, n), expected.slice(0, n));
  assert.equal(savedRace(), undefined, "a seat is only given back once");
});

test("live drivers have independent reaction and horn cooldowns per slot", async (t) => {
  const connect = await setup(t);
  const host = await connect();
  const { code } = await host.next("room");
  const guest = await connect(code);
  const blue = await connect(code);
  const players = [host, guest, blue];
  const heard = players.map(() => []);
  players.forEach(({ ws }, i) => ws.on("message", (data, binary) => {
    if (binary) return;
    const msg = JSON.parse(data);
    if (msg.type === "reaction") heard[i].push(msg);
  }));
  const say = (player, id) => player.ws.send(JSON.stringify({ type: "reaction", slot: 0, id, url: "ignored" }));
  say(guest, "minggir");
  say(guest, "klakson");
  for (const player of players) player.send("ready");
  while (!(await host.next("room")).players.every((p) => p.ready)) { /* wait for the full grid */ }
  host.send("start");
  await host.next("grid");
  for (const player of players) player.send("loaded");
  await blue.next("count");
  say(blue, "ngakak");
  say(blue, "klakson");
  while ((await blue.next("count")).n !== 0) { /* countdown */ }
  say(blue, "bakso"); // removed preset
  say(blue, ["minggir"]);
  say(blue, "gak-respect");
  say(blue, "nyocot");
  say(blue, "klakson");
  const flush = async (player) => {
    player.ws.send(JSON.stringify({ type: "ping", sent: 1 }));
    await player.next("pong");
  };
  await flush(blue);
  say(host, "pujian");
  say(host, "klakson");
  say(host, "klakson");
  say(host, "takutnye");
  // The third driver can even pick the same clip as the host.
  await flush(host);
  say(guest, "pujian");
  say(guest, "klakson");
  say(guest, "nyocot");
  say(guest, "klakson");
  await flush(guest);
  await Promise.all([host, blue].map(flush));
  for (const messages of heard) assert.deepEqual(messages, [
    { type: "reaction", slot: 2, id: "gak-respect" },
    { type: "reaction", slot: 2, id: "klakson" },
    { type: "reaction", slot: 0, id: "pujian" },
    { type: "reaction", slot: 0, id: "klakson" },
    { type: "reaction", slot: 1, id: "pujian" },
    { type: "reaction", slot: 1, id: "klakson" },
  ]);
});
