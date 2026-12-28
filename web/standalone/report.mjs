// Display the last completed request. measurements.mjs owns clock math and CSV.
import { csv, samples } from "./measurements.mjs";

const get = (id) => document.getElementById(id);
const number = (n) => n.toLocaleString("fr-FR", { maximumFractionDigits: 2 });
const rate = (n) => n == null ? "—" : number(n) + " t/s";

function chart(report) {
  const points = samples(report);
  const draw = points.length > 1;
  get("plot").hidden = !draw;
  get("single").hidden = draw;
  get("range").textContent = "";
  if (!draw) {
    get("single").textContent = points.length
      ? "Une mesure disponible · " + rate(report.decode_tps)
      : "Débit indisponible · deux tokens espacés dans le temps sont nécessaires.";
    return;
  }
  const first = points[0][0];
  const last = points.at(-1)[0];
  const rates = points.map(([, value]) => value);
  const peak = Math.max(...rates);
  const scale = Math.ceil(peak * 1.05);
  const path = points.map(([n, value]) => {
    const x = 600 * (n - first) / (last - first);
    return x + "," + (100 - 100 * value / scale);
  }).join(" ");
  get("curve").setAttribute("points", path);
  get("area").setAttribute("d", "M0,100 L" + path + " L600,100 Z");
  get("peak").textContent = number(scale);
  get("firstSample").textContent = "Token " + first;
  get("lastSample").textContent = "Token " + last;
  get("range").textContent = "Moyenne cumulée de " + number(Math.min(...rates)) +
    " à " + rate(peak) + " sur " + points.length + " mesures.";
}

function download(format, body) {
  const link = document.createElement("a");
  const type = format === "json" ? "application/json" : "text/csv;charset=utf-8";
  const url = URL.createObjectURL(new Blob([body], { type }));
  link.href = url;
  link.download = "TacosGPU." + format;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export function clearReport() {
  get("results").hidden = true;
  get("empty").hidden = false;
  get("json").onclick = get("csv").onclick = null;
}

export function showReport(r) {
  get("load").textContent = r.model_load_ms == null ? "Déjà chargé" : number(r.model_load_ms) + " ms";
  get("prefill").textContent = rate(r.prefill_tps);
  get("context").textContent = r.context_used + " / " + r.context;
  get("dtype").textContent = r.activation_dtype.toUpperCase();
  chart(r);
  get("json").onclick = () => download("json", JSON.stringify(r, null, 2));
  get("csv").onclick = () => download("csv", csv(r));
  get("empty").hidden = true;
  get("results").hidden = false;
}
