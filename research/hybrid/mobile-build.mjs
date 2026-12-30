import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync as read, writeFileSync, createReadStream} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {build} from "../../web/standalone/node_modules/esbuild/lib/main.js";
import {bridge} from "./adapter.mjs";
import {profiles,plan} from "./admission.mjs";

const {MODELS,REFERENCE,ENGINE,DATA}=process.env;
const dir=dirname(fileURLToPath(import.meta.url));
const file=process.argv[2];
assert.ok(file && MODELS && REFERENCE && ENGINE && DATA);
const readJson=f=>JSON.parse(read(f));
const digest=v=>createHash("sha256").update(v).digest('hex');
const ref=readJson(join(dir,'models.json'));
const moduleSource=bridge(read(ENGINE)).toString("utf8");
const pack={models:{},
  wasm:read(join(DATA,"ptq.wasm")).toString("base64"),
  answers:Object.fromEntries(readJson(join(DATA,'cases.json')).map(t=>[t.id,t.answer])),
  credits:[
   "TacosGPU · Importateur PTQ1_0 et banc de mesure",
   read(join(dir,"../../LICENSE"),"utf8"),
   "BitGPU core · fb2d6c00a9a6800a1d92722b87af03007c59ab10. Modified in memory to use the TacosGPU PTQ1_0 loader.",
   read(join(REFERENCE,"LICENSE"),"utf8"),
   "OpenAssistant/oasst1 validation · Selected and tokenized dialogues · Apache-2.0 · https://huggingface.co/datasets/OpenAssistant/oasst1/tree/fdf72ae0827c1cda404aff25b6603abec9e3399b",
   read(join(dir,"notices/OpenAssistant.txt"),"utf8"),
   "ARC-Challenge validation · Allen Institute for AI · adapted as tokenized questions under CC BY-SA 4.0 · https://huggingface.co/datasets/allenai/ai2_arc",
   "https://creativecommons.org/licenses/by-sa/4.0/ · https://www.apache.org/licenses/LICENSE-2.0",
   "Ternary Bonsai GGUF · PrismML · Apache-2.0. Model weights supplied locally by the user.",
   ...ref.map(r=>"https://huggingface.co/"+r.source+"/tree/"+r.revision)
  ].join("\n\n")};
const worker=await build({
  entryPoints:[join(dir,"mobile-worker.mjs")],bundle:true,format:"iife",write:false,
  target:"es2022",minify:true,plugins:[{name:"offline",setup(builder){
    builder.onResolve({filter:/^pinned-module$/},()=>({path:"ref",namespace:"local"}));
    builder.onLoad({filter:/.*/,namespace:"local"},()=>({contents:moduleSource,loader:"js"}));
    builder.onLoad({filter:/[/\\]runner\.mjs$/},args=>{
      const src=read(args.path,"utf8");
      const hook="await import(backend)";
      assert.equal(src.split(hook).length,2);
      const code=src.replace(hook,"pinned").replace('dataUrl:"weights.gguf"','dataUrl:"https://offline.invalid/weights.gguf"');
      return {contents:'import * as pinned from "pinned-module";\n'+code,loader:"js"};
    });
  }}]
});
pack.worker=worker.outputFiles[0].text;
for(const size of ["4","9","27"]){
  const item=ref.find(v=>v.filename.includes("-"+size+"B-"));
  const path=join(REFERENCE,"models",item.filename.toLowerCase().replace(".gguf","-gguf"));
  const manifest=readJson(join(path,"manifest.json"));
  assert.equal(manifest.data_file,item.filename);
  const aux=read(join(path,manifest.aux_file)).toString("base64");
  const spec=plan(size,manifest,item.bytes);
  const checks=[],hash=createHash("sha256");
  for await (const chunk of createReadStream(join(MODELS,item.filename),{highWaterMark:4*1024*1024})){
    checks.push(digest(chunk));hash.update(chunk);
  }
  assert.equal(hash.digest('hex'),item.sha256);
  const requests=readJson(join(DATA,size,'requests.json'));
  const file=join(DATA,size,"math-long.json");
  const demo=readJson(file).find(r=>r.id==="math-0");
  if(!demo||demo.input.length+384>512) throw Error("Missing extended control");
  requests.push({id:"long",family:"operations",input:demo.input,limit:384});
  pack.answers.long=pack.answers["math-0"];
  // Add workspace headroom beyond the profile, then a 768 MiB system margin.
  const minimum=Math.ceil(spec.fixedBytes/1048576)+(size==="27"?512:320)+768;
  pack.models[size]={ref:item,manifest,aux,checks,requests,minimum};
  console.log(size,checks.length,minimum);
}
const script=read(join(dir,"mobile.mjs"),"utf8").replace("__PAYLOAD__",()=>JSON.stringify(pack).replace(/</g,"\\u003c"));
const safety=createHash("sha256").update(script).digest("base64");
const html=read(join(dir,"mobile.html"),"utf8").replace("__HASH__",safety).replace("__SCRIPT__",()=>script);
writeFileSync(file,html);
console.log("HTML",Buffer.byteLength(html),digest(html));
