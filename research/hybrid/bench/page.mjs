// The browser side of the bench. It does what the bench orders, one pass at a time, and
// reports the time of each token. Every value comes with the order: nothing is decided here.
//
// An adapter is the module of one engine: prepare(job) -> {version, context}, then
// generate(job, onToken) -> {inputTokens, reused, answer}, and close().

const HEX = 16, PAIR = 2, DIGEST = "SHA-256";

async function fingerprint(text) {
  const bytes = await crypto.subtle.digest(DIGEST, new TextEncoder().encode(text));
  return Array.from(new Uint8Array(bytes), byte => byte.toString(HEX).padStart(PAIR, "0")).join("");
}

export async function onePass(adapter, job, now) {
  const times = [];
  const start = now();
  const made = await adapter.generate(job, () => times.push(now() - start));
  const answer = String(made.answer ?? "");
  return {token_ms: times, input_tokens: made.inputTokens, output_tokens: times.length,
    reused: made.reused ?? [], wall_ms: now() - start,
    answer_sha256: await fingerprint(answer), answer_length: answer.length};
}

export async function drive(adapter, link, now, show = () => {}) {
  let job = null, ready = null;
  for (;;) {
    const order = await link.next();
    try {
      if (order.do === "prepare") {
        job = order.job;
        ready = await adapter.prepare(job);
        await link.send({event: "ready", version: ready.version, context: ready.context});
      } else if (order.do === "pass") {
        show("pass " + order.pass);
        const result = await onePass(adapter, job, now);
        await link.send({event: "result", pass: order.pass, context: ready.context, ...result});
      } else {
        await adapter.close?.();
        await link.send({event: "closed"});
        show("closed");
        return;
      }
    } catch (error) {
      await link.send({event: "failed", pass: order.pass ?? null, reason: String(error?.message ?? error)});
    }
  }
}
