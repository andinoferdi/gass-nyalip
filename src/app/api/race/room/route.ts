import { unstable_getAffinityId, upgradeWebSocket } from "@vercel/functions";
import { createRoomHandler, maxPayload, roomId } from "../../../../../server/rooms.mjs";

let accept: ReturnType<typeof createRoomHandler> | undefined;

export function GET(request: Request) {
  if (request.headers.get("upgrade")?.toLowerCase() !== "websocket" && !request.headers.has("sec-websocket-key")) {
    return new Response("WebSocket required", { status: 426, headers: { Upgrade: "websocket" } });
  }
  const affinity = unstable_getAffinityId() ?? "";
  const code = affinity.slice(5);
  if (!affinity.startsWith("race:") || !roomId.test(code)) return new Response("Room affinity required", { status: 403 });
  const handler = accept ??= createRoomHandler({ lease: true });
  return upgradeWebSocket((ws) => handler(ws, code), { maxPayload });
}
