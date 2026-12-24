// Builds the world or the car away from the page, so the loading line keeps moving. The compiled engine comes along with the job (engine/src/pekerja.rs).
// What has been built once is kept on the device and only read the next time.
import init, { kerja } from "./pkg/mesin.js";
import { ambil, simpan } from "./simpanan";

self.onmessage = async (e: MessageEvent) => {
  const { module, job, sky, part } = e.data;
  const name = `${job}-${part}`;
  try {
    const kept = await ambil(name);
    if (kept) {
      const hasil = kept.map((b) => [b]);
      self.postMessage({ hasil, took: 0 }, { transfer: kept.map((b) => b.buffer) });
      return;
    }
    await init({ module_or_path: module });
    const keep = await simpan(name);
    kerja(job, sky, part, keep);
  } catch (x) {
    self.postMessage({ bad: String((x as Error)?.stack || x) });
  }
};
