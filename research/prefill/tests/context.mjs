import assert from "node:assert/strict";
import { workload } from "../../../web/gpu/tests/workload.mjs";
import { checkPacking } from "./packing.mjs";
import { checkAttention } from "./attention.mjs";

export async function checkContext(page) {
  await checkAttention(page);
  await checkAttention(page, true);
  await checkPacking(page);
  const { prompt } = workload("128");
  // Native continuation through token 128. For this exact digit fixture,
  // each character is one token, including spaces, commas and final comma.
  const text = prompt + Array.from({ length: 29 }, (_,i) => 68 + 2*i).join(", ") + ",";
  assert.equal(text.length, 256);
  const request = (text, limit) => page.evaluate(async ({ text, limit }) => {
    let count;
    const ids = [];
    const result = await engine.generate(text, {
      maxNewTokens: limit, onPrefill:n => count=n, onToken:t => ids.push(t.id),
    });
    return {count, ids, text:result.text, stop:result.stop, gpu:result.gpu};
  }, {text,limit});
  const full = await request(" a".repeat(511),1);
  assert.equal(full.count,511);
  assert.equal(full.stop,"limit");
  assert.equal(full.ids.length,1);
  const invalid = await page.evaluate(() => engine.generate(" a".repeat(512),
    {maxNewTokens:1}).catch(e => e.code));
  assert.equal(invalid,"InvalidPrompt");
  for (const n of [128,129,130,132,143,144,145,159,160,161,255]) {
    const limit = Math.min(3,256-n);
    const r = await request(text.slice(0,n),limit);
    assert.equal(r.count,n);
    assert.equal(r.stop,"limit");
    assert.equal(r.text,text.slice(n,n+limit));
    assert.equal(r.gpu.gpuBytes,360846312);
    assert.equal(r.gpu.blocks,(n+limit-1)*196);
    assert.equal(r.gpu.submissions,Math.ceil((n-1)/16)+r.gpu.readbacks);
  }
  const again = await request(" a".repeat(511),1);
  assert.deepEqual(again.ids,full.ids);
  console.log("Prompt tails, invalid 512 + 1, 511 + 1 and independent restart passed");
}
