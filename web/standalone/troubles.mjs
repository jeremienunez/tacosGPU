// What went wrong, in words, by the code of the refusal. `context` is the one that the page asks for.
export const troubles = (context) => ({
  InvalidModel: "Vérifie le fichier GGUF et son empreinte.",
  ModelCut: "Le fichier a changé pendant sa lecture. Ouvre-le de nouveau.",
  ModelTooLarge: "Ce fichier est trop grand pour le moteur dans un navigateur.",
  InvalidPrompt: `Le prompt doit tenir dans ${context} positions.`,
  Cancelled: "Génération arrêtée. Un nouveau chargement aura lieu à la prochaine requête.",
  InvalidBudget: "Budget GPU invalide.",
  DeviceLost: "Le périphérique GPU a été perdu. Relance la génération pour repartir à zéro.",
  GPUError: "Calcul GPU interrompu. Aucune reprise automatique après émission de tokens.",
  InsufficientMemory: "Mémoire insuffisante pour ce modèle.",
  NoJSPI: "Le navigateur ne permet pas de suspendre WebAssembly.",
  DeviceLimits: "Les limites de cet adaptateur sont insuffisantes.",
  BackendUnavailable: "WebGPU est indisponible sur ce navigateur.",
});
