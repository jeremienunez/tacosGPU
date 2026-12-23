# TacosGPU · Quelles optimisations essayer sur ARM et dans le navigateur ?

Étude du 23 décembre 2026 · [édition LaTeX et PDF](paper/) ·
[protocole et reproduction](README.md) ·
[publications et code examinés](SOURCES.md) · [données](data/)

## Décision proposée

**Prototyper une table de sommes F32 par bloc Q1_0 de 128 colonnes.**
Elle occupe **16 Kio actifs** et fonctionne directement sur les poids compactés.
Sur les deux machines ARM de la campagne principale, la projection carrée de
2 048 colonnes coûte 0,178 et 0,237 ms, contre 2,741 et 2,613 ms avec le scalaire
actuel. Le test Chrome a utilisé WebAssembly sur processeur x86-64.
La seconde priorité est de réduire le cache de clés et valeurs (KV) sans
dépasser les seuils de divergence du [cahier des charges](../../docs/PO.md).

**Tester le cache Q8 par groupes de 16 valeurs.** À 512 positions, il
demande **31,5 Mio** contre 56 Mio en FP16, échelles comprises. C'est le plus
petit cache testé qui respecte les deux seuils agrégés sur la sélection
puis sur deux autres textes. Sur les textes de contrôle, un seul désaccord de plus
suffirait à manquer le seuil. Conserver FP16 comme référence et mesurer aussi le
groupe de 8 (35 Mio) lors du prochain essai indépendant.

Cette étude mesure des projections isolées et compare des distributions de
sortie sur un modèle réel en simulation numérique. Elle ne donne aucun débit
de génération, gain de batterie ou classement face à BitGPU ou llama.cpp.
Aucune modification du moteur Rust n'est activée par ce travail.

## 1. Pourquoi une table de 16 Kio suffit

Dans [Q1Matrix](../../crates/tacosgpu-core/src/q1.rs), le bloc de 18 octets
contient une échelle FP16 puis 128 signes. Pour la ligne $r$, on calcule

$$
y_r=\sum_b d_{rb}\sum_{i=0}^{127}(2s_{rbi}-1)x_{128b+i}.
$$

Une même activation sert à toutes les lignes. Pour un groupe de $g$ composantes,
une table contient les $2^g$ sommes signées possibles. Pour chaque entrée $u$
au niveau $j$, on place $u-x_j$ et $u+x_j$ aux indices qui diffèrent par le
bit $j$. L'octet des signes devient directement un indice pour $g=8$.

| Variante | Sommes lues par bloc | Taille de table active | Construction |
|---|---:|---:|---|
| LUT4 sur 512 colonnes | 32 | 8 Kio | Une fois par tranche de 512 |
| LUT8 sur 2 048 colonnes | 16 | 256 Kio | Une fois par vecteur |
| LUT8 sur 6 144 colonnes | 16 | 768 Kio | Une fois par vecteur |
| **LUT8 sur 128 colonnes** | **16** | **16 Kio** | Une fois par bloc de colonnes |
| LUT8 sur 128 colonnes, panneaux de 1 024 lignes | 16 | 16 Kio | À refaire à chaque panneau |

La taille vaut $4(K_t/g)2^g$ octets pour une tranche de $K_t$ colonnes.
Dans la dernière variante, le parcours de la grande matrice de sortie reste
dans un panneau de 288 Kio de poids au lieu de sauter sur toute la matrice
de 41,66 Mio à chaque passage. Le banc de mesure réserve les tableaux de
toutes les variantes pour les comparer. Les 16 Kio correspondent aux entrées
réellement utilisées par cette méthode. Mesurer son pic mémoire séparément.

