const pack=__PAYLOAD__;
const el=k=>document.getElementById(k);
const mib=1048576;
let worker=null,busy=false,ready=false,links=[],records=[],meta=null;
const memory=()=>Number(el("memory").value);
const bytes=s=>Uint8Array.from(atob(s),x=>x.charCodeAt(0));
const address=s=>{
  const url=URL.createObjectURL(new Blob([s],{type:"text/javascript"}));
  links.push(url);return url;
};
const model=()=>pack.models[el("size").value];
const chosen=()=>el("file").files[0];
function message(s,bad=false) {
  el("state").textContent=s;
  el("state").className=bad?"warn":"";
}
function sync() {
  const valid=chosen()?.size===model().ref.bytes&&Number.isSafeInteger(memory())&&memory()>=model().minimum;
  el("load").disabled=!!worker||!valid||!navigator.gpu;
  el("run").disabled=busy||!ready;
  el("cancel").disabled=!worker;
  el("task").disabled=busy;
  el("save").disabled=records.length===0;
  for(const name of ["file","memory","size"]) el(name).disabled=!!worker;
  el("limits").textContent=model().ref.filename+" · Budget conseillé pour cet essai ≥ "+model().minimum.toLocaleString("fr-FR")+" Mio, marge comprise.";
}
function preflight(){
  sync();
  if(!navigator.gpu)message("WebGPU est indisponible sur cette page.",true);
  else if(chosen()&&chosen().size!==model().ref.bytes)message("La taille du fichier ne correspond pas.",true);
  else if(memory()&&memory()<model().minimum)message("Budget insuffisant. Aucun poids envoyé au GPU.",true);
  else if(!el("load").disabled)message("Prêt pour la vérification des poids.");
  else message("Sélectionner le fichier et indiquer la mémoire disponible.");
}
function release(s,bad=false){
  worker?.terminate();worker=null;ready=false;busy=false;
  for(const url of links)URL.revokeObjectURL(url);
  links=[];sync();message(s,bad);
}
function display(r){
  const values=[
    ["Tokens",r.output.length],
    ["Premier token",r.ttftMs===null?"—":Math.round(r.ttftMs)+" ms"],
    ["Débit",r.decodeTps===null?"—":r.decodeTps.toFixed(2)+" tok/s"],
    ["Buffers GPU",Math.ceil(r.buffers.peak/mib)+" Mio"]
  ];
  el("metrics").replaceChildren(...values.map(([k,v])=>{
    const d=document.createElement("small"),b=document.createElement("strong");
    b.textContent=v;d.append(k,b);return d;
  }));
  el("result").textContent=r.text||"Aucune sortie avant la fin de séquence.";
}
for(const k of ["size","memory","file"]) el(k).oninput=preflight;
el("file").onchange=preflight;
el("cancel").onclick=()=>release("Worker arrêté.");
el("load").onclick=()=>{
  if(el("load").disabled)return;
  const size=el("size").value, m=model();
  el("progress").value=0;
  try{
    worker=new Worker(address(pack.worker));
    worker.onerror=e=>release("Erreur WebGPU · "+e.message,true);
    worker.onmessage=({data:r})=>{
      if(r.type==="progress"){el("progress").value=r.loaded/m.ref.bytes;return;}
      if(r.type==="error"){release(r.error,true);return;}
      if(r.type==="ready"){
        ready=true;meta=r;
        message("Modèle prêt · "+(r.loadMs/1000).toFixed(2)+" s · "+Math.ceil(r.buffers.peak/mib)+" Mio de buffers GPU.");
      }else if(r.type==="result"){
        records.push({model:m.ref,meta,result:r});display(r);
        const reason=r.stop==="limit"?"Quota atteint":"Fin de séquence";
        const mark=({correct:"Correct",wrong:"Incorrect",format:"Hors format",truncated:"Tronqué"})[r.grade];
        message(reason+" · "+Math.round(r.wallMs)+" ms"+(mark?" · "+mark:""));
      }
      busy=false;sync();
    };
    busy=true;sync();message("Vérification et chargement par blocs…");
    worker.postMessage({type:"load",size,file:chosen(),manifest:m.manifest,checks:m.checks,
      aux:bytes(m.aux).buffer,wasm:bytes(pack.wasm),backend:null,
      available:memory()*mib,reserve:768*mib});
  }catch(e){release(e.message,true);}
};
el("run").onclick=()=>{
  if(!ready||busy)return;
  const key=el("task").value;
  const row=model().requests.find(r=>key==="science"?r.family==="ARC":r.id===(key==="quick"?"numbers":key));
  const request={...row,limit:key==="quick"?32:row.limit};
  busy=true;sync();message("Génération locale…");
  worker.postMessage({type:"run",request,answer:pack.answers[row.id]});
};
el("save").onclick=()=>{
  const a=document.createElement("a");
  a.href=URL.createObjectURL(new Blob([JSON.stringify(records,null,2)],{type:"application/json"}));
  a.download="TacosGPU-mobile.json";a.click();setTimeout(()=>URL.revokeObjectURL(a.href),3000);
};
document.addEventListener("visibilitychange",()=>{
  if(document.hidden&&worker&&busy)release("Interruption en arrière-plan.",true);
});
const details={
  quick:"Suite de nombres pairs. Essai court pour vérifier le chargement.",
  numbers:"Suite de nombres pairs avec 128 tokens d’entrée. La première mesure inclut la chauffe.",
  "prix-2":"Deuxième tour sur la différence de prix entre une batte et une balle.",
  "langue-2":"Deuxième tour sur l’apprentissage du toki pona.",
  "eggs-2":"Mise à jour de la quantité d’œufs après un nouvel achat.",
  "rst-2":"Demande de précision sur les liens en reStructuredText.",
  "math-0":"16 boîtes de 7 billes, puis un don de 9 billes. Compter les lots complets de 3.",
  long:"Même question avec une consigne autorisant les opérations et un budget plus élevé.",
  "order-0":"Déduire le dernier arrivé à partir de deux relations d’ordre.",
  "recall-0":"Rappeler le code d’un casier après un changement de quai.",
  science:"Première question à quatre choix de la sélection ARC-Challenge."
};
el("task").onchange=()=>{el("detail").textContent=details[el("task").value];};
el("task").onchange();
el("credits").textContent=pack.credits;
preflight();
