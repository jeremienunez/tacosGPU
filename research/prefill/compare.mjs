// Alternate the two factors inside one offline browser. All four models
// stay loaded so startup, upload and the disk cache are outside the clock.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { workload } from "../../web/gpu/tests/workload.mjs";

const { chromium } = createRequire(import.meta.url)("playwright");
const { VENDOR, CHROME_ARGS, CHROME, TACOSGPU_BONSAI_GGUF } = process.env;
assert.match(VENDOR ?? "", /^(intel|nvidia)$/);
assert.ok(TACOSGPU_BONSAI_GGUF);
const files = [
  "index.mjs", "worker.mjs", "webgpu.wasm", "scalar.wasm", "simd.wasm",
  "gpu/graph.mjs", "gpu/generation.mjs", "gpu/device.mjs", "gpu/tables.mjs",
  "gpu/state.wgsl", "gpu/products.wgsl",
];
const assets = new Map();
const mode = process.env.COMPARE_PHASE ?? "prefill";
assert.ok(["prefill","decode","sync"].includes(mode));
const size = mode === "sync" ? process.env.INPUT_TOKENS ?? "128" : "128";
assert.ok(["128","384"].includes(size));
const {prompt,digest,input} = workload(size);
const variants = {
  sync: { control:[16,1], scratch:[16,1,0,0,"scratch"], recycle:[16,1,0,0,"recycle"], shared:[16,1,0,1] },
  decode: { control:[16,1,0,0], fusion:[16,1,1,0], shared:[16,1,0,1], combined:[16,1,1,1] },
  prefill: { control:[1,0], panels:[16,0], stripes:[1,1], combined:[16,1] },
}[mode];
const names = Object.keys(variants);
for (const [name,[span,split,fuse=0,share=0,sync="original"]] of Object.entries(variants)) {
  const dir = "artifacts/" + mode + "-" + name;
  execFileSync(process.execPath, ["research/prefill/build.mjs",dir], {
    env: { ...process.env, SPAN:String(span), SPLIT:String(split),
      FUSE_PACK:String(fuse), SHARE_KV:String(share), ATTENTION_SYNC:sync },
  });
  for (const f of files) assets.set("/" + name + "/" + f,readFileSync(dir + "/" + f));
}
const server = createServer((req,res) => {
  if (req.url === "/") {
    res.setHeader("Content-Type","text/html");
    return res.end('<link rel="icon" href="data:,"><input type="file">');
  }
  if (!assets.has(req.url)) {
    res.writeHead(404);
    return res.end();
  }
  res.setHeader("Content-Type",req.url.endsWith(".mjs") ? "text/javascript" :
    req.url.endsWith(".wasm") ? "application/wasm" : "text/plain");
  res.end(assets.get(req.url));
});
await new Promise(resolve => server.listen(0,"127.0.0.1",resolve));
let browser;
try {
  browser = await chromium.launch({
    executablePath:CHROME, headless:false, args:JSON.parse(CHROME_ARGS || "[]"),
  });
  const page = await browser.newPage();
  let requests = 0;
  page.on("request",() => requests++);
  await page.goto("http://127.0.0.1:" + server.address().port);
  await page.setInputFiles("input",TACOSGPU_BONSAI_GGUF);
  const loaded = await page.evaluate(async names => {
    window.models = {};
    const file = document.querySelector("input").files[0];
    for (const name of names) {
      const {loadBonsai} = await import("./" + name + "/index.mjs");
      models[name] = await loadBonsai(file,{backend:"webgpu",precision:"int8",gpuBudgetBytes:360846312});
    }
    return Object.values(models).map(model => model.backend);
  },names);
  assert.deepEqual(loaded, names.map(() => "webgpu"));
  assert.equal(page.workers().length,4);
  for (const worker of page.workers()) {
    const device = await worker.evaluate(async () => {
      const a = await navigator.gpu.requestAdapter({powerPreference:"high-performance"});
      return [a.info.vendor,a.info.isFallbackAdapter];
    });
    assert.deepEqual(device,[VENDOR,false]);
  }
  const offline = requests;
  await page.context().setOffline(true);
  const rows = [];
  for (let i=0;i<9;i++) {
    for (let j=0;j<4;j++) {
      const name = names[(i+j)%4];
      const data = await page.evaluate(async ({name,prompt}) => {
        let n;
        const ids=[], times=[];
        const start = performance.now();
        const result = await models[name].generate(prompt, {
          maxNewTokens:128, onPrefill:count => n=count,
          onToken:token => { times.push(performance.now()-start); ids.push(token.id); },
        });
        return {total:performance.now()-start,n,ids,times,gpu:result.gpu,stop:result.stop};
      },{name,prompt});
      assert.equal(data.n,input.length);
      assert.equal(data.stop,"limit");
      assert.equal(data.ids.length,128);
      assert.equal(createHash("sha256").update(data.ids.join(" ")).digest("hex"),digest);
      assert.equal(data.gpu.gpuBytes,360846312);
      assert.equal(data.gpu.readbacks,17);
      assert.equal(data.gpu.precision,"int8");
      if (mode === "sync") assert.equal(data.gpu.dispatches,338*Math.ceil((data.n-1)/16)+370*128);
      if (mode === "decode") assert.equal(data.gpu.dispatches,50064 - variants[name][2]*3584);
      assert.equal(requests,offline);
      const ttft = data.times[0];
      const rate = 127000 / (data.times.at(-1)-ttft);
      assert.ok(Number.isFinite(rate) && rate>0 && ttft>0);
      const row = {
        vendor:VENDOR, chrome:browser.version(), name, round:i+1, order:j+1,
        ...(mode === "sync" && {input_tokens:data.n, output_sha:digest}),
        phase:i===0?"first":i<=3?"warmup":"measured", ttft_ms:ttft,
        decode_tps:rate, elapsed_ms:data.total, dispatches:data.gpu.dispatches,
      };
      rows.push(row);
      console.log(name,i+1,ttft.toFixed(1),rate.toFixed(2),data.total.toFixed(1));
    }
  }
  await page.evaluate(() => Object.values(models).forEach(model => model.dispose()));
  const suffix = mode === "sync" ? "-" + size : "";
  writeFileSync("artifacts/" + mode + "-" + VENDOR + suffix + ".json", JSON.stringify(rows,null,2) + "\n");
} finally {
  await browser?.close();
  server.close();
}
