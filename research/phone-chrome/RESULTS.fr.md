# Le 4B hybride dans Chrome, sur le téléphone

Mesuré le 1er janvier 2027 sur un OnePlus 15 (Snapdragon 8 Elite Gen 5, Adreno 840, Android 17, Chrome 159.0.8154.112), avec
Ternary-Bonsai-2-4B-PTQ1_0. Un passage par réglage, 32 mots écrits, cache en virgule flottante. Le code d'essai est hors du dépôt, dans
`work/npu-essai/lots` ; le moteur du dépôt n'a pas changé.

## En bref

1. **Lire par paquets de 32 tokens va 3 fois plus vite** : 134 tok/s au lieu de 44. Le premier mot arrive en 0,95 s au lieu de 2,9 s.
2. **Écrire sans attendre le processeur à chaque mot gagne un tiers** : 39 tok/s au lieu de 30.
3. **La puce IA n'est pas accessible depuis Chrome aujourd'hui.** En natif, elle lit le même modèle à 1 539 tok/s.

## Lecture par paquets, 128 tokens

| Réglage | Lecture, tok/s | Écriture, tok/s | Premier mot |
|---|---:|---:|---:|
| un token à la fois | 43,88 | 29,57 | 2 917 ms |
| paquets de 8, 2 mots en vol | 114,55 | 38,68 | 1 117 ms |
| **paquets de 32, 4 mots en vol** | **134,16** | **39,46** | **954 ms** |
| paquets de 32, 1 voie, 3 mots en vol | 131,88 | 38,48 | 971 ms |
| un token à la fois, refait à la fin | 44,65 | 30,05 | 2 867 ms |

Le texte écrit est celui de la référence dans tous les cas. Un paquet déplie les poids une fois pour 8 tokens, puis fait un
produit d'octets par token. Seules la convolution et la mémoire récurrente suivent l'ordre des mots.

**Contrôle sur la RTX 5070 Ti Laptop, dans Chrome :** aucun écart sur les 248 320 notes du dernier mot, pour trois textes, entre
un token à la fois et les paquets à 4 voies ; 0,14 au plus sur 20 avec une voie. Lecture 224 à 250 tok/s à un token, 423 en paquets de 32,
710 en une voie.

**Défaut ouvert :** sur le texte « langue-2 », notre moteur s'écarte de la référence BitGPU au mot 29, et déjà sans paquets.

## Réglages sans paquets, 60 tokens

| Réglage | Lecture, tok/s | Écriture, tok/s |
|---|---:|---:|
| 16 voies, attente tous les 8 tokens | 36,23 puis 36,32 | 30,26 puis 29,85 |
| 16 voies, sans attente | 42,92 | 30,39 |
| 4 voies, sans attente | 44,33 | 30,76 |
| 1 voie, sans attente | 33,15 | 23,52 |

## Prévisions écrites avant l'essai

| Prévision | Résultat |
|---|---|
| Paquets de 32 : au moins 100 tok/s | tenue, 134 |
| Paquets de 8 : au moins 3 fois un token à la fois | réfutée, 2,6 fois ; le propriétaire juge l'écart sans importance et continue |
| Plusieurs mots en vol : au moins 35 tok/s | tenue, 39 |

## La puce IA

| Chemin | 4B, lecture | 4B, écriture |
|---|---:|---:|
| Puce IA, natif, llama.cpp, poids convertis en Q2_0 | 1 539 tok/s | 42,58 tok/s |
| Processeur, natif, PrismML, 6 fils | 24 à 52 tok/s | 25,97 tok/s |
| Carte graphique, Chrome, notre moteur par paquets | 134 tok/s | 39,46 tok/s |

- **WebNN :** les six demandes essayées, dont « npu », ont tourné sur le processeur ; Chrome l'indique lui-même.
- **Ce qui manque à Chrome :** déclarer la bibliothèque du téléphone, livrer la partie Qualcomm de LiteRT, faire le calcul dans un
  processus autorisé. Le téléphone, lui, ouvre la puce aux applications.
- **Règle du propriétaire :** uniquement des voies permises, par Chrome seul, sans application ni serveur à côté.

## Limites et suite

- Un passage par réglage, un seul téléphone, 128 tokens : ni long contexte, ni tenue à la chaleur.
- Avec des mots en vol, quelques mots sont calculés après la fin d'une réponse et entrent dans la mémoire récurrente. À régler
  avant une vraie conversation.
- Suite proposée : mesurer quelle famille de calculs prend le temps qui reste, puis essayer le 9B.
