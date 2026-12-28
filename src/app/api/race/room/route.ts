import { unstable_getAffinityId, upgradeWebSocket } from "@vercel/functions";
import { createRoomHandler, maxPayload } from "../../../../../server/rooms.mjs";

let accept: ReturnType<typeof createRoomHandler> | undefined;

export function GET(request: Request) {
  if (request.headers.get("upgrade")?.toLowerCase() !== "websocket" && !request.headers.has("sec-websocket-key")) {
    return new Response("WebSocket required", { status: 426, headers: { Upgrade: "websocket" } });
  }
  const code = /^race:([A-Z2-9]{6})$/.exec(unstable_getAffinityId() ?? "")?.[1];
  if (!code) return new Response("Room affinity required", { status: 403 });
  const handler = accept ??= createRoomHandler();
  return upgradeWebSocket((ws) => handler(ws, code), { maxPayload });
}
