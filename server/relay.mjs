import { AsyncLocalStorage } from "node:async_hooks";
import { unstable_getAffinityHeaders } from "@vercel/functions";
import { WebSocket } from "ws";
import { maxBuffered, missingRoom, newRoomCode, roomId, watchSocket } from "./rooms.mjs";

async function connectRoom(code) {
  // Only send the project's OIDC credentials to a deployment chosen by Vercel.
  // The production alias also works with Standard Deployment Protection.
  const host = process.env.VERCEL_ENV === "production"
    ? process.env.VERCEL_PROJECT_PRODUCTION_URL || process.env.VERCEL_URL
    : process.env.VERCEL_URL;
  if (!host) throw new Error("Vercel deployment URL unavailable");
  const headers = await unstable_getAffinityHeaders({ affinityId: "race:" + code, oidc: true });
  if (process.env.VERCEL_AUTOMATION_BYPASS_SECRET) {
    headers["x-vercel-protection-bypass"] = process.env.VERCEL_AUTOMATION_BYPASS_SECRET;
  }
  return new WebSocket(`wss://${host}/api/race/room`, {
    headers,
    followRedirects: false,
    handshakeTimeout: 10000,
    perMessageDeflate: false,
    maxPayload: 64 * 1024,
  });
}

function forward(destination, data, binary) {
  if (destination.readyState !== WebSocket.OPEN) return;
  if (destination.bufferedAmount > maxBuffered) return destination.terminate();
  destination.send(data, { binary });
}

// The browser sends the room code in its first message, after the public
// upgrade. Keep the function request context for the authenticated second hop.
export function relayPlayer(client, dial = connectRoom) {
  let room;
  watchSocket(client, () => room?.readyState === WebSocket.OPEN);
  client.on("close", () => room?.close());
  client.once("message", AsyncLocalStorage.bind(async (data, binary) => {
    if (binary) return client.close(1008);
    let message;
    try {
      message = JSON.parse(data);
    } catch {
      return client.close(1007);
    }
    const type = message?.type;
    if (!["create", "join", "resume"].includes(type)) return client.close(1008);
    const requested = typeof message.code === "string" ? message.code.trim().toUpperCase() : "";
    const code = type === "create" ? newRoomCode() : requested;
    if (!roomId.test(code)) {
      client.send(JSON.stringify({ type: "error", reason: missingRoom }));
      return client.close();
    }

    try {
      room = await dial(code);
    } catch {
      console.error("Could not prepare the authenticated room connection. Check Vercel system variables and OIDC.");
      return client.close(1011, "Room routing unavailable");
    }
    room.on("error", (error) => {
      if (client.readyState === WebSocket.OPEN) console.error("Room WebSocket failed:", error.message);
      room.terminate();
    });
    room.on("close", () => client.close());
    if (client.readyState !== WebSocket.OPEN) return room.terminate();
    room.on("open", () => {
      room.send(JSON.stringify({ ...message, code }));
      client.on("message", (data, binary) => forward(room, data, binary));
    });
    room.on("message", (data, binary) => forward(client, data, binary));
  }));
}
