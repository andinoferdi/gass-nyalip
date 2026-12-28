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
  return async (code) => {
    const ws = new WebSocket(`ws://127.0.0.1:${server.address().port}/race`);
    const queue = [];
    const send = (type) => ws.send(JSON.stringify({ type, code }));
    const next = async (type) => {
      while (true) {
        if (!queue.length) {
          const signal = AbortSignal.timeout(12000);
          await once(ws, "message", { signal });
        }
        const msg = queue.shift();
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
  assert.deepEqual(await guest.next(), { type: "pong", sent: 123.5 });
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
