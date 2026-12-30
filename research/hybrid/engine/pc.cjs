const {readFileSync:read,writeFileSync:save}=require('node:fs');
const {join,resolve}=require('node:path');
const {Q,H,L,E}=process.env;
const dir=process.env.PROBE||join(Q,'probe');
const key=process.argv[2]||"4";
const load=f=>JSON.parse(read(f));
(async()=>{
 const {inspect}=await import(join(dir,'directory.mjs'));
 const {withGpu}=await import(resolve("research/prefill/profile/browser.mjs"));
 const ref=load(join(H,'models.json')).find(m=>m.filename.includes('-'+key+'B-'));
 const gg=join(L,'models',ref.filename);
 const c=await inspect(gg,ref,key);
 const assets=new Map;
 for(const n of ["kernel","projection","linear","attention","weights","graph","runtime"])assets.set('/'+n+'.mjs',read(join(dir,n+'.mjs')));
 assets.set('/loader.mjs',read(join(H,'loader.mjs')));
 assets.set('/ptq.wasm',read(join(E,'ptq.wasm')));
 const requests=load(join(E,key,'requests.json')),pc=load(join(E,key,'web-graded.json')).rows;
 await withGpu(assets,async(page,adapter)=>{
  console.log(key,adapter);page.on('console',m=>{if(m.type()!=='warning')console.log(m.text().slice(0,800))});
  await page.setInputFiles("input",gg);
  const meta=await page.evaluate(async c=>{
   const {create}=await import('/runtime.mjs');
   const wasm=await (await fetch('./ptq.wasm')).arrayBuffer();
   window.model=await create(document.querySelector('input').files[0],c,wasm,8700*1024*1024);
   return [model.bytes,model.loadMs]
  },c);
  console.log("ready",meta);
  const outputs=[];
  for(const idx of (process.argv[3]||"0").split(',').map(Number)){
   const r=requests[idx];const limit=Math.min(r.limit,Number(process.argv[4]||128));
   const response=await page.evaluate(async({input,limit})=>await model.generate(input,limit),{input:r.input,limit});
   const expected=pc[idx?idx+7:0].output.slice(0,limit);
   const mismatch=response.tokens.findIndex((v,i)=>v!==expected[i]);
   console.log(idx,response.tokens.length,expected.length,'diff',mismatch,'TTFT',response.ttft,'rate',response.rate);
   outputs.push({...response,idx});
   save(join(Q,'pc-'+key+'.json'),JSON.stringify({adapter,meta,outputs}))
  }
  await page.evaluate(()=>model.dispose())
 });
})().catch(e=>{console.error(e.message.slice(0,1300));process.exitCode=1})
