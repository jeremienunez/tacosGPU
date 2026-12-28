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
  if (gpu.attentionMode === "calibrated") {
    const {threshold, reason, elapsedMs, samples} = gpu.calibration;
    report.shared_from = threshold;
    report.calibration_reason = reason;
    report.calibration_ms = elapsedMs;
    report.probe_lengths = samples.length;
    const reasons = {
      original: "Le noyau d’origine est plus rapide sur les mesures décisives.",
      inconclusive: "Écart incertain, noyau d’origine conservé.",
      invalid: "Chronométrage invalide, noyau d’origine conservé.",
      budget: "Temps de mesure écoulé, noyau d’origine conservé.",
    };
    const choice = threshold == null ? reasons[reason] : "Partage à partir de " + threshold + " positions visibles.";
    note.textContent = "Calibrage local · " + Math.round(elapsedMs) + " ms au chargement. " +
      choice + " Cache partagé sur " + gpu.sharedSteps + " / " + gpu.heads + " prédictions planifiées.";
  } else if (gpu.attentionMode === "adaptive" || gpu.attentionMode === "architecture") {
    const ms = gpu.extraPipelineMs.toLocaleString("fr-FR", { maximumFractionDigits: 2 });
    const label = gpu.attentionMode === "architecture"
      ? "Choix fixe par architecture." : "Attention adaptative · Intel Xe-LPG.";
    note.textContent = label + " Cache partagé sur " +
      gpu.sharedSteps + " / " + gpu.heads + " prédictions planifiées. " +
      "Préparation supplémentaire au chargement du modèle · " + ms + " ms.";
  } else {
    note.textContent = gpu.attentionMode === "unavailable"
      ? "Le noyau supplémentaire n’a pas pu être préparé. Le GPU utilise le noyau d’origine."
      : "Ce GPU conserve le noyau d’origine.";
  }
  return report;
}
