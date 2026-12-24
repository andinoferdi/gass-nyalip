// Load the WebGL implementation only when the engine needs it.
import init, { start as go } from "./pkg/mesin.js";

let running: Promise<unknown> | null = null;

export function start(canvas: HTMLCanvasElement): Promise<unknown> {
  return (running ??= mulai(canvas));
}

async function mulai(canvas: HTMLCanvasElement): Promise<unknown> {
  if (new URLSearchParams(location.search).has("diagnosa")) (await import("./diagnosa")).pasang(canvas);
  return init({
    module_or_path: new URL("./pkg/mesin_bg.wasm", import.meta.url),
  }).then(
    () =>
      go(
        canvas,
        () =>
          new Worker(new URL("./worker.ts", import.meta.url), {
            type: "module",
          }),
        async (cv: HTMLCanvasElement, hemat: boolean) => (await import("./webgl")).createContext(cv, hemat),
        process.env.EDISI_ASET ?? "",
      ),
    (e: unknown) => {
      console.error(e);
      const galat = document.getElementById("galat");
      if (!galat) return;
      galat.textContent =
        "Mesin game gagal dimuat. Periksa koneksi lalu muat ulang halaman.";
      document.getElementById("muat")?.classList.add("rusak");
    },
  );
}
