// Loopback transport test. Two iframes use real WebRTC and a room server.
// Delay both paths and lose the first packet of every fourth steering change.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import ts from "typescript";
import { WebSocket, WebSocketServer } from "ws";
import { createRoomHandler } from "../server/rooms.mjs";

async function measure(fallbackOnly) {
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  async function until(condition, label) {
    const start = performance.now();
    while (!condition()) {
      if (performance.now() - start > 12000) {
        throw Error("Timed out waiting for " + label + " (" + peers.map(p => p.connectionState).join(", ") + ")");
      }
      await wait(10);
    }
  }
  const peers = [];
  async function player(code) {
    const frame = document.createElement("iframe");
    frame.src = "/client";
    document.body.append(frame);
    const w = frame.contentWindow;
    await until(() => w.connect, "client module");
    // Local ICE only. No contact with a STUN server during tests.
    w.RTCPeerConnection = class extends w.RTCPeerConnection {
      constructor() {
        super({ iceServers: [] });
        peers.push(this);
      }
      createDataChannel(...args) {
        const channel = super.createDataChannel(...args);
        const send = channel.send.bind(channel);
        const drop = new Set([4, 8, 12]);
        channel.send = (data) => {
          if (data.length === 12 && drop.delete(data[8])) return;
          setTimeout(() => {
            if (channel.readyState === "open") send(data);
          }, 12);
        };
        return channel;
      }
    };
    const p = { input: 128, direct: new Map(), official: new Map(), pings: [] };
    w.RIDE = {
      wake() {}, grid() {}, predictStart() {}, exitRoom() {},
      controls: () => w.Uint8Array.of(p.input, 0, 0, 0),
      peerControls(slot, data) {
        if (slot === 0 && !p.direct.has(data[0])) p.direct.set(data[0], performance.now());
      },
      drive(data) {
        if (!p.official.has(data[1])) p.official.set(data[1], performance.now());
      },
    };
    p.change = (value) => {
      p.input = value;
      w.dispatchEvent(new w.KeyboardEvent("keydown"));
    };
    p.connection = w.connect(code, (msg) => {
      if (msg.type === "room") p.room = msg;
      if (msg.type === "latency") p.server = msg.ms;
      if (msg.type === "direct") p.pings = msg.pings;
    }, true);
    return p;
  }

  const host = await player(null);
  await until(() => host.room, "room");
  const guest = await player(host.room.code);
  await until(() => host.room.players.length === 2 && host.room.players.every((p) => p.ready), "ready");
  host.connection.send("start");
  await until(() => guest.official.size && guest.server, "race");
  if (!fallbackOnly) await until(() => guest.pings.length, "direct link");
  const samples = [];
  for (let i = 1; !fallbackOnly && i <= 12; i++) {
    const start = performance.now();
    host.change(i);
    await until(() => guest.official.has(i) && guest.direct.has(i), "input " + i);
    samples.push([guest.direct.get(i) - start, guest.official.get(i) - start]);
  }
  const p2p = guest.pings[0];
  for (const peer of peers) peer.close();
  await until(() => !guest.pings.length, "WebSocket fallback");
  host.change(42);
  await until(() => guest.official.has(42), "fallback input");
  guest.connection.close();
  host.connection.close();
  return { samples, p2p, server: guest.server, fallback: !guest.direct.has(42), links: peers.length };
}

const fallbackOnly = process.argv.includes("--fallback");
const modules = new Map(["room", "direct", "race-socket"].map((name) => [
  "/" + name,
  ts.transpileModule(readFileSync("src/engine/" + name + ".ts", "utf8"), {
    compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.ES2020 },
  }).outputText,
]));
const result = Promise.withResolvers();
const server = createServer((req, res) => {
  res.setHeader("Content-Type", "text/html");
  if (modules.has(req.url)) {
    res.setHeader("Content-Type", "text/javascript");
    return res.end(modules.get(req.url));
  }
  if (req.url === "/client") return res.end(`<button id="gas"></button><div id="muat"></div>
    <script type="module">import {connect} from "/room"; window.process = {env:{}}; window.connect = connect;</script>`);
  if (req.url === "/") return res.end(`<body><script>
    const done = data => fetch("/done", {method:"POST", body:JSON.stringify(data)});
    (${measure})(${fallbackOnly}).then(done, error => done({error:String(error)}));
  </script>`);
  if (req.url === "/done") {
    let body = "";
    req.on("data", (chunk) => { body += chunk; });
    req.on("end", () => result.resolve(JSON.parse(body)));
  }
  res.end();
});
const owner = new WebSocketServer({ host: "127.0.0.1", port: 0 });
const accept = createRoomHandler({ graceMs: 0 });
owner.on("connection", (ws) => accept(ws));
await once(owner, "listening");
const gateway = new WebSocketServer({ server, path: "/race" });
gateway.on("connection", (client) => {
  const upstream = new WebSocket(`ws://127.0.0.1:${owner.address().port}`);
  for (const [src, dest] of [[client, upstream], [upstream, client]]) {
    src.on("message", (data, binary) => setTimeout(() => {
      if (dest.readyState === WebSocket.OPEN) dest.send(data, { binary });
    }, 125));
    src.on("close", () => dest.close());
  }
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
const profile = mkdtempSync(join(tmpdir(), "gass-rtc-"));
const browser = spawn(process.env.CHROME || "chromium", [
  "--headless=new", "--disable-background-networking", "--no-first-run",
  "--user-data-dir=" + profile, ...(process.env.BENDERA?.split(" ") ?? []),
  `http://127.0.0.1:${server.address().port}/`,
], { stdio: "ignore" });
browser.on("error", result.reject);
browser.on("exit", () => result.reject(Error("Browser exited before results")));
const timeout = setTimeout(() => result.reject(Error("Browser timed out")), 30000);
try {
  const report = await result.promise;
  assert.ifError(report.error);
  console.log("Loopback, one-way delay 125 ms on WebSocket and 12 ms on WebRTC", report);
  assert.equal(report.links, 2);
  assert.ok(report.server >= 245);
  if (!fallbackOnly) assert.ok(report.p2p < report.server);
  assert.ok(report.samples.every(([direct, room]) => direct < room));
  assert.ok(report.fallback);
} finally {
  clearTimeout(timeout);
  if (browser.kill()) await once(browser, "exit");
  rmSync(profile, { recursive: true, force: true, maxRetries: 3 });
  for (const sockets of [gateway, owner]) {
    for (const ws of sockets.clients) ws.terminate();
    sockets.close();
  }
  server.close();
}
