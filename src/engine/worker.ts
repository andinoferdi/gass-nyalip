// Builds the world or the car away from the page, so the loading line keeps moving. The compiled engine comes along with the job (engine/src/pekerja.rs).
import init, { kerja } from "./pkg/mesin.js";

self.onmessage = async (e: MessageEvent) => {
  const { module, job, sky, part } = e.data;
  try {
    await init({ module_or_path: module });
    kerja(job, sky, part);
  } catch (x) {
    self.postMessage({ bad: String((x as Error)?.stack || x) });
  }
};