**Seuil arithmétique.** Pour $M$ lignes et $K$ colonnes, construire les tables
coûte $2(2^g-1)K/g$ additions ou soustractions. L'accumulation prend environ
$MK/g$ additions. À coûts unitaires égaux, passer de 4 à 8 économise
$MK/8$ additions mais en demande $56{,}25K$ de plus à la construction.
Le point d'équilibre vaut donc **450 lignes**. Cette prédiction exclut les
caches, les chargements, le décodage et la reconstruction par panneau.
Elle explique le changement de régime, sans fixer un seuil matériel.
À 16 lignes, LUT4 prend 5,79 µs sur le V3 contre 14,00 µs pour LUT8 par bloc.
Les mesures ne situent pas encore le seuil exact entre 16 et 1 024 lignes.

## 2. Mesures sur trois environnements

Chaque méthode traite les mêmes signes, échelles et activations au cours d'un
même tour. Les trois tours de chauffe précèdent 16 tours de mesure, dont
l'ordre alterne par rotation. La construction des tables, le calcul et les
contrôles de valeurs finies entrent dans le chronométrage. La validation
initiale de la matrice et les allocations de départ restent hors mesure.
Les lignes suivantes concernent uniquement la forme **2 048 × 2 048**.

| Exécution et hôte | Scalaire actuel | LUT8 par bloc | Rapport apparié médian | Intervalle bootstrap 95 % |
|---|---:|---:|---:|---:|
| [A](https://github.com/jeremienunez/tacosGPU/actions/runs/51392661991) · ARM Neoverse-V3 | 2,741 ms | 0,178 ms | 15,38× | 15,33–15,39 |
| [B](https://github.com/jeremienunez/tacosGPU/actions/runs/51393436233) · ARM Neoverse-N2 | 2,613 ms | 0,237 ms | 11,02× | 10,99–11,06 |
| A · Chrome, Xeon 6975P-C | 2,363 ms | 0,256 ms | 9,27× | 9,00–9,45 |
| B · Chrome, EPYC 7763 | 3,963 ms | 0,350 ms | 11,34× | 10,93–11,70 |
| A · Linux natif, Xeon 8370C | 4,739 ms | 0,245 ms | 19,34× | 19,22–19,38 |
| B · Linux natif, EPYC 9V74 | 3,362 ms | 0,190 ms | 17,66× | 17,61–17,75 |

Les rapports sont les médianes de $t_{scalaire}/t_{variante}$ par tour.
Les intervalles rééchantillonnent 10 000 fois les tours complets. Ils décrivent
la dispersion interne d'une exécution chaude. Ni l'autocorrélation, ni les
différences entre appareils, ni les chutes de fréquence sur téléphone ne sont
couvertes. Les entrées répétées peuvent rester en cache. La résolution du
chronomètre Chrome limite l'interprétation de petits écarts.

**Contre-exemple.** Pour la tête de sortie (151 669 × 2 048), en A sous
Chrome, LUT8 par bloc prend 41,30 ms, le panneau de 1 024 lignes 22,60 ms et
la table complète 19,90 ms. En B les résultats respectifs sont 28,60,
28,25 et 29,45 ms. Une spécialisation basée sur A seul aurait donc choisi
une table seize fois plus grande pour un bénéfice qui disparaît en B.

### Choix sous contrainte

[dispatch.py](dispatch.py) énumère $8^5=32\,768$ politiques possibles.
Les cinq formes représentent Q/O, K/V, gate/up, down et la sortie. Leur
multiplicité est $(56,56,56,28,1)$. Le coût est la somme pondérée des
médianes de projection. Pour chaque budget, le script cherche la règle
dont le pire surcoût est le plus faible entre les trois environnements A.

$$
C_d(\pi)=\sum_j n_j t_{dj,\pi(j)},\qquad
\pi^*=\arg\min_\pi\max_d \frac{C_d(\pi)}{\sum_j n_j\min_a t_{dja}}.
$$

Le dénominateur donne au comparateur le meilleur noyau de chaque forme,
sans limite de table. Avec 16 Kio, il reste 7 776 choix admissibles.
La solution est LUT8 par bloc sur les quatre premières formes, puis LUT8
par panneaux de 1 024 lignes en sortie. Porter le budget à 768 Kio ne
change pas cette solution. Les résultats B servent à un contrôle rétrospectif
sur d'autres hôtes. La règle a été construite après observation des deux séries.

| Stratégie | Surcoût maximal sur A | Surcoût maximal sur B |
|---|---:|---:|
| Tables limitées à 8 Kio | 88,9 % | 105,0 % |
| Tables limitées à 16 Kio | **3,98 %** | **2,11 %** |
| Tables limitées à 768 Kio | 3,98 % | 2,11 % |

[Calcul détaillé](data/policies.csv). Cette somme ignore l'attention, les
normalisations, les caches froids, le partage de tables entre Q/K/V et le coût
du pilote. Par exemple, avec une fraction initiale de 80 % du temps accélérée
11 fois, la loi d'Amdahl donne $1/(0{,}2+0{,}8/11)=3{,}67$.
La fraction de 80 % est une hypothèse illustrative.

## 3. Ce que changent les arrondis

Sur les six formes synthétiques, le banc contrôle jusqu'à 33 lignes de chaque
forme contre une accumulation F64 des poids décodés. Le plus grand
$|y-y_{64}|/\sum_i|w_i x_i|$ relevé vaut $2{,}87\times10^{-7}$ au plus.
Cette normalisation évite un rapport instable près d'une annulation.

La [relecture Rust](replay.rs) utilise ensuite les entrées F32 de la dernière
position du premier document, sur les **197 matrices réelles** des 28 couches et
de la sortie. Sur les [725 109 composantes](data/probe512.json), le pire écart
relatif L2 par projection face à NumPy F32 vaut $1{,}754\times10^{-6}$ pour
le scalaire et $5{,}235\times10^{-7}$ pour LUT8. La variante par panneaux
donne les mêmes vecteurs que LUT8 sur ces entrées. Les quatre variantes désignent le token
409 à la sortie. Chaque projection reçoit à nouveau l'activation de référence.
L'accumulation des erreurs entre couches du futur moteur Rust reste à tester.

**Risque avant intégration.** Pour une échelle nulle et huit activations au
maximum fini de F32, multiplier chaque activation par zéro donne zéro. Une
somme précalculée peut déborder avant la multiplication par zéro. Le
[test de régression](test_lab.py) reproduit ce cas. Prévoir un retour au
scalaire pour les amplitudes extrêmes et tester les échelles signées, les
sous-normaux et les quasi-égalités. L'associativité réelle ne garantit
aucune identité bit à bit en virgule flottante.

## 4. Le cache KV peut absorber presque tout le budget

Les dimensions du [modèle vérifié](SOURCES.md) donnent 1 719 904 256
coefficients Q1_0. Le tenseur de sortie partage les poids du dictionnaire.
Les 28 blocs utilisent une largeur de 2 048, une dimension intermédiaire de
6 144 et 8 têtes KV de dimension 128. Avec les poids de normalisation F32,
les tenseurs représentent 242 357 152 octets, soit **231,13 Mio**. Le
fichier de 248 302 272 octets contient aussi l'en-tête et le vocabulaire.

Par position, $2\times28\times8\times128=57\,344$ valeurs sont stockées.
Pour $S$ positions, $b$ bits par valeur et une échelle FP16 par groupe de
$G$ éléments, le volume compact idéal est

$$
B_{KV}(S)=57\,344 S\left(\frac b8+\frac{2}{G}\right).
$$

Le calcul suppose des groupes divisant 128, sans padding ni index de page.
En FP16, multiplier directement par deux octets. Pour protéger $p$ positions,
remplacer ces positions par leur volume FP16. En précision mixte, additionner
le coût des deux moitiés. Une échelle F32 pour 32 valeurs Q8, comme dans le
shader BitGPU examiné, coûte autant qu'une échelle FP16 pour 16 valeurs Q8.

| Cache | 512 positions | 2 048 | 4 096 | Première longueur où le cache pèse au moins les poids |
|---|---:|---:|---:|---:|
| FP32 | 112 Mio | 448 Mio | 896 Mio | 1 057 |
| FP16 | 56 Mio | 224 Mio | 448 Mio | 2 114 |
| Q8, groupe 32 | 29,75 Mio | 119 Mio | 238 Mio | 3 978 |
| Q8, groupe 16 | 31,5 Mio | 126 Mio | 252 Mio | 3 757 |
| Q8, groupe 8 | 35 Mio | 140 Mio | 280 Mio | 3 382 |
| Q8, groupe 4 | 42 Mio | 168 Mio | 336 Mio | 2 818 |
| K16/V8 ou K8/V16, groupe 32 | 42,875 Mio | 171,5 Mio | 343 Mio | 2 761 |
| K8/V4, groupe 32 | 22,75 Mio | 91 Mio | 182 Mio | 5 202 |
| Q4, groupe 32 | 15,75 Mio | 63 Mio | 126 Mio | 7 514 |

**Contrainte NFR-03.** Avec 25 % des octets de tenseurs, le budget de travail
à 512 positions est de 57,78 Mio. Après un cache FP16 il reste **1,78 Mio**
pour les activations, les logits, les tables et le reste. Un seul vecteur
de logits F32 de 151 669 valeurs consomme déjà 0,58 Mio. La conformité reste
à mesurer en incluant les allocations réelles, les pages et les copies du
chargement. [Volumes détaillés](data/memory.csv).

**Condition de rentabilité.** Pour un débit mémoire effectif $B$ et $r$
lectures du cache, le temps de transfert d'un passage qui relit les poids et
le cache vaut $(W+rB_{KV})/B$. On suppose que les deux têtes de requête
partagent chaque tête KV pour $r=1$. Un parcours indépendant sans réutilisation
correspond à $r=2$. À 10 Go/s hypothétiques et $r=1$, passer de FP16 à Q8/32
économise 2,75 ms de transfert à 512 positions. La conversion peut effacer ce
bénéfice si elle ajoute autant de temps non masqué. À 4 096 positions,
le budget passe à 22,02 ms. Les résultats se divisent par deux à 20 Go/s.
Ce scénario simplifié exclut les caches matériels, le recouvrement, les écritures
et les autres opérateurs.

## 5. Qualité sur les vrais poids

La sonde NumPy lit le GGUF identifié par SHA-256, calcule 28 couches Qwen3
avec YaRN, GQA causale et SwiGLU, puis compare les distributions sur les
151 669 entrées à chaque position imposée. Le contrôle utilise les **mêmes
poids Q1_0** avec activations et cache F32. Les chemins quantifiés arrondissent,
saturent et déquantifient avant calcul. Le premier choix est l'argmax des
logits bruts. La divergence moyenne en nats est $D_{KL}(P_{32}\parallel P)$
à température 1. La [sonde](model_probe.py) agrège les partitions de la tête
de sortie par blocs avec une renormalisation stable.

**Résultat trompeur à petite échelle.** Sur [quatre suites artificielles
de 128 positions](https://github.com/jeremienunez/tacosGPU/actions/runs/51392579305),
Q8/32 conserve les 512 premiers choix. Sur [deux textes distincts de 512
positions](https://github.com/jeremienunez/tacosGPU/actions/runs/51393436160),
il en change 19 sur 1 024. La longueur et le contenu changent ensemble.
Impossible d'attribuer l'écart à la seule longueur.

| Variante, groupes de 32 | Accords / 1 024 | Accord | KL moyenne | KL p95 |
|---|---:|---:|---:|---:|
| KV FP16 | 1 024 | 100 % | 0,00000017 | 0,00000048 |
| KV Q8 | 1 005 | 98,14 % | 0,001552 | 0,005016 |
| KV Q8, première position FP16 | 1 002 | 97,85 % | 0,001455 | 0,004712 |
| KV Q8, huit premières FP16 | 1 002 | 97,85 % | 0,001412 | 0,004655 |
| K8/V4 | 966 | 94,34 % | 0,009481 | 0,028094 |
| K8/V4, huit premières FP16 | 968 | 94,53 % | 0,008231 | 0,026623 |
| KV Q4 | 789 | 77,05 % | 0,188198 | 0,609021 |
| Activations A8, KV F32 | 1 009 | 98,54 % | 0,000381 | 0,001088 |
| A8 et KV Q8, huit premières FP16 | 1 004 | 98,05 % | 0,001707 | 0,005360 |

La cible interne cumule un accord d'au moins 98,5 % et une KL moyenne
d'au plus 0,002. Elle exige 1 009 accords sur 1 024. A8 seul est exactement
au nombre minimal. Un résultat sur un seul des deux critères ne suffit pas.
[Résultats courts](data/probe128.json) et [longs](data/probe512.json).

### Effet de la taille des groupes

La [règle de sélection](criteria.md) a été enregistrée avant la nouvelle
[campagne](https://github.com/jeremienunez/tacosGPU/actions/runs/51394689722).
Choisir le cache le plus léger qui passe les deux seuils sur PO et FORMAT,
puis garder la même variante pour BDD et le fichier Rust q1.rs. Chaque colonne
d'accord est calculée sur 1 024 positions. Aucun poids n’a été modifié.

| Variante | Mio à 512 | Accord sélection | KL sélection | Accord contrôle | KL contrôle |
|---|---:|---:|---:|---:|---:|
| KV FP16 | 56 | 100 % | 0,00000017 | 100 % | 0,00000017 |
| Q8/32 | 29,75 | 98,14 % | 0,001552 | 98,24 % | 0,001224 |
| **Q8/16** | **31,5** | **98,63 %** | **0,000887** | **98,54 %** | **0,000676** |
| Q8/8 | 35 | 99,41 % | 0,000473 | 99,41 % | 0,000371 |
| Q8/4 | 42 | 99,61 % | 0,000146 | 99,61 % | 0,000111 |
| K16/V8 | 42,875 | 99,71 % | 0,000024 | 99,61 % | 0,000022 |
| K8/V16 | 42,875 | 98,14 % | 0,001448 | 97,85 % | 0,001159 |

**Décision à vérifier.** Q8/16 libère 24,5 Mio, soit 43,75 % du cache FP16.
Sur les deux documents de [sélection](data/refine.json), il obtient 503 et
507 accords sur 512. Sur les deux textes de [contrôle](data/holdout.json),
il obtient 504 et 505. Les scores de 503 et 504 sont individuellement sous
la cible. Avec 1 009 accords au total sur le contrôle, une divergence de plus
ferait échouer le critère agrégé. La KL maximale atteint 0,02875.
La variante Q8/8 réduit le nombre de différences de 15 à 6 pour 3,5 Mio
supplémentaires, mais son pire cas de KL monte à 0,05019. Tester les queues
de distribution et le dialogue libre avant d'arrêter un profil par défaut.

**Observation à volume égal.** K16/V8 présente une KL moyenne environ
53 fois plus faible que K8/V16 sur le contrôle. Si la mémoire le permet,
tester d'abord la protection des clés. Sur un matériel qui traite mal les
échelles FP16, un gain de place peut coexister avec une hausse du coût CPU.
À 512 tokens, le temps de transfert théoriquement économisé par Q8/16 ne
vaut que 2,57 ms dans le scénario à 10 Go/s. Il faut mesurer le décodage
de ces groupes avant de statuer sur la vitesse.

Les échantillons sont des positions corrélées au sein de peu de textes.
Une segmentation déterministe par plus long préfixe du vocabulaire fixe les
IDs. Le tokenizer BPE officiel, le format de conversation, le décodage libre
et une comparaison indépendante des logits avec llama.cpp restent à valider.
Cette sonde ne clôt ni G01 ni les scénarios de qualité en inférence complète.

## 6. Stress numérique de l'attention

[attention.py](attention.py) évalue 288 cas, chacun avec deux requêtes
partageant une tête KV, soit 576 sorties par méthode. Les contextes valent
128, 513, 2 048 ou 4 097. Les trois profils utilisent les mêmes 24 graines
par longueur. Le deuxième amplifie quatre dimensions de K d'un facteur 16,
le troisième une ligne de V sur 41 du même facteur, puis chacun rétablit
la moyenne quadratique. L'objectif est d'isoler les valeurs extrêmes.

Pour un bloc de scores $s$, le softmax en ligne met à jour le maximum $m$,
la somme $z$ et la somme vectorielle pondérée $u$. On initialise à
$(-\infty,0,0)$ et renvoie $u/z$ après le dernier bloc.

$$
m'=\max(m,\max s),\quad a=e^{m-m'},\quad p=e^{s-m'},\quad
z'=az+\sum_i p_i,\quad u'=au+pV.
$$

Avec des blocs de 32 ou 128, le plus grand écart relatif L2 face à la
référence dense F64 est de $5{,}06\times10^{-7}$ sur ces données sans
quantification. Un cas adversarial supplémentaire multiplie la dernière
clé par 1 000. L'écart absolu atteint alors $2{,}22\times10^{-5}$.
À scores F32 identiques, l'écart imputable au softmax en ligne retombe
sous $3{,}2\times10^{-7}$ sur cette machine. Le principal écart provient
donc du produit scalaire. Le test vérifie les deux effets séparément.

| Contexte 2 048, erreur L2 relative médiane | Normal | Canaux K extrêmes | Pics de V |
|---|---:|---:|---:|
| FP16 | 0,031 % | 0,033 % | 0,031 % |
| Q8 symétrique par token | 0,761 % | 1,631 % | 0,761 % |
| Q8 asymétrique, K et V par token | 0,652 % | 0,931 % | 0,642 % |
| Q8 asymétrique, K par canal, V par token | 0,649 % | 0,619 % | 0,608 % |
| Q4 symétrique par token | 13,467 % | 22,803 % | 13,446 % |
| Q2 asymétrique, K par canal, V par token | 57,831 % | 53,747 % | 56,044 % |

Cette erreur locale diffère de la divergence KL du modèle. À quantificateur
asymétrique et coût égaux (deux paramètres FP16 par groupe de 32), changer
uniquement l'axe des clés réduit l'erreur médiane de 0,931 à 0,619 % sur les
canaux extrêmes à 2 048 positions. Sur les quatre longueurs de ce profil,
la réduction va de 29,6 à 38,2 %. Sur des données normales à 2 048 positions,
le bénéfice tombe sous 1 %. Les groupes temporels incomplets restent FP16.
La simulation utilise uniquement la requête finale, sans accès futur.
[Mesures, distributions et p95](data/attention.csv).

## 7. Prochains essais

1. **TG-001 puis TG-008.** Relier le lecteur GGUF aux vues validées. Essayer
   une table de 16 Kio fournie par l'appelant, avec comparaison différentielle,
   repli scalaire sûr et contrôle des limites numériques. Mesurer aussi
   la réutilisation de la table entre Q/K/V et entre gate/up.
2. **TG-009 et TG-015.** Tester la lecture partagée des deux têtes de requête
   avec un KV compact, sans expansion persistante. Inclure les échelles, le
   suffixe, les allocations temporaires et le coût de déquantification.
3. **TG-010 et TG-012.** Refaire la mesure sur Android de 4 à 6 Go en natif
   et dans un worker Chrome. Pour chaque configuration, vérifier 1, 2 et 4
   threads, chauffe, premier token, médiane, p95, pic mémoire, 30 minutes
   sous charge et énergie si observable. Comparer à llama.cpp et BitGPU
   pour les mêmes poids, cache, IDs et qualité. Écarter une variante si le
   gain disparaît après chauffe ou si la qualité se dégrade.
