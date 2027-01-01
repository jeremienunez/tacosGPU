// Which graphics card serves the engine, or why none does.
import { BrowserCard } from "./card.mjs";

// Milliseconds before a second demand: a browser that has just started may find its card late, and
// says at first that it has none.
const AGAIN = 100;

// Why no card is asked for anything, by a code that the page knows.
export class CardFailure extends Error {}

// The card of this browser. One that the processor imitates is none: it would give the speed of
// the processor under the name of the card.
export async function find(gpu) {
  if (!WebAssembly.Suspending || !WebAssembly.promising) throw new CardFailure("NoJSPI");
  const ask = () => gpu.requestAdapter({ powerPreference: "high-performance" }).catch(() => null);
  const later = () => new Promise((done) => setTimeout(done, AGAIN)).then(ask);
  const adapter = gpu && (await ask() ?? await later());
  if (!adapter) throw new CardFailure("BackendUnavailable");
  if (adapter.info?.isFallbackAdapter ?? adapter.isFallbackAdapter) throw new CardFailure("SoftwareCard");
  return new BrowserCard(adapter, gpu.wgslLanguageFeatures);
}
