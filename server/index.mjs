import { createServer } from "node:http";
import { parseArgs } from "node:util";
import { attachRooms } from "./rooms.mjs";

const { values } = parseArgs({
  options: {
    dev: { type: "boolean" },
    rooms: { type: "boolean" },
    port: { type: "string", short: "p", default: process.env.PORT || "3000" },
    hostname: { type: "string", short: "H", default: "0.0.0.0" },
  },
});
const port = Number(values.port);
const { hostname, dev = false } = values;
const server = createServer();
if (values.rooms) {
  server.on("request", (_, res) => res.end("Gass Nyalip"));
} else {
  process.env.NODE_ENV = dev ? "development" : "production";
  const { default: next } = await import("next");
  const app = next({ dev, hostname, port });
  await app.prepare();
  server.on("request", app.getRequestHandler());
}
attachRooms(server);
server.listen(port, hostname, () => console.log(`Gass Nyalip ready on ${hostname}:${port}`));
