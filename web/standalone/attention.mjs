// Only bundled for the optional adaptive lab page.
import { measurements } from "./measurements.mjs";

export function addBoundaryPreset(text, busy) {
  const button = document.createElement("button");
  button.type = "button";
  button.id = "boundary";
  button.textContent = "Contexte plein · 384 + 128";
  button.addEventListener("click", () => {
    document.getElementById("prompt").value = text;
    document.getElementById("quota").value = "128";
    busy(false);
  });
  document.getElementById("fr").after(button);
}

export function reportAttention(options) {
  const report = measurements(options);
  const { gpu } = options;
  if (!gpu?.attentionMode) return report;
  report.attention_mode = gpu.attentionMode;
  report.shared_steps = gpu.sharedSteps;
  report.scheduled_steps = gpu.heads;
  report.extra_pipeline_ms = gpu.extraPipelineMs;
  const note = document.getElementById("note");
  if (gpu.attentionMode === "adaptive") {
    const ms = gpu.extraPipelineMs.toLocaleString("fr-FR", { maximumFractionDigits: 2 });
    note.textContent = "Attention adaptative · Intel Xe-LPG. Cache partagé sur " +
      gpu.sharedSteps + " / " + gpu.heads + " prédictions planifiées. " +
      "Préparation supplémentaire au chargement du modèle · " + ms + " ms.";
  } else {
    note.textContent = gpu.attentionMode === "unavailable"
      ? "Le noyau supplémentaire n’a pas pu être préparé. Le GPU utilise le noyau d’origine."
      : "Ce GPU conserve le noyau d’origine. Le basculement expérimental cible Intel Xe-LPG.";
  }
  return report;
}
