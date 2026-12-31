# TacosGPU — Product Owner Specification
**Version 1.0 · 23 décembre 2026 · Nom du projet validé : TacosGPU**

**État vérifié le 29 décembre 2026.** Le [suivi des tâches](../TODO.md)
et la [matrice des appareils](DEVICES.md) distinguent les fonctions
disponibles, les expériences et les critères de sortie. Les objectifs
ci-dessous restent la référence pour décider d'une livraison.

- Le CLI ARM64, le worker WASM et le décodage WebGPU exécutent Bonsai
  1.7B Q1_0. Le fichier HTML autonome a été contrôlé hors ligne sur PC.
- Sur OnePlus, une limite appliquée au processus ne reproduit pas un
  téléphone de 4 Go. Les essais courts ne valident pas les 30 minutes.
- La [comparaison RTX](../research/prefill/RTX.fr.md) porte sur une
  variante facultative. Ce résultat concerne la configuration mesurée.

## 1. Vision produit

Construire un moteur d'inférence LLM open source, local, Rust-first et Edge-first capable d'exécuter efficacement des modèles basse précision sur des appareils contraints : téléphones, CPU ARM, Raspberry Pi, ordinateurs sans GPU dédié et navigateurs. La priorité est le compromis **qualité / mémoire / débit soutenu / énergie**, non un record de tokens/s sur un GPU de serveur.

Le produit doit être consommable comme bibliothèque Rust, module JavaScript/WASM et, ultérieurement, bibliothèque native mobile. Le modèle est téléchargé ou importé une fois ; le traitement peut ensuite rester hors ligne.

**Proposition de valeur :** supporter le modèle le plus utile réellement exécutable sur une machine modeste, avec un budget mémoire explicite, sans crash, sans dépendance à un serveur et sans config matérielle manuelle obligatoire.

**Non-objectifs :** remplacer llama.cpp pour toutes les architectures, entraîner un LLM, servir des milliers de requêtes cloud, supporter tous les formats de quantification, cloner BitGPU, réimplémenter immédiatement chaque API GPU ou accélérateur propriétaire.

### Personas et cas d'usage

| Persona | Besoin | Succès |
|---|---|---|
| Développeur web | Chat local intégré au site | SDK léger, streaming, annulation, hors ligne après chargement |
| Développeur mobile | IA embarquée sans serveur | Android ARM64, RAM bornée, débit soutenu |
| Maker / IoT | Assistant sur carte ARM sans GPU | CPU seul, aucun runtime Python obligatoire |
| Utilisateur grand public | Utiliser un petit LLM en toute confidentialité | Sélection d'un modèle compatible et erreurs compréhensibles |
| Développeur d'agents (phase 2) | Plusieurs sessions sur un seul modèle | Poids partagés, isolation des états, budget global |

## 2. Périmètre et critères de sortie

| Priorité | Livraison |
|---|---|
| P0 — MVP | Texte seul, batch 1, moteur Rust, ARM64 CPU, référence scalaire, GGUF, tokenizer compatible, WebAssembly SIMD, WebGPU, streaming, chargement local, budget RAM, tests de référence, CLI et démo web |
| P1 — beta | Android natif, cache persistant navigateur, KV cache paginé Q8 si gain démontré, profilage matériel, support Qwen3.5 hybride, réglage énergétique natif, x86 SIMD |
| P2 — V1+ | iOS/Metal natif, Vulkan natif, sessions concurrentes, préfixes partagés, INT4 élargi, cache Q4 expérimental, accès accélérateurs/NPU |
| Hors périmètre V1 | Vision/audio, entraînement, CUDA dédié, Kubernetes, cloud, fine-tuning, MoE arbitraires, speculative decoding par défaut |

### Modèles de référence

- **Vertical slice : Bonsai 1.7B Q1_0**, architecture dense Qwen3 : référence inter-moteurs BitGPU, format connu, poids annoncés ~240 Mo.
- **Deuxième cible : Ternary-Bonsai-2 2B**, Qwen3.5 hybride + rotation Hadamard, poids annoncés ~430 Mo. Uniquement après validation des blocs récurrents, du format exact et du tokenizer ; ne pas assimiler ses poids à un ternary naïf.
- Petits GGUF synthétiques déterministes (< quelques Mo) pour CI ; créer des fixtures licites.
- **Expériences mobiles hors MVP.** Commencer par Ternary Bonsai 2 4B
  puis 9B en PTQ1_0 sur OnePlus. Pour Bonsai 2.5 27B, vérifier la RAM
  partagée et la taille maximale des buffers avant toute allocation.
  Comparer le maintien des poids en mémoire au transfert de couches.
  Le 8B reste une piste sans essai planifié dans cette série.
