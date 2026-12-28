import { upgradeWebSocket } from "@vercel/functions";
import { maxPayload } from "../../../../server/rooms.mjs";
import { relayPlayer } from "../../../../server/relay.mjs";

export function GET(request: Request) {
  if (request.headers.get("upgrade")?.toLowerCase() !== "websocket" && !request.headers.has("sec-websocket-key")) {
    return new Response("WebSocket required", { status: 426, headers: { Upgrade: "websocket" } });
  }
  return upgradeWebSocket(relayPlayer, { maxPayload });
}
