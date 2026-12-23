# language: fr
Fonctionnalité: Validation end-to-end Edge-first
  Les scénarios @planned ne sont pas exécutés à ce stade.
  Les chiffres @stretch sont des cibles, jamais des mesures acquises.

  @planned @bdd_g01
  Scénario: Importer un vrai GGUF Q1_0
    Étant donné un GGUF Bonsai 1.7B et son tokenizer à hash connu
    Quand le loader analyse les métadonnées et les tenseurs
    Alors les formes, offsets, types et échelles concordent avec la référence
    Et aucun fichier entier supplémentaire n'est conservé inutilement en RAM

  @planned @bdd_g02
  Scénario: Fichier GGUF hostile
    Étant donné un GGUF tronqué ou des champs numériques excessifs
    Quand le parser traite le fichier
    Alors il refuse le fichier sans panic ni allocation excessive

  @planned @bdd_a01
  Scénario: Génération CPU seul sur ARM64
    Étant donné un appareil ARM64 réel de 4 Go et un Bonsai 1.7B compatible
    Quand je génère jusqu'à 128 tokens avec contexte 512
    Alors des tokens sont streamés jusqu'à EOS ou limite
    Et les logits et la qualité satisfont les gates documentées

  @planned @stretch @bdd_a02
  Scénario: Optimisation NEON contre baseline scalaire et llama.cpp
    Étant donné un modèle, des activations et une machine identiques
    Quand je mesure cinq runs après chauffe avec 1, 2 et 4 threads
    Alors je rapporte le débit, le temps au premier token et l'énergie si observable
    Et la cible est +20 % débit soutenu ou -20 % joules/token face à la meilleure baseline compatible

  @planned @bdd_w01
  Scénario: Navigateur dépourvu de WebGPU
    Étant donné un navigateur sans WebGPU mais compatible WASM SIMD
    Quand je charge un modèle supporté
    Alors le backend CPU WASM est sélectionné
    Et l'inférence se déroule dans un worker sans bloquer la page

  @planned @bdd_w02
  Scénario: GPU limité sans subgroups ni shader-f16
    Étant donné un adaptateur WebGPU avec limites restreintes
    Quand le moteur planifie les tenseurs
    Alors il fractionne les buffers si possible ou refuse proprement
    Et la voie générique reste numériquement valide

  @planned @stretch @bdd_w03
  Scénario: Comparaison BitGPU à modèle identique
    Étant donné le même GGUF, prompt, contexte, sampling, cache et appareil
    Quand les moteurs exécutent cinq runs mesurés
    Alors la cible est -25 % mémoire de travail ou +20 % débit soutenu
    Et la qualité et les divergences sont rapportées

  @planned @bdd_w04
  Scénario: Inference sans réseau
    Étant donné que les poids et tokenizer ont été chargés
    Quand je coupe le réseau et demande une génération
    Alors le résultat est produit sans requête réseau

  @planned @bdd_w05
  Scénario: Annulation et perte de device
    Étant donné une génération en cours
    Quand je déclenche AbortSignal ou la perte du GPU
    Alors une erreur ou fin typée est remontée
    Et les ressources sont libérées ou conservées selon le contrat documenté
    Et la cible indicative d'annulation p95 est inférieure à 500 ms

  @planned @bdd_t01
  Scénario: Trente minutes de génération sur smartphone modeste
    Étant donné un appareil Android réel de 4 à 6 Go
    Quand je lance une charge soutenue pendant 30 minutes avec contexte borné
    Alors je mesure débit par fenêtre, mémoire, throttling et erreurs
    Et aucune génération ne dépasse le budget ou ne corrompt l'état

  @planned @bdd_t02
  Scénario: Changement de profil énergétique
    Étant donné un appareil natif avec télémétrie thermique accessible
    Quand je passe en mode Eco
    Alors le nombre de threads et le rythme des chunks suivent le plan
    Et je mesure le compromis débit et joules/token sans inventer la puissance

  @planned @bdd_h01
  Scénario: Modèle hybride ternaire
    Étant donné Ternary-Bonsai-2 2B et ses formats exacts
    Quand je compare attention, convolution et récurrence à la référence
    Alors les logits satisfont les seuils de qualité et aucun état n'est mélangé

  @planned @bdd_k01
  Scénario: Cache KV paginé Q8
    Étant donné un contexte extensible jusqu'au plafond explicite
    Quand les pages sont allouées progressivement
    Alors l'état existant est préservé et la mémoire pic est mesurée
    Et la quantification est validée séparément de F32

  @planned @bdd_s01
  Scénario: Deux sessions partageant le même modèle
    Étant donné un modèle chargé et deux historiques
    Quand je les fais générer en alternance
    Alors les poids ne sont chargés qu'une fois
    Et aucun token ni état d'une session ne contamine l'autre
