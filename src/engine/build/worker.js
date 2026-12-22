// Builds the world or the car away from the page, so the loading line keeps moving.
import { raise } from "./raise.js";
import { hero } from "./hero.js";
self.onmessage = async (e) => {
  const { job, sky } = e.data,
    say = (t) => self.postMessage({ say: t });
  try {
    if (job === "world") {
      const { WJ, WB, PJ, PB } = await raise(new Uint8Array(sky), say);
      self.postMessage({ WJ, WB, PJ, PB }, [WB, PB]);
    } else {
      const { H, HB } = hero(say);
      self.postMessage({ H, HB }, [HB]);
    }
  } catch (x) {
    self.postMessage({ bad: String(x?.stack || x) });
  }
};
