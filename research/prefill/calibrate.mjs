// Embedded verbatim in the opt-in lab worker. measure resolves to elapsed
// milliseconds for one submitted batch. Device failures must reach the caller.
export async function calibrate(measure) {
  const budgetMs = 400;
  const deadline = performance.now() + budgetMs;
  const samples = [];
  const fallback = reason => ({ threshold: null, reason, samples });
  let sharedFirst = false;

  async function pair(length, repeats) {
    const times = [];
    for (const shared of [sharedFirst, !sharedFirst]) {
      if (performance.now() >= deadline) return "budget";
      // Always drain an in-flight batch, even if it overruns the deadline.
      const ms = await measure(length, shared, repeats);
      if (performance.now() >= deadline) return "budget";
      if (!Number.isFinite(ms) || ms <= 0) return "invalid";
      if (ms > budgetMs) return "budget";
      times[Number(shared)] = ms;
    }
    sharedFirst = !sharedFirst;
    return times;
  }

  // Discard cold dispatches, then size both sides identically from a warm
  // pair. Aim for multi-ms batches on a clock that can tick in 0.1 ms steps.
  // Short submission windows hid the crossover on Xe-LPG. Spend more
  // on the two mandatory anchors, then shrink the exploratory batches.
  const size = (n, a, b) => {
    const target = samples.length < 2 ? 7.5 : 2.25;
    return Math.max(1, Math.min(512, Math.round(n * target / Math.max(a, b))));
  };
  const cold = await pair(481, 16);
  if (typeof cold === "string") return fallback(cold);
  const warm = await pair(481, 96);
  if (typeof warm === "string") return fallback(warm);
  let repeats = size(96, ...warm);

  // Four pairs per length, twice in each order. Compare within each pair
  // before taking medians to limit the effect of changes in clock speed.
  function median(values) {
    values.sort((a, b) => a - b);
    return (values[1] + values[2]) / 2;
  }
  async function probe(length) {
    const original = [], shared = [], deltas = [], gains = [];
    for (let i = 0; i < 4; i++) {
      const times = await pair(length, repeats);
      if (typeof times === "string") return times;
      const [a, b] = times;
      if (Math.min(a, b) < 0.1) return "invalid";
      original.push(a);
      shared.push(b);
      deltas.push(a - b);
      gains.push(100 * (a - b) / a);
    }
    const originalMs = median(original), sharedMs = median(shared);
    const gainPct = median(gains);
    const wins = gains.filter(g => g > 0).length;
    samples.push({length, repeats, originalMs, sharedMs, gainPct, wins});
    repeats = size(repeats, originalMs, sharedMs);

    // Demand direction agreement, a margin above timer quantization and
    // a paired effect at least twice its median absolute deviation.
    const mad = median(gains.map(g => Math.abs(g - gainPct)));
    if (Math.abs(median(deltas)) < 0.15 || Math.abs(gainPct) < Math.max(6, 2 * mad)) {
      return "inconclusive";
    }
    if (gainPct > 0 && wins >= 3) return "shared";
    if (gainPct < 0 && gains.filter(g => g < 0).length >= 3) return "original";
    return "inconclusive";
  }

  // The final stripe is partial. Check both ends, then extend the winning
  // suffix one stripe at a time. Never bridge a loss or an uncertain stripe.
  // At most 4 warm-up batches and 17 × 8 measured batches, each <= 512 calls.
  const start = await probe(481);
  if (start === "invalid" || start === "budget") return fallback(start);
  const end = await probe(511);
  if (end !== "shared") return fallback(end);
  if (start !== "shared") {
    // When only the end wins, split the partial stripe in half twice.
    // Keep multi-ms batches for these two probes, away from clock noise.
    const count = samples[1].repeats;
    repeats = count;
    const tail = await probe(505);
    if (tail !== "shared") return fallback(tail);
    repeats = count;
    const middle = await probe(497);
    if (middle === "invalid" || middle === "budget") return fallback(middle);
    return { threshold: middle === "shared" ? 497 : 505, reason: "shared", samples };
  }
  let threshold = 481;
  for (let length = 449; length >= 1; length -= 32) {
    const result = await probe(length);
    if (result === "invalid" || result === "budget") return fallback(result);
    if (result !== "shared") break;
    threshold = length;
  }
  return { threshold, reason: "shared", samples };
}
