import { loadBonsai } from "tacosgpu";
import { decodeRate, measurements } from "./measurements.mjs";
import { clearReport, showReport } from "./report.mjs";
import { addBoundaryPreset, reportAttention } from "./attention.mjs";

// The context that this page asks of the engine, which writes no default of its own. The
// WebGPU variant holds the context of its kernels and refuses any other.
const CONTEXT = 512;
const get = (id) => document.getElementById(id);
const show = (id, text) => {
  get(id).textContent = text;
};
const number = (n, d = 0) => n.toLocaleString("fr-FR", { maximumFractionDigits: d });
const sec = (ms) => number(ms / 1000, 2) + " s";
const status = (text, state) => {
  show("status", text);
  document.body.dataset.state = state;
};
const names = { webgpu: "WebGPU + WASM", simd: "WASM SIMD", scalar: "WASM scalaire" };
const ends = { limit: "Quota atteint", eos: "Fin de séquence", context: "Contexte plein" };
const errors = {
  InvalidModel: "Vérifie le fichier GGUF et son empreinte.",
  InvalidPrompt: `Le prompt doit tenir dans ${CONTEXT} positions.`,
  Cancelled: "Génération arrêtée. Un nouveau chargement aura lieu à la prochaine requête.",
  InvalidBudget: "Budget GPU invalide.",
  DeviceLost: "Le périphérique GPU a été perdu. Relance la génération pour repartir à zéro.",
  GPUError: "Calcul GPU interrompu. Aucune reprise automatique après émission de tokens.",
  InsufficientMemory: "Mémoire insuffisante pour ce modèle.",
  NoJSPI: "Le navigateur ne permet pas de suspendre WebAssembly.",
  DeviceLimits: "Les limites de cet adaptateur sont insuffisantes.",
  BackendUnavailable: "WebGPU est indisponible sur ce navigateur.",
};
let engine, controller, file;
function release() {
  engine?.dispose();
  engine = undefined;
}
function clearResults() {
  clearReport();
  show("output", "");
  get("progress").value = 0;
  show("count", "0 token");
  show("input", "");
  for (const id of ["rate", "latency", "blocks", "heads", "usage", "dispatch", "reads", "total"])
    show(id, "—");
}
function reset() {
  clearResults();
  release();
  show("engine", "En attente");
  show("note", "La prochaine requête chargera le modèle et vérifiera son empreinte.");
  status(file ? "Fichier sélectionné" : "Choisir un modèle", "idle");
}
function busy(on) {
  if (ADAPTIVE_DEMO) get("boundary").disabled = on;
  get("run").hidden = on;
  get("cancel").hidden = !on;
  get("run").disabled = !file || !get("prompt").value;
  for (const id of ["open", "budget", "precision", "quota", "prompt", "sequence", "hello", "fr"])
    get(id).disabled = on;
}
if (ADAPTIVE_DEMO) addBoundaryPreset(BOUNDARY_PROMPT, busy);
get("open").onclick = () => get("file").click();
get("file").onchange = () => {
  selectFile(get("file").files[0]);
  get("file").value = "";
};
for (const type of ["dragenter", "dragover", "dragleave", "drop"]) {
  document.addEventListener(type, (event) => {
    event.preventDefault();
    get("open").classList.toggle("over", !controller && (type === "dragenter" || type === "dragover"));
    if (type === "drop" && !controller && event.dataTransfer.files.length === 1)
      selectFile(event.dataTransfer.files[0]);
  });
}
function selectFile(selected) {
  if (!selected || controller) return;
  file = selected.size === 248302272 ? selected : undefined;
  reset();
  busy(false);
  show("open", file?.name || "Choisir le fichier GGUF");
  if (!file) {
    status("Fichier incompatible", "error");
    show("note", errors.InvalidModel);
  }
}
get("budget").onchange = reset;
get("precision").onchange = reset;
get("prompt").oninput = () => busy(false);
for (const [id, prompt, n] of [
  ["sequence", "2, 4, 6, 8, 10,", 128],
  ["hello", "Hello", 1],
  ["fr", "Un, deux, trois, quatre, cinq,", 8],
]) {
  get(id).onclick = () => {
    get("prompt").value = prompt;
    get("quota").value = n;
    busy(false);
  };
}
get("cancel").onclick = () => controller?.abort();
window.addEventListener("pagehide", () => {
  controller?.abort();
  release();
});
get("run").onclick = async () => {
  if (!file || controller) return;
  const maxNewTokens = +get("quota").value;
  controller = new AbortController();
  const signal = controller.signal;
  const out = get("output");
  busy(true);
  clearResults();
  get("progress").max = maxNewTokens;
  const offsets = [];
  let input, prefillStart, frame, loadMs = null, reply = "";
  function paint() {
    frame = undefined;
    out.textContent = reply;
    out.scrollTop = out.scrollHeight;
    const count = offsets.length;
    get("progress").value = count;
    show("count", count + " / " + maxNewTokens + " tokens");
    const rate = decodeRate(offsets);
    if (rate !== null) show("rate", number(rate, 3) + " t/s");
  }
  try {
    if (!engine) {
      status("Chargement…", "running");
      show("note", "Vérification du fichier local et préparation du moteur.");
      const loading = performance.now();
      engine = await loadBonsai(file, {
        backend: "webgpu",
        context: CONTEXT,
        gpuBudgetBytes: +get("budget").value,
        precision: get("precision").value,
        signal,
      });
      loadMs = performance.now() - loading;
    }
    show("engine", names[engine.backend]);
    show(
      "note",
      engine.fallback
        ? "Repli CPU. " + (errors[engine.fallback] || engine.fallback)
        : "Les 28 blocs et la sélection des tokens restent sur le GPU. Les résultats arrivent par lots après le premier token.",
    );
    status("Tokenisation…", "running");
    const start = performance.now();
    const result = await engine.generate(get("prompt").value, {
      signal,
      maxNewTokens,
      onPrefill: (n) => {
        prefillStart = performance.now() - start;
        input = n;
        status("Préremplissage…", "running");
        show("input", number(n) + " en entrée");
      },
      onToken: ({ text }) => {
        const dt = performance.now() - start;
        offsets.push(dt);
        if (offsets.length === 1) {
          status("Génération…", "running");
          show("latency", number(dt, 1) + " ms");
        }
        reply += text;
        if (frame === undefined) frame = requestAnimationFrame(paint);
      },
    });
    const totalMs = performance.now() - start;
    if (frame !== undefined) cancelAnimationFrame(frame);
    reply = result.text;
    paint();
    show("total", sec(totalMs));
    showReport((ADAPTIVE_DEMO ? reportAttention : measurements)({
      ...BUILD_INFO, backend: engine.backend, fallback: engine.fallback, gpu: result.gpu,
      context: engine.context,
      maxNewTokens, loadMs, input, prefillStart, offsets, stop: result.stop, totalMs,
    }));
    if (result.gpu) {
      const g = result.gpu;
      show("blocks", number(g.blocks));
      show("heads", number(g.heads));
      show("dispatch", number(g.dispatches));
      show("reads", number(g.readbacks));
      show("usage", number(g.gpuBytes / 1048576, 2) + " Mio");
    }
    status(ends[result.stop], "ok");
  } catch (e) {
    if (frame !== undefined) cancelAnimationFrame(frame);
    release();
    clearResults();
    show("engine", "En attente");
    status(e.code === "Cancelled" ? "Arrêt demandé" : "Erreur", "error");
    show("note", errors[e.code] || "Le moteur n’a pas pu terminer la requête.");
  } finally {
    controller = undefined;
    busy(false);
  }
};
