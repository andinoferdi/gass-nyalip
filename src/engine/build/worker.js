// Builds the world or the car away from the page, so the loading line keeps moving.
import { raise, mirrors } from "./raise.js";
import { hero } from "./hero.js";
import { models } from "./model.js";
self.onmessage = async (e) => {
  const { job, sky, part } = e.data,
    say = (t) => self.postMessage({ say: t });
  try {
    if (job === "world") {
      const { WJ, WB, PJ, PB } = await raise(new Uint8Array(sky), say);
      self.postMessage({ WJ, WB, PJ, PB }, [WB, PB]);
    } else if (job === "mirrors") {
      const env = mirrors(new Uint8Array(sky));
      self.postMessage({ env }, [env.data.buffer]);
    } else if (job === "models") {
      const q = models(part, say);
      self.postMessage(q, [q.MB]);
    } else {
      const { H, HB } = hero(say);
      self.postMessage({ H, HB }, [HB]);
    }
  } catch (x) {
    self.postMessage({ bad: String(x?.stack || x) });
  }
};
