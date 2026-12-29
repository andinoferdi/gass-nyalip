import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { runInNewContext } from "node:vm";
import ts from "typescript";

test("direct input requires a fresh faster link, current race and increasing sequence", () => {
  const source = readFileSync(new URL("../src/engine/direct.ts", import.meta.url), "utf8");
  const js = ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.CommonJS } });
  let now = 100;
  let channel;
  const packets = [];
  class RTCPeerConnection {
    createDataChannel() {
      channel = {
        readyState: "open", bufferedAmount: 0,
        send: (packet) => packets.push(packet),
        close() { this.readyState = "closed"; },
      };
      return channel;
    }
    close() {}
  }
  const exports = {};
  runInNewContext(js.outputText, { exports, RTCPeerConnection, ArrayBuffer, Uint8Array, performance: { now: () => now } });
  const applied = [];
  const direct = exports.directControls(assert.fail, (slot, input) => applied.push([slot, ...input]), () => 100);
  const remote = { slot: 0, peer: "remote" };
  const local = { slot: 1, peer: "local" };
  direct.roster(1, [remote, { slot: 1 }]);
  direct.roster(1, [{ slot: 0 }, local]);
  assert.equal(channel, undefined);
  direct.roster(1, [remote, local]);
  const deliver = (packet) => channel.onmessage({ data: packet.buffer });
  function probe(ms) {
    direct.probe();
    const ping = packets.pop();
    now += ms;
    deliver(Uint8Array.of(1, ping[1]));
  }
  direct.race(8);
  probe(150);
  assert.equal(direct.ping(), null);
  direct.controls(Uint8Array.of(128, 0, 0, 0));
  deliver(packets.pop());
  assert.equal(applied.length, 0);
  now += 1000;
  probe(20);
  assert.equal(direct.ping(), 20);
  direct.controls(Uint8Array.of(129, 0, 0, 0));
  const older = packets.pop();
  direct.controls(Uint8Array.of(130, 0, 0, 0));
  const latest = packets.pop();
  deliver(latest);
  deliver(older);
  deliver(latest);
  direct.race(9);
  deliver(latest);
  now += 3000;
  assert.equal(direct.ping(), null);
  direct.controls(Uint8Array.of(131, 0, 0, 0));
  deliver(packets.pop());
  assert.deepEqual(applied, [[0, 130, 0, 0, 0]]);
  direct.roster(1, [local]);
  assert.equal(channel.readyState, "closed");

  // A three-player room shows the slower direct link, or the server
  // reading if either opponent is using the fallback.
  const host = { slot: 2, peer: "third" };
  direct.roster(2, [remote, { slot: 1 }, host]);
  probe(30);
  assert.equal(direct.ping(), null);
  direct.roster(2, [remote, local, host]);
  probe(12);
  assert.equal(direct.ping(), 30);
  direct.roster(2, [local, host]);
  assert.equal(direct.ping(), 12);
  direct.close();
});
