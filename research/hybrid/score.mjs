const formats = {
  ARC:/^[a-d]$/i,
  operations:/^(0|[1-9][0-9]*)$/,
  calcul:/^(0|[1-9][0-9]*)$/,
  logique:/^[a-z]{3,4}$/i,
  mémoire:/^[a-z][0-9][a-z][0-9]$/i
};

export function score(family,answer,text,stop) {
  if(family==="speed"||family==="dialogue")return null;
  if(!Object.hasOwn(formats,family)||typeof answer!=="string"||
     !formats[family].test(answer)||!["eos","limit"].includes(stop))throw Error("Invalid task");
  if(stop==="limit")return "truncated";
  let value=text.trim();
  if (family==="operations") {
    const matches=Array.from(value.matchAll(/^RESULTAT=([0-9]+)$/gm));
    if(matches.length!==1||!value.endsWith(matches[0][0]))return "format";
    value=matches[0][1];
  }
  if(!formats[family].test(value))return "format";
  return value.toLowerCase()===answer.toLowerCase()?"correct":"wrong";
}

export function results(records) {
  const counts={},seen=new Set();
  for(const {id,family,grade} of records) {
    if(!Object.hasOwn(formats,family)) {
      if((family!=="speed"&&family!=="dialogue")||grade!=null)throw Error("Unknown task");
      continue;
    }
    if(!id||seen.has(id)||!["correct","format","wrong","truncated"].includes(grade))throw Error("Bad result");
    seen.add(id);
    const group=counts[family]??={correct:0,wrong:0,format:0,truncated:0,total:0};
    group.total++;
    group[grade]++;
  }
  return counts;
}
