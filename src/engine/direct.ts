// Unordered control hints. A WebSocket always carries the official
// inputs, race clock and results, even on a fast direct connection.
export type Signal = { type: "signal"; from: string; kind: "sdp" | "ice"; value: string };
type Peer = { peer?: string; slot: number };
type Link = ReturnType<typeof link>;

function link(
  offerer: boolean,
  send: (kind: Signal["kind"], value: string) => void,
  onInput: (packet: Uint8Array) => void,
  serverPing: () => number,
) {
  const pc = new RTCPeerConnection({ iceServers: [{ urls: "stun:stun.cloudflare.com:3478" }] });
  const channel = pc.createDataChannel("controls", {
    negotiated: true, id: 0, ordered: false, maxRetransmits: 0,
  });
  channel.binaryType = "arraybuffer";
  let closed = false;
  let pingAt = 0;
  let pingId = 0;
  let replyAt = 0;
  let rtt: number | null = null;
  let theirs = 0;
  let seed = 0;
  let lastSequence = -1;
  const earlyIce: RTCIceCandidateInit[] = [];

  function close() {
    if (closed) return;
    closed = true;
    channel.close();
    pc.close();
  }

  function transmit(packet: Uint8Array<ArrayBuffer>) {
    if (closed || channel.readyState !== "open" || channel.bufferedAmount > 64) return;
    try {
      channel.send(packet);
    } catch {
      close();
    }
  }

  function probe() {
    if (channel.readyState !== "open") return;
    pingAt = performance.now();
    pingId = (pingId + 1) & 255;
    transmit(Uint8Array.of(0, pingId));
  }

  channel.onopen = probe;
  channel.onclose = close;
  channel.onerror = close;
  pc.onconnectionstatechange = () => {
    if (pc.connectionState === "failed") close();
  };
  channel.onmessage = ({ data }) => {
    if (closed || !(data instanceof ArrayBuffer)) return;
    const now = performance.now();
    if (data.byteLength === 2 || data.byteLength === 4) {
      const [kind, id, high = 0, low = 0] = new Uint8Array(data);
      if (kind === 0) {
        // Tell the other side how far we are from the room.
        const server = Math.min(65535, Math.round(serverPing()));
        transmit(Uint8Array.of(1, id, server >> 8, server & 255));
      }
      if (kind === 1 && id === pingId && pingAt > replyAt) {
        replyAt = now;
        rtt = now - pingAt;
        theirs = high * 256 + low;
      }
      return;
    }
    if (!seed || data.byteLength !== 12) return;
    const view = new DataView(data);
    if (view.getUint32(0) !== seed) return;
    const sequence = view.getUint32(4);
    if (sequence <= lastSequence) return;
    lastSequence = sequence;
    onInput(new Uint8Array(data, 8, 4));
  };

  pc.onicecandidate = ({ candidate }) => {
    if (!closed && candidate?.candidate) send("ice", candidate.candidate);
  };
  async function describe() {
    const description = offerer ? await pc.createOffer() : await pc.createAnswer();
    await pc.setLocalDescription(description);
    if (!closed && pc.localDescription) send("sdp", pc.localDescription.sdp);
  }
  async function receive({ kind, value }: Signal) {
    if (closed) return;
    if (kind === "ice") {
      const candidate = { candidate: value, sdpMLineIndex: 0 };
      if (pc.remoteDescription) await pc.addIceCandidate(candidate);
      else if (earlyIce.length < 32) earlyIce.push(candidate);
      return;
    }
    // Negotiate only a single data channel. No audio or video tracks.
    if (pc.remoteDescription || !/^m=application /m.test(value) || value.match(/^m=/gm)?.length !== 1) return;
    await pc.setRemoteDescription({ type: offerer ? "answer" : "offer", sdp: value });
    if (!offerer) await describe();
    for (const candidate of earlyIce.splice(0)) await pc.addIceCandidate(candidate);
  }
  let negotiation = offerer ? describe().catch(close) : Promise.resolve();
  return {
    close, transmit, probe,
    signal(message: Signal) {
      negotiation = negotiation.then(() => receive(message)).catch(close);
    },
    race(id: number) {
      seed = id;
      lastSequence = -1;
    },
    get theirs() { return theirs; },
    ping() {
      return !closed && channel.readyState === "open" && performance.now() - replyAt < 2500 ? rtt : null;
    },
  };
}

export function directControls(
  signal: (to: string, kind: Signal["kind"], value: string) => void,
  apply: (slot: number, input: Uint8Array) => void,
  serverPing: () => number,
) {
  const links = new Map<string, Link>();
  let opponents = 0;
  let seed = 0;
  let sequence = 0;
  let refreshAt = 0;
  let last: Uint8Array | undefined;

  // Through the room an input needs half of their round trip and half of ours.
  function faster(peer: Link) {
    const ms = peer.ping();
    const server = serverPing();
    return ms !== null && (server === 0 || ms < server + peer.theirs);
  }

  function fastPing(peer: Link) {
    const ms = peer.ping();
    const server = serverPing();
    return ms !== null && (server === 0 || ms < server) ? ms : null;
  }

  return {
    roster(slot: number, players: Peer[]) {
      opponents = players.length - 1;
      for (const [id, peer] of links) {
        if (players.some((player) => player.peer === id)) continue;
        peer.close();
        links.delete(id);
      }
      if (!players.some((p) => p.slot === slot && p.peer)) return;
      for (const player of players) {
        const id = player.peer;
        if (!id || player.slot === slot || links.has(id)) continue;
        try {
          const peer = link(slot < player.slot, (kind, value) => signal(id, kind, value), (input) => {
            if (faster(peer)) apply(player.slot, input);
          }, serverPing);
          peer.race(seed);
          links.set(id, peer);
        } catch {
          // A browser policy may disable WebRTC. The room still works.
        }
      }
    },
    receive(message: Signal) {
      links.get(message.from)?.signal(message);
    },
    race(id: number) {
      seed = id;
      last = undefined;
      sequence = 0;
      for (const peer of links.values()) peer.race(id);
    },
    controls(input: Uint8Array) {
      if (!seed || !links.size) return;
      const now = performance.now();
      const previous = last;
      // Repeat a change on the next poll in case the first datagram was
      // lost. Held controls only need periodic refreshes after that.
      const changed = !previous || input.some((v, i) => v !== previous[i]);
      if (!changed && now < refreshAt) return;
      const packet = new Uint8Array(12);
      const view = new DataView(packet.buffer);
      view.setUint32(0, seed);
      view.setUint32(4, ++sequence);
      packet.set(input, 8);
      for (const peer of links.values()) peer.transmit(packet);
      refreshAt = now + (changed ? 8 : 50);
      last = input;
    },
    probe() {
      for (const peer of links.values()) peer.probe();
    },
    ping() {
      // A missing or slower link uses the room, so report the room ping
      // unless all opponents are reached over faster direct links.
      if (!links.size || links.size !== opponents) return null;
      let slowest = 0;
      for (const peer of links.values()) {
        const ms = fastPing(peer);
        if (ms === null) return null;
        slowest = Math.max(slowest, ms);
      }
      return slowest;
    },
    close() {
      for (const peer of links.values()) peer.close();
      links.clear();
    },
  };
}
