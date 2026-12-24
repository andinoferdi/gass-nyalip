import { createHash } from "node:crypto";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { NextConfig } from "next";

const dev = process.env.NODE_ENV !== "production";
/** One number for what lies in public/drive, and one for that together with the engine. While developing both may change at any time, so nothing is kept. */
function edisi() {
  if (dev) return { EDISI_ASET: "", EDISI_DUNIA: "" };
  const dir = join(process.cwd(), "public/drive");
  const aset = createHash("sha256");
  for (const f of readdirSync(dir).sort()) aset.update(f + "\0").update(readFileSync(join(dir, f)));
  const EDISI_ASET = aset.digest("hex").slice(0, 12);
  const mesin = createHash("sha256").update(readFileSync(join(process.cwd(), "src/engine/pkg/mesin_bg.wasm")));
  return { EDISI_ASET, EDISI_DUNIA: `${EDISI_ASET}-${mesin.digest("hex").slice(0, 12)}` };
}

const nextConfig: NextConfig = {
  devIndicators: false,
  cacheComponents: true,
  partialPrefetching: true,
  env: edisi(),
  async headers() {
    return [
      {
        // the address changes with the files, see EDISI_ASET
        source: "/drive/:file",
        has: [{ type: "query", key: "v" }],
        headers: [{ key: "Cache-Control", value: "public, max-age=31536000, immutable" }],
      },
      {
        // shapes shrink by half when compressed, but servers only do that for types they know
        source: "/drive/:file(.*\\.bin)",
        headers: [{ key: "Content-Type", value: "text/plain; charset=x-user-defined" }],
      },
    ];
  },
};

export default nextConfig;
