# Projections à seize voies sur la RTX 5070 Ti Laptop

Le [test précédent](ARCHITECTURE.fr.md) a mis en évidence une divergence
au token 45 du récit français. Avec les mêmes 44 premiers tokens, le
noyau à seize voies choisissait 1187 et la référence native choisissait
822. Le profil à quatre voies retrouvait la réponse attendue, avec
une baisse de débit de 17,05 % sur les quatre entrées comparables
lors de cette campagne antérieure.

## Correction

Le [noyau expérimental](fma.wgsl) conserve seize voies qui calculent
en parallèle les produits scalaires et lisent les coefficients. Quatre
voies accumulent ensuite les termes dans l’ordre du profil à quatre voies.
La multiplication et l’addition utilisent la fonction WGSL `fma`. La
décision reste indépendante du prompt et du vocabulaire. Le profil de
préremplissage, la règle de partage du cache KV et la taille des buffers
GPU sont inchangés.

Le simple changement d’ordre des additions corrigeait le token 45
mais déplaçait la première divergence au token 102. Avec la nouvelle
réduction, les 151 669 scores du token 45 sont identiques octet pour
octet au profil à quatre voies pour le GPU et le pilote testés. Les
[empreintes des scores](profile/rtx-scores.csv) permettent de le vérifier.

## Mesures

Les débits en tokens par seconde sont mesurés sur le modèle déjà chargé.
Le témoin est le profil de la PR #56. Chaque réponse comporte 128 tokens.
Les écarts sont calculés dans le même tour avant de prendre la médiane
des six tours, puis celle des trois sessions par entrée.

| Entrée | Tokens | Témoin | Corrigé | BitGPU | Écart face à BitGPU | Écart face au témoin |
|---|---:|---:|---:|---:|---:|---:|
| Récit français | 38 | 543,43 | 544,60 | 459,31 | +18,98 % | Texte différent |
| Code Python | 82 | 537,00 | 538,14 | 451,96 | +18,86 % | +0,04 % |
| Données JSON | 223 | 529,96 | 531,27 | 433,89 | +22,75 % | -0,08 % |
| Carnet en anglais | 323 | 522,85 | 523,50 | 426,68 | +23,10 % | +0,49 % |
| Suite numérique | 128 | 535,98 | 536,32 | 447,50 | +20,36 % | +0,30 % |

Sur les cinq entrées, la médiane des écarts de débit atteint
+20,36 % face à BitGPU. Le correctif gagne 90 des 90 mesures de débit
et 90 des 90 mesures de durée totale. Sur les quatre textes identiques
au témoin, la variation médiane de débit atteint +0,17 % avec les
workers distincts et +0,20 % en alternant dans le même worker.
Le débit est proche de celui du témoin. Une perte strictement nulle ne
peut pas être garantie sur chaque entrée.

Les 210 sorties du correctif correspondent chacune aux 128 identifiants
natifs dans ces deux campagnes, échauffements compris. Le témoin
diverge au token 45 pour les 42 essais du récit français. Les
[mesures par session](profile/rtx-sessions.csv), le [contrôle dans
un seul worker](profile/rtx-control.csv) et les [deux dispositions en
mémoire](profile/rtx-layouts.csv) restent consultables séparément.

## Portée

Cette option de laboratoire cible les GPU matériels NVIDIA Blackwell.
Les autres GPU et le chemin F32 gardent la réduction existante.
La [validation](../../icm/runs/s6-rtx-projections/03-validation.md)
documente les limites liées au pilote, au nombre de prompts et à
l’ordre des essais. Le moteur standard reste inchangé.