- Sur PC, le [prototype d'import](../research/scaling/README.md)
  charge les poids des trois modèles. BitGPU assure l'inférence WebGPU.
  La comparaison native utilise la version CUDA de llama.cpp de PrismML.
  La validation indépendante des états du 2B reste nécessaire pour H01.
- Après la V1, choisir un modèle à mélange d'experts (MoE) à routage
  documenté. Comparer les experts résidents au transfert CPU/GPU avec
  un cache borné sur stockage local. Suivre la fidélité du routage, les
  accès au cache, les octets transférés et le p95 entre tokens.
- BitNet b1.58 2B comme référence de recherche CPU et, éventuellement, famille de modèle supplémentaire. Ses formats et son architecture ne sont pas interchangeables avec ceux de Bonsai.
- INT4 : baseline supplémentaire puis support sélectif, sans forcer une quantification agressive sur un modèle qui n'a pas été conçu pour celle-ci.

Avant intégration, verrouiller l'URL et la révision du modèle, l'empreinte SHA-256 du GGUF et du tokenizer, le format de quantification exact, les dimensions, le template et les droits de redistribution. Ne pas redistribuer de poids sans licence compatible.

## 3. Exigences non fonctionnelles et mesure

Les chiffres ci-dessous sont **des cibles de conception à contractualiser après Sprint 0**, pas des performances mesurées. Le MVP ne promet pas que tous les modèles tiennent sur tous les téléphones.

| ID | Indicateur | Gate / cible initiale |
|---|---|---|
| NFR-01 | Correction | Logits de référence F32 : tolérances absolues/relatives documentées par opérateur ; même top-1 sur fixtures exactes hors quasi-égalités ; pas de NaN/Inf |
| NFR-02 | Qualité quantifiée | Comparaison au même GGUF et à une référence float d'activations : top-1 ≥ 98,5 % et KL moyen ≤ 0,002 sur corpus fixé (cible inspirée de BitGPU, à recalibrer par modèle) ; tests de tâches et longueurs |
| NFR-03 | Mémoire | Sur Bonsai 1.7B à 512 positions, surcoût de travail cible ≤ 25 % des octets de tenseurs, échelles incluses dans la base. Comptabiliser le cache KV à part. Exclure les poids, le KV et le runtime navigateur incompressible du surcoût. Inclure le KV dans le budget total et le contrôle avant allocation. Rapporter les postes et les pics séparément. |
| NFR-04 | Taille web | Cible ≤ 500 Kio compressés (gzip : JS + WASM chargés pour un chemin donné, shaders inclus ; poids/tokenizer exclus). Mesurer brut/gzip/brotli. Pas une promesse si wgpu complet est requis |
| NFR-05 | Comparaison ARM | Objectif stretch : +20 % de tok/s soutenus OU -20 % énergie/token face à la meilleure baseline compatible, sans dégrader la qualité ni le budget RAM |
| NFR-06 | Comparaison web | Objectif stretch : -25 % pic mémoire de travail OU +20 % débit soutenu face à BitGPU à modèle, prompt, contexte, hardware, sampling et qualité comparables ; le débit se juge GPU par GPU, sur la médiane des sessions appariées d'une campagne |
| NFR-07 | Stabilité | 30 min de génération continue sur un appareil ARM et un navigateur réel ; pas de crash/OOM à budget respecté ; logs et courbes thermiques si disponibles |
| NFR-08 | Offline | Aucune requête pendant l'inférence après chargement complet ; test réseau coupé ; pas de télémétrie par défaut |
| NFR-09 | Responsivité | Streaming des tokens ; annulation au prochain point sûr (cible p95 < 500 ms sur appareil de référence) ; UI non bloquée |
| NFR-10 | Portabilité | ARM64 Linux réel + Android réel + navigateur Chromium et Safari réel lorsque matériel disponible ; absence de WebGPU traitée par fallback WASM ou erreur explicite |
| NFR-11 | Robustesse | GGUF tronqué/malveillant, limites CPU/GPU, perte du device, quota disque, interruption de téléchargement, annulation et libération des ressources testés |
| NFR-12 | Régressions | Profil CI stable : baisse >5 % débit ou hausse >10 % mémoire déclenche une revue sur la même machine ; aucune comparaison de timings entre runners non équivalents |

Attention : un moteur peut être petit en code mais consommer plusieurs Go au chargement ; une baisse du coût par token peut aussi augmenter le temps au premier token. Reporter séparément taille binaire, taille des poids, mémoire CPU, allocations GPU (estimées via instrumentation si non observables), mémoire totale/pic (outil OS si disponible).

## 4. Architecture technique

### Implémentation actuelle

Le [workspace](../Cargo.toml) contient cinq crates. Le cœur
`tacosgpu-core` reste `no_std` sans dépendance. `tacosgpu-cli` et
`tacosgpu-bench` partagent le moteur natif. `tacosgpu-web` et
`tacosgpu-gpu` fournissent les modules WASM et la planification GPU.
Les [workers](WEB.md) utilisent JavaScript et WGSL pour soumettre les
calculs au navigateur. Les profils expérimentaux sont isolés dans
[le laboratoire](../research/prefill/README.md).

### Architecture cible

Les noms `edge-*` du schéma et du tableau désignent des responsabilités
envisagées. Consulter le workspace pour les noms de paquets utilisables.

```text
CLI / SDK JS / bindings mobiles
             |
       edge-engine (Rust)
             |
  model + tokenizer + session
             |
  execution planner + memory budget
             |
    Backend / Kernel Registry
        /         |         \
 ARM CPU       WASM SIMD    WebGPU
 (NEON)        (128-bit)    (WGSL)
        \         |         /
         packed weight layouts
```

| Module envisagé | Responsabilité | Règles |
|---|---|---|
| edge-core | Dtypes, shapes, tensor views, invariants, erreurs | Pas de dépendance OS/GPU ; no_std + alloc si utile, pas d'objectif de pureté |
| edge-gguf | En-têtes, metadata, offsets, vues de poids | Bounds checks et arithmétique vérifiée ; mmap natif en option |
| edge-quant | Packing, scales et références numériques | Formats explicitement versionnés ; pas de confusion Q1_0 / PTQ1_0 / PQ2_0 / I2_S |
| edge-kernels | CPU scalaire, NEON, variantes SIMD | Détection CPU au runtime ; tests avec mêmes entrées |
| edge-backend | Traits backend, capabilities, buffers, submit | Une abstraction minimale ; aucun dispatch dynamique par élément |
| edge-webgpu | Compute WGSL, upload, readback, pipelines | Backend web optionnel ; pas de dépendance GPU pour binaire CPU |
| edge-models | Qwen3 dense puis Qwen3.5 hybride | Définition explicite des opérateurs et état par architecture |
| edge-memory | Arène, scratch, plan mémoire, cache | Budget, alignement, lifetime statique et limites hard |
| edge-engine | Plan prefill/decode, sampling, session, stop | Orchestration, streaming, récupération d'erreurs |
| edge-cli | CLI et benchmark | Même API publique que SDK |
| edge-wasm | Bindings wasm-bindgen | Module Web Worker ; variantes single-thread/multi-thread séparées |
| edge-mobile | ABI C stable, JNI/Swift en phase 2 | Wrapper mince ; pas de duplication du core |
| benches / fixtures | Références, scripts, données synthétiques | Révisions et résultats reproductibles |

### Décisions d'architecture à formaliser

La [planification WebGPU](WEBGPU_GENERATION.md), le [budget natif](MEMORY.md#native-buffer-budget)
et le [choix des threads](NATIVE.md) sont déjà implémentés. Les options
suivantes décrivent les arbitrages à documenter et les comparaisons restantes.

1. **ADR-001 Rust-first** : code de haut niveau Rust, SIMD via intrinsics ; C/assembleur isolé derrière FFI si benchmark concluant. Unsafe limité, audit des préconditions, alignement et tailles.
2. **ADR-002 WebGPU** : tester wgpu sur wasm32 (sans features natives) face à un pont JS/WebGPU minimal ; mesurer taille binaire, dispatch, compatibilité, maintenabilité. Si wgpu compromet le budget, le planner reste Rust et la couche de soumission web devient JS mince. Pas de second moteur.
3. **ADR-003 Formats** : GGUF source de vérité ; conversion on-the-fly uniquement si bénéfice. Séparer format disque, layout GPU et layout CPU ; conserver les valeurs mathématiques, ne pas stocker toutes les variantes en RAM.
4. **ADR-004 Arène** : allocations par durée de vie, aliasing vérifié, scratch préalloué ; éviter l'allocation par token. Prioriser un cache contigu borné MVP, puis paginer si ça paie.
5. **ADR-005 Référence** : oracle scalaire F32 simple, tests de golden logits avec modèle fixé, comparaisons différentielles ; libre de modifier l'ordre des sommes seulement si gates de qualité passent.
6. **ADR-006 Threading** : CPU mono-thread obligatoire, pool borné multi-thread optionnel ; benchmark big.LITTLE 1/2/4/8 threads. WASM threads seulement si SharedArrayBuffer et isolation d'origine sont réellement disponibles ; fallback mono-thread.
7. **ADR-007 NPU** : différer ; pas d'API universelle garantissant accès NPU à tous les navigateurs/modèles. Évaluer LiteRT, Core ML ou API constructeur en plugin, sur compatibilité vérifiée.

### Pipeline d'inférence

1. Détecter CPU/features et adapter GPU (quand exposé), lire leurs limites ; ne jamais déduire la RAM libre réelle d'une seule API navigateur.
2. Lire l'en-tête GGUF et valider formes, format, alignements et taille sans télécharger tout inutilement.
3. Construire un plan mémoire : poids + scales + tokenizer + scratch + logits + KV + états récurrents + buffers de staging + marge. Admettre/refuser le modèle, proposer un plus petit contexte ou CPU fallback.
4. Choisir les layouts de poids, puis lire par chunks ; limiter les copies CPU/GPU et la coexistence des buffers intermédiaires. Le zero-copy navigateur absolu n'est pas garanti.
5. Compiler uniquement les pipelines nécessaires ; auto-tune court, optionnel, un cache par version/device/dtype/shape. Valider la sortie des variantes avant de retenir la plus rapide.
6. Prefill par segments bornés en mémoire ; réduire chunk size en cas de pression. Le point d'annulation doit se situer entre des segments sûrs.
7. Decode batch=1, fusion des opérations lorsque bénéfique ; réduire les round-trips et dispatches. Sampling CPU acceptable en référence ; GPU sampling si le gain est démontré.
8. Stream tokens, gérer EOS, limite de contexte, annulation ; relâcher les ressources et garder uniquement cache/poids nécessaires.
9. En cas de perte GPU : notifier, proposer un rechargement ou CPU fallback compatible ; ne pas promettre continuation transparente sans état restaurable.

### Kernels prioritaires

| Op | Baseline | Variantes à comparer |
|---|---|---|
| GEMV Q1 | Décodage signe + accumulateur | NEON, popcount, bit planes, tables |
| GEMV ternaire | Poids {-1,0,+1} et scales réels | 2-bit, bit planes, LUT, packing base 3 (expérimental) |
| GEMM prefill | Boucles scalaires | Tiling, lecture des poids partagée entre lignes, int8 activations |
| RMSNorm / RoPE | F32 | Fusion avec quantification et écriture KV si validée |
| SiLU / SwiGLU / résidu | F32 | Fusion projection gate/up + activation, éviter temporaires |
| Attention GQA | Référence softmax stable | Fusion par blocs, online softmax, cache Q8, kernels sans subgroups |
| DeltaNet | Référence recurrence séquentielle | Registres, scan, blocs conv, checkpoints en phase 2 |
| Embedding et LM head | Référence déquantification | Gather direct, logits/argmax GPU ; poids liés si modèle le permet |

Un stockage base 3 encode cinq valeurs ternaires dans un octet (1,6 bits/poids avant overhead), contre quatre valeurs en 2 bits. Le gain de stockage brut est de 20 % ; ne le conserver que si le coût d'unpacking et la disposition réelle des scales ne rendent pas le pipeline plus lent. Aucune approximation silencieuse des poids.

### Stratégie mémoire et énergie

**Décision du 29 décembre 2026.** Le [calcul de NFR-03](MEMORY.md#nfr-03-and-the-kv-cache)
donne 57,78 Mio de marge de travail à 512 positions. Les 112 Mio du
cache F32 s'ajoutent au budget total. La décision fixe la méthode de
comptage. La conformité en exécution demande des mesures complètes.

- Native : mmap read-only si possible, layouts par pages, pools réutilisables, limiter les copies de repacking.
- Web : ReadableStream / fichiers locaux, OPFS si disponible et quota suffisant, fallback cache/import ; stockage persistant facultatif. Ne pas accumuler un ArrayBuffer complet si pas nécessaire. Partitionner les tenseurs suivant maxBufferSize et maxStorageBufferBindingSize.
- KV : taille = 2 × couches d'attention × têtes KV × dimension tête × contexte × octets/valeur (hors scales, padding, état récurrent). Q8, Q4 et précision adaptative restent opt-in tant que non validés ; conserver une référence F32. Une fenêtre glissante perd du contexte ; aucun eviction silencieuse.
- Natif : modes Eco / Balanced / Performance, limitation des threads, chunks et temps de calcul selon état thermique OS si accessible ; GPU/CPU choisi selon coût total mesuré. Navigateur : heuristiques de débit et temps d'exécution uniquement ; aucune promesse de lecture de température, puissance ou batterie universelle.
- Préférer un débit stable à un pic initial ; proposer explicitement un modèle plus petit lorsque le budget ne permet pas une génération fiable.

## 5. Contrats API (indicatifs, pas une implémentation)

```rust
pub struct EngineConfig {
    pub backend: BackendPreference, // Auto, Cpu, WebGpu
    pub memory_budget_bytes: Option<u64>,
    pub max_context: u32,
    pub power_mode: PowerMode, // Eco, Balanced, Performance
    pub max_threads: Option<u16>,
}
// Engine::probe() -> Capabilities
// Engine::plan(model_header, config) -> Result<MemoryPlan, EngineError>
// Engine::load(source, config) -> Result<Engine, EngineError>
// Engine::session() -> Session
// Session::generate(tokens, opts, sink, cancel) -> GenerationStats
// Session::reset()  ; Engine::dispose() / RAII
```

```ts
const engine = await EdgeEngine.load({ source: gguf, backend: "auto",
  maxContext: 1024, powerMode: "eco" });
const session = engine.session();
const abort = new AbortController();
for await (const event of session.generate("Explique ARM", { signal: abort.signal })) {
  if (event.type === "token") render(event.text);
}
await engine.dispose();
```

Événements : progress (download/parse/upload/compile), token, done (stats), error ; erreurs typées UnsupportedFormat, InsufficientMemory, DeviceLost, InvalidModel, Cancelled, StorageQuota, BackendUnavailable. Pas d'API publique de debug qui expose des données utilisateur par défaut.

## 6. Backlog produit — user stories et critères d'acceptation

| ID | Priorité | En tant que… je veux… | Critères vérifiables |
|---|---|---|---|
| US-01 | P0 | Dev, compiler sans GPU | cargo test core + CLI CPU ; build sans dépendance GPU/JS ; CI Linux x86_64 et ARM64 |
| US-02 | P0 | Utilisateur, connaître la compatibilité avant chargement | dry-run depuis header ; plan des octets et limites ; erreur avant upload si incompatible |
| US-03 | P0 | Dev, lire des GGUF valides | Fixtures Q1_0 ; offsets/tailles validés ; fichiers tronqués, tailles overflow et types inconnus refusés |
| US-04 | P0 | Dev, calculs fiables | Tests GEMV/Norm/RoPE/SwiGLU/attention vs oracle ; golden logits + tokens ; tests de dimensions limites |
| US-05 | P0 | Utilisateur ARM, générer sans GPU | Bonsai 1.7B complet, ARM64 Linux réel, ≥128 tokens ou EOS, débit et mémoire rapportés |
| US-06 | P0 | Dev, kernels ARM spécialisés | Scalar vs NEON benchmark ; détection features ; fallback sans instruction illégale ; qualité NFR-01/02 |
| US-07 | P0 | Utilisateur, limiter la mémoire | Contexte 512 et 2048 testés ; allocations comptées ; refus explicite si budget inférieur au plan ; pas de fuite sur 10 sessions successives |
| US-08 | P0 | Dev web, inference CPU WASM | Build wasm32 SIMD, test worker mono-thread sans WebGPU ; fallback ou erreur explicite sans SIMD ; tokens streamés |
| US-09 | P0 | Dev web, accélération GPU | Kernels WGSL sans dépendance à shader-f16/subgroups pour voie baseline ; tests adapter limité ; sortie comparable à référence |
| US-10 | P0 | Utilisateur, arrêter le calcul | Abort durant download/prefill/decode ; ressources libérées ; état session documenté ; relance possible |
| US-11 | P0 | Utilisateur, rester hors ligne | Import local GGUF/tokenizer ; après chargement, couper réseau puis générer ; aucun appel serveur |
| US-12 | P0 | Dev, comparer avec les autres runtimes | Harness avec versions, paramètres, JSON/CSV et mesures de charge/prefill/decode/mémoire |
| US-13 | P1 | Utilisateur, réutiliser modèles | Cache persistant et contrôle de suppression ; téléchargement interrompu reprenable si serveur le permet ; hash vérifié |
| US-14 | P1 | Dev, modèles ternaires hybrides | Deltanet conv/scan/recur validés ; Ternary-Bonsai-2 2B complet ; états distincts des couches attention |
| US-15 | P1 | Utilisateur téléphone, économie d'énergie | Mesure native de puissance si disponible ; profils comparés 30 min, pas de surchauffe forcée ; adaptation des threads/chunks |
| US-16 | P1 | Dev Android, SDK natif | AAR/JNI ou CLI de test ARM64 ; OnePlus + appareil modeste réel ; tests d'arrière-plan/annulation |
| US-17 | P1 | Utilisateur, contexte plus long | Cache paginé Q8 vs contigu ; mesure RAM/prefill/débit ; qualité et exactitude du cache validées |
| US-18 | P2 | Dev agents, sessions simultanées | Poids chargés une fois, 2 sessions isolées, limites d'admission mémoire, équité, test absence contamination |
| US-19 | P2 | Dev mobile, backend natif Metal/Vulkan | Benchmark et support API vérifié avant implémentation ; fallback CPU ; résultats sur deux classes de GPU |
| US-20 | P2 | Dev, accélérateurs NPU | Étude de couplage runtime/format par fabricant ; spike uniquement ; aucun engagement de compatibilité universelle |

## 7. Roadmap — sprints indicatifs de deux semaines

Le découpage est indicatif. La [barre automatique](ROADMAP_STATUS.md)
suit les livrables pondérés jusqu'à S6. Les [essais mobiles](../TODO.md#mobile-scaling-experiments)
sont suivis séparément. Les critères de stabilité et de qualité restent ouverts.

Charge indicative d'une petite équipe ; pour un développeur solo prévoir réestimation et découpage, aucune date de sortie garantie. Les sprints se terminent sur preuves, pas sur volume de code.

| Sprint | But et tâches | Démonstration / gate |
|---|---|---|
| S0 (1 semaine de spike) | Geler modèle/hash/licences, installer baselines et kit matériel, exécuter BitGPU et llama.cpp, tester KleidiAI/BitNet sur modèle compatible, établir benchmark et budget, ADR initiaux | Rapport machine réel, protocole, 3 runs min, architecture validée ; stop si pas d'appareils |
| S1 | Workspace Rust, GGUF, reference kernels, frames de test, loader local | US-01/03/04 fixtures vertes ; parsing hostile couvert ; build release |
| S2 | Qwen3 dense, tokenizer, session, sampling baseline, CLI | US-05 en scalaire sur modèle complet ; golden logits et génération |
| S3 | SIMD ARM, packing, tiling prefill, arena + mémoire, annulation | US-06/07/10 ; benchmark scalar vs NEON, budget expliqué |
| S4 | WASM SIMD, worker, SDK TS, import local, démo | US-08/11 ; mobile et desktop sans WebGPU ; taille gzip mesurée |
| S5 | WebGPU, shaders Q1, upload streaming, fallback, buffers bornés | US-09 ; modèle complet navigateur, tests face à BitGPU ; ADR wgpu/JS tranché |
| S6 | Tuning, fusion kernel, profilage, QA, doc et packaging | US-12, NFR-01/07/08/09/11 ; release MVP, gains publiés même si négatifs |
| S7 | Ternary-Bonsai-2 Qwen3.5 hybride, tests de recurrence | US-14 ; qualité des tokens et stabilité des états |
| S8 | Android natif, énergie, stabilité, cache persistant | US-13/15/16 ; 30 min sur deux appareils ; matrice de compatibilité |
| S9 | KV cache Q8 paginé, session reuse, autres tailles | US-17 ; gains mesurés vs contigu, release beta |
| S10+ | iOS, Vulkan/Metal, sessions multiples, INT4/NPU selon données | Go/no-go séparé après mesure ; pas de support promis sans tests réels |

### Jalons go/no-go

- G0 : baseline reproductible et matériel accessible ; budget initial validé.
- G1 : résultat numérique robuste sur un modèle complet en scalaire.
- G2 : ARM spécialisé apporte un gain réel ou justifie une simplification.
- G3 : WebAssembly et WebGPU fonctionnels, budget mesuré ; pas d'optimisation native prématurée.
- G4 : MVP publiable si correctness + stabilité + offline. Le message marketing « plus rapide/léger » requiert des résultats comparatifs NFR-05/06 ; sinon publier les limites honnêtement.
- G5 : Android + hybride avant promesse de compatibilité large ; iOS réel requis avant annoncer iPhone natif.

## 8. Protocole de benchmarks

### Appareils cibles

Les [mesures disponibles](DEVICES.md) couvrent le OnePlus, les GPU Intel
et NVIDIA du PC et les chemins logiciels associés. Il reste à compléter
la couverture des appareils modestes et de Safari.

- Raspberry Pi 4/5 ARM64 ou carte équivalente, 4 Go si disponible.
- Smartphone Android 4–6 Go de génération plus ancienne (à obtenir).
- OnePlus 15 : cible haute performance mobile, pas seul appareil de test.
- Android navigateur sur les deux classes d'appareils ; Safari sur iPhone réel à obtenir.
- PC x86_64 Ubuntu ; RTX 3090 / RTX 5070 Ti mobile en comparaison optionnelle, jamais référence principale.
- VM ARM pour compilation/CI seulement si CPU réel exposé ; pas de conclusion thermique sur VM ou QEMU.

### Scénarios

La [référence S0 sur OnePlus](../research/baseline/README.md) utilise
15 tokens en entrée et 128 en sortie. Elle distingue les mesures CPU
F32 des paires WebGPU INT8. Ce contrôle court complète les scénarios
plus longs et ne permet pas de conclure sur le débit soutenu.

Pour les [conversations et tests de raisonnement](../research/scaling/README.md#conversation-and-task-checks),
figer les jeux de validation, les formats attendus et les règles de notation
avant les essais. Comparer historique rejoué et réutilisation de session
sur des dialogues anonymisés en français et en anglais. Distinguer réponse
correcte, format invalide, troncature et échec de chargement. Séparer
les calculs à réponse directe des calculs avec étapes intermédiaires.

- Modèle exact/révision/hash ; prompt tokens 32, 128, 512, 2048 lorsque supporté ; génération 128 / 256 tokens ; greedy puis sampling identique ; contextes 512, 2048, 4096 si possible.
- Chargement froid et chaud distincts (cache disque), compile et tuning hors decode mais comptés dans le démarrage.
- 3 échauffements + 5 runs mesurés recommandés ; médiane, dispersion et p95 sur un volume d'échantillons suffisant. Pour la tenue thermique, 30 minutes séparées.
- Comparer sur le même appareil, version OS/browser, mode alimentation, nombre threads, prompt IDs, sampling, précision d'activation, précision/cache et taille de fenêtre ; noter température ambiante, charge initiale et tâches concurrentes si disponibles.
- Mesurer TTFT, prefill tok/s, decode tok/s, temps par token, pic RSS natif, allocations GPU, modèle chargé, taille du runtime, énergie par token (joules/token), stabilité, correctness.
- Puissance : outils OS/compteurs matériels ou wattmètre externe ; signaler mesure système entière vs CPU seul, méthode et incertitude. Ne pas estimer joules/token à partir d'un nombre de threads ni inventer d'énergie navigateur.
- Rapporter honnêtement les échecs (OOM, feature non disponible, format différent, throttling), ne pas exclure des appareils pour fabriquer une moyenne favorable.
- BitGPU en navigateur avec même GGUF ; llama.cpp pour CPU natif et formats qu'il accepte ; BitNet.cpp uniquement lorsque modèle et quantization réellement comparables. Si formats/poids diffèrent, rapporter comparaison de capacité et qualité, pas de speedup strict.

Format résultat : device_id, hardware, OS, browser, git_sha, model_sha, backend, kernel_variant, threads, prompt_tokens, output_tokens, context, kv_dtype, activation_dtype, cold_load_ms, ttft_ms, prefill_tps, decode_tps, rss_peak_bytes, gpu_alloc_peak_bytes, joules_per_token, valid_quality, error, notes.

## 9. Références techniques — lecture obligatoire et travaux à extraire

Références GitHub consultées pour le cadrage : BitGPU (code moteur, shaders et docs), README de BitNet, KleidiAI, llama.cpp, wgpu, Candle, WebLLM et LiteRT. Les liens de documentation et articles ci-dessous sont des lectures complémentaires ; S0 doit figer les commits et vérifier les résultats/licences avant réutilisation.

| Priorité | Référence | Ce qu'il faut étudier / produire |
|---|---|---|
| R0 | [stfurkan/bitgpu](https://github.com/stfurkan/bitgpu) | Baseline WebGPU. Inventaire des kernels, dispatches, buffers et limites ; comparer sur même modèle. MIT du runtime, licences poids séparées |
| R0 | [BitGPU moteur](https://github.com/stfurkan/bitgpu/blob/main/src/engine.ts), [runtime](https://github.com/stfurkan/bitgpu/blob/main/src/runtime.ts), [loader](https://github.com/stfurkan/bitgpu/blob/main/src/loader.ts) | Scratch arena déjà présente ; croissance KV par copie ; soumission GPU, upload en streaming, paths de cache ; ne pas réimplémenter naïvement |
| R0 | [BitGPU popcount](https://github.com/stfurkan/bitgpu/blob/main/shaders/matmul_pop.wgsl), [prefill](https://github.com/stfurkan/bitgpu/blob/main/shaders/matmul_pop_rows.wgsl), [quantification](https://github.com/stfurkan/bitgpu/blob/main/shaders/quant_planes.wgsl), [guide](https://github.com/stfurkan/bitgpu/blob/main/docs/engine.md) | Calcul entier bit planes + scales, auto-tune, garde-fous qualité ; matrice de variantes CPU/WebGPU |
| R0 | [Microsoft BitNet](https://github.com/microsoft/BitNet), [rapport](https://arxiv.org/abs/2502.11880) | Inference CPU très basse précision, packing, LUT, optimisations ARM ; revalider formats et gains, pas de transfert direct vers Bonsai |
| R0 | [Arm KleidiAI](https://github.com/ARM-software/kleidiai), [guide int4](https://github.com/ARM-software/kleidiai/blob/main/docs/matmul_qsi4cx/README.md) | Microkernels autonomes, tiling/stats, packing, NEON dotprod/i8mm ; benchmark et décider si FFI rentable |
| R0 | [llama.cpp](https://github.com/ggml-org/llama.cpp), [ggml](https://github.com/ggml-org/ggml) | Parser GGUF, kernels CPU, gestion des backends, référence logits et bench ; valider limites par format |
| R0 | [wgpu](https://github.com/gfx-rs/wgpu), [WebGPU](https://www.w3.org/TR/webgpu/), [limites WebGPU](https://developer.mozilla.org/en-US/docs/Web/API/GPUSupportedLimits) | Features optionnelles, binding limits, compilation, erreurs GPU ; ADR backend Rust vs pont JS |
| R0 | [Rust core::arch](https://doc.rust-lang.org/core/arch/), [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen), [WebAssembly SIMD](https://github.com/WebAssembly/simd) | Intrinsics, detection features, ABI WASM, SIMD ; ne pas appeler intrinsics non détectés |
| R1 | [Candle](https://github.com/huggingface/candle) | Patterns Rust, tenseurs, WASM ; inspiration d'API, pas de dépendance générale par défaut |
| R1 | [WebLLM](https://github.com/mlc-ai/web-llm), [article](https://arxiv.org/abs/2412.15803) | Browser, workers, streaming, allocations et cache ; comparer si modèle compatible |
| R1 | [LiteRT](https://github.com/google-ai-edge/LiteRT) | Stratégie CPU/GPU/NPU native et mobile ; délégation optionnelle si un format est compatible |
| R1 | [PagedAttention](https://arxiv.org/abs/2309.06180), [FlashAttention](https://arxiv.org/abs/2205.14135) | Concepts de pagination et calcul IO-aware ; mesurer trade-off batch=1, attention causale, metadata et fragmentation |
| R1 | [StreamingLLM](https://arxiv.org/abs/2309.17453) | Fenêtre glissante et attention sinks ; mode lossy explicite, pas activé par défaut |
| R1 | [Cross-origin isolation](https://developer.mozilla.org/en-US/docs/Web/API/Window/crossOriginIsolated) | SharedArrayBuffer, threading WASM et contraintes de sécurité Web ; variante mono-thread |
| R2 | [Android Thermal API](https://developer.android.com/games/optimize/adpf/thermal), [Metal](https://developer.apple.com/metal/), [Vulkan](https://www.vulkan.org/) | Profilage/thermique, backend natif, compatibilité des drivers ; spikes à planifier |

### Recherche ciblée / livrables

Pour chaque R0, produire une fiche courte : architecture, commit, licence, code à lire, invariant numérique, mesures rapportées, hypothèses non reproduites, idée réutilisable, risque et expérience discriminante. Aucun benchmark publié par l'auteur ne vaut benchmark indépendant.

## 10. Sécurité, code et distribution

- Rust stable, workspace Cargo, feature flags minimales ; lockfile commité pour CLI ; formatter, Clippy, tests, audit des dépendances et licences.
- Conventions : snake_case pour fonctions/fichiers, PascalCase pour types, noyaux nommés op_dtype_arch_variant ; aucune ambiguïté sur octets / éléments / bits ni endianness.
- Unsafe seulement avec contrat de sécurité documenté ; fuzz parser et conversions, tests unitaires/différentiels et tests de concurrence. Pas d'arithmétique d'offset non vérifiée.
- Bornes sur métadonnées, dimensions, nombres de tenseurs, tailles, contextes et allocation globale. Les poids sont des données, jamais du code exécutable.
- Pas de télémétrie par défaut, pas d'envoi de prompt ; réseau limité aux ressources explicitement choisies.
- Le PO a choisi la [licence MIT](../LICENSE) le 29 décembre 2026 pour le code et la documentation de TacosGPU. Maintenir [l’inventaire SPDX](LICENSING.md) et les [mentions tierces](../THIRD_PARTY_NOTICES). Les poids, tokenizers et jeux de données externes conservent leurs propres licences.
- Suivre le [guide de contribution](../CONTRIBUTING.md) et le
  [code de conduite](../CODE_OF_CONDUCT.md). Travailler sur
  `feature/<task-id>-<feature-name>` et utiliser une branche
  `correction/<task-id>-<feature-name>/pr-<id>` pour une revue refusée
  ou une validation en échec. Joindre les preuves des tests et expliciter
  tout changement numérique. Aucun commit direct sur `main`.

## 11. Definition of Done

Chaque story livrée comporte code, tests, vérification des erreurs, doc d'utilisation, revue des ressources et mesure si une promesse de performance est faite. CI verte ; pas d'unsafe nouveau sans justification ; pas de régression qualité ; artefacts reproductibles ; README avec appareils testés, limitations et matrice support. Les tests GPU et téléphone réels ne sont jamais remplacés par des mocks.

## 12. Risques, arbitrages et décisions ouvertes

| Risque | Réponse |
|---|---|
| ARM/GPU mobile très hétérogènes | Runtime capabilities, fallback CPU, profils et appareil modeste réel |
| BitGPU déjà très optimisé | Benchmark avant réécriture ; cibler mémoire, ARM natif et efficacité soutenue, non nombre de LOC |
| Format 1-bit incompatible avec certaines baselines | Support strict par version ; comparer seulement poids identiques |
| Wasm + wgpu trop lourd | Mesure bundle S0/S5 ; backend JS WGSL mince si nécessaire |
| OOM / chauffe / système tue l'app | Admission mémoire, chunking, annulation, mode Eco, pas de boucle infinie |
| Confusion petite quantification = meilleure qualité | Corpus gelé + tests tâches ; baseline INT4 si meilleur compromis |
| Accès réel à iPhone/Pi indisponible | Bloquer le label de compatibilité, réestimer les jalons |
| Ambition trop large | Une architecture, un modèle, deux backends initiaux ; élargissement conditionnel |
| Produit mobile et web maintenus en double | Core partagé, interfaces minces ; tests inter-backends |

Le PO doit encore confirmer la disponibilité des appareils de test (notamment le smartphone de 4 Go et l’iPhone), la priorité entre Android et Safari après le MVP, le budget de développement et le délai cible.

**Prochaines validations.** Reprendre A01 sur un appareil ARM64 physique
de 4 Go. Étendre la référence commune à des entrées plus longues
et à des comparaisons de même précision. Vérifier le fichier HTML hors ligne sur
Android, l'annulation, la reprise et la stabilité thermique. Documenter
séparément les cas de refus et les limites matérielles. Voir les
[critères encore ouverts](DEVICES.md#remaining-evidence).
