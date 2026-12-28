# Sélection du noyau d’attention par famille de GPU

Le [mode expérimental](README.md#sélection-expérimentale-par-famille-webgpu)
teste une hypothèse simple. Sur un adaptateur matériel Intel Xe-LPG
ou Qualcomm Adreno 8xx, deux têtes partagent les lectures du cache
KV pendant le décodage. Sur la RTX, le noyau d’origine reste actif.
Une étiquette de famille ne permet pas de reconnaître chaque puce.
Le profil de projection du téléphone reste une option indépendante.

Le test enchaîne deux opérations. On vérifie d’abord les réponses du
worker non modifié. On compare ensuite le choix du sélecteur au choix
opposé dans le même worker de mesure, sur les mêmes buffers. BitGPU
sert de témoin externe. Les deux approches TacosGPU rendent toujours
les mêmes identifiants sur le même GPU dans ces essais.

## Débit de décodage en tokens par seconde

Les cinq entrées proviennent du même corpus sur les trois appareils.
Chaque réponse comporte 128 tokens. La colonne « Face au choix opposé »
mesure le bénéfice du choix de noyau à l’intérieur de TacosGPU.
L’écart face à BitGPU concerne les moteurs complets.

| GPU | Entrée | Tokens | Stratégie | Choix opposé | BitGPU | Face à BitGPU | Face au choix opposé |
|---|---|---:|---:|---:|---:|---:|---:|
| Intel Xe-LPG | Récit français | 38 | 141,90 | 140,05 | 96,38 | +46,99 % | +2,14 % |
| Intel Xe-LPG | Code Python | 82 | 138,18 | 133,14 | 91,82 | +50,22 % | +4,29 % |
| Intel Xe-LPG | Données JSON | 223 | 123,61 | 118,05 | 87,47 | +38,94 % | +4,91 % |
| Intel Xe-LPG | Carnet en anglais | 323 | 115,41 | 108,06 | 86,65 | +33,05 % | +7,61 % |
| Intel Xe-LPG | Suite numérique | 128 | 134,65 | 127,95 | 89,78 | +49,47 % | +5,08 % |
| RTX 5070 Ti Laptop | Récit français | 38 | 517,31 | 517,10 | 432,71 | Sortie différente | +1,99 % |
| RTX 5070 Ti Laptop | Code Python | 82 | 517,73 | 505,37 | 400,13 | +22,38 % | +0,86 % |
| RTX 5070 Ti Laptop | Données JSON | 223 | 496,48 | 508,41 | 412,74 | +24,67 % | -3,34 % |
| RTX 5070 Ti Laptop | Carnet en anglais | 323 | 482,71 | 478,88 | 388,62 | +26,46 % | +4,26 % |
| RTX 5070 Ti Laptop | Suite numérique | 128 | 502,77 | 505,37 | 416,53 | +22,99 % | -3,01 % |
| OnePlus · Adreno 840 | Récit français | 38 | 124,14 | 125,87 | 102,36 | +21,24 % | -1,23 % |
| OnePlus · Adreno 840 | Code Python | 82 | 121,82 | 123,19 | 98,96 | +23,22 % | -1,02 % |
| OnePlus · Adreno 840 | Données JSON | 223 | 114,33 | 114,49 | 93,65 | +21,80 % | -0,21 % |
| OnePlus · Adreno 840 | Carnet en anglais | 323 | 109,00 | 109,07 | 89,65 | +21,59 % | -0,02 % |
| OnePlus · Adreno 840 | Suite numérique | 128 | 119,48 | 120,23 | 96,81 | +23,49 % | -0,77 % |

Les pourcentages utilisent des tours appariés par entrée. Le tableau
donne les médianes de trois lancements sur chaque GPU du PC et d’un
lancement sur le OnePlus. Les résultats détaillés figurent dans les
[sessions](profile/architecture-sessions.csv) et la [validation](../../icm/runs/s6-architecture-policy/03-validation.md).
Les [empreintes](profile/architecture-traces.csv) identifient chaque
entrée et la sortie native attendue. Le rapport local contient les
outils de reproduction et les temps par requête.

## Lecture des résultats

- Intel Xe-LPG est le seul des trois GPU où le partage dans le même
  worker augmente le débit médian sur les cinq entrées.
- Sur le OnePlus, le partage perd entre 0,02 et 1,23 % selon le prompt.
  Ce petit écart va dans le sens opposé au [test avec des workers
  distincts](PARTAGE.fr.md). Une seule session et une seule puce
  ne justifient pas de l’activer pour toute la famille Adreno.
- Sur RTX, les variations liées au partage changent de signe selon
  le prompt. Le récit français s’écarte de la référence CPU au token
  45 dans les deux modes. Sur cette entrée, la [ligne complète des
  scores](profile/architecture-scores.csv) est identique avec et sans
  partage. En passant de seize à quatre voies pour les projections
  du décodage, le token gagnant devient 822 au lieu de 1187.

Le bilan commun exclut le récit français sur les trois appareils.
Les quatre autres entrées se reproduisent intégralement. Les relevés
de la seconde campagne RTX à quatre voies sont séparés du bilan initial.
Le sélecteur reste optionnel et le moteur standard reste inchangé.

## Vérification RTX à quatre voies

Les 159 réponses de la [seconde campagne](profile/architecture-rtx4.csv)
reproduisent tous les identifiants natifs. Sur les cinq entrées, la
médiane des débits par prompt est de 408,89 tok/s contre 394,53 pour
BitGPU, avec 5,94 % d’avance médiane appariée. Sur les quatre entrées
identiques aux deux profils RTX, le débit baisse de 17,05 % en médiane
par rapport au premier profil. Il s’agit de sessions distinctes.
Le nombre de voies et le partage des lectures KV sont deux décisions
indépendantes. Le rétablissement du token 45 sur une seule entrée ne
prouve pas une équivalence générale avec la référence.
