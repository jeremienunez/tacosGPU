# Un cache KV fait de lignes de poids 1 bit

Ce document porte sur le 1.7B. La suite, sur le 4B et le 9B, est dans [HYBRIDES.fr.md](HYBRIDES.fr.md).

Recherche du 1er janvier 2027 sur Bonsai 1.7B Q1_0. Entrées imposées, aucune vitesse mesurée,
moteur inchangé. « Plan » désigne une ligne au format Q1_0 : une échelle FP16 et 128 signes, soit
1,125 bit par composante, échelle comprise.

## En bref

1. **Le 1 bit seul ne marche pas, le 1 bit relu au bon endroit marche.** Un plan lu sur toutes les
   positions donne une perte (KL) de 0,69. Si chaque tête relit en détail les 25 % de positions
   qu'elle regarde le plus, la perte tombe à 0,0008 sur des textes étrangers au projet, sous notre
   seuil de 0,002. À 32 768 positions, le maximum du modèle, 2 plans et 5 % relus donnent 0,0006.
2. **Cela économise surtout des lectures.** Les plans fins restent en mémoire : 1,5 Gio à 32 768 positions, contre
   2,0 pour le Q8 et 1,3 pour le mélange de clés 6 bits et valeurs 4 bits. Mais chaque token n'en lit que 0,7.
3. **Les noyaux existants lisent ce cache.** Une clé du 1.7B fait 128 composantes, exactement un bloc
   de poids. `Q1Matrix` rend les scores d'attention sans une ligne de code changée.
4. **Le gain vient avec la longueur.** Borne de vitesse face au Q8, poids du modèle compris : 1,1 fois à 2 048 positions,
   1,6 à 8 192, 2,4 à 32 768. Ce n'est qu'un [compte d'octets](budget.csv), pas une mesure.

## Comment on juge

Les 384 premières positions (1 920 pour le texte long) sont calculées en 32 bits, puis compressées.
Les 128 suivantes lisent ce cache compressé, et gardent les leurs en 32 bits. On compare les
prédictions à celles du cache 32 bits. Seuils du projet : perte moyenne de 0,002 au plus, même premier
choix dans 98,5 % des cas. Le nombre d'accords bouge de quelques unités d'une machine à l'autre : on
juge d'abord sur la perte. Les 4 premières positions sont gardées en FP16.

Trois jeux : les quatre textes du projet ; huit extraits étrangers (Verne, Darwin, Carroll, GPL,
Python) ; quatre textes de 2 048 positions où quatre nombres de sept chiffres sont enfouis, puis
redemandés à la fin. Le calibrage vient de six autres textes du projet. Témoin : le mélange 6/4 de ce
matin redonne sa perte, 0,001165 contre 0,0011657.

## À la longueur maximale du modèle : 32 768 positions

Quatre textes étrangers au projet (Verne, Darwin, Carroll, un module Python), 128 positions jugées par texte. Les bornes
sont à 95 %, par tirage des textes puis de blocs de 128 positions.

| Lu partout | Relu en détail | Perte | Borne haute | Accords sur 512 |
|---|---|---:|---:|---:|
| Q8 | tout | 0,00002 | 0,00002 | 512 |
| mélange 6/4 bits | tout | 0,0006 | 0,0007 | 510 |
| 6 / 5 plans | tout | 0,0004 | 0,0005 | 508 |
| 2 plans | 10 % | 0,0004 | 0,0005 | 507 |
| **2 plans** | **5 %** | **0,0006** | **0,0007** | **507** |
| 2 plans | 2 % | 0,0013 | 0,0015 | 505 |
| 2 plans | 1 % | 0,0026 | 0,0031 | 505 |
| 1 plan | 5 % | 0,0014 | 0,0017 | 504 |
| 2 plans, ancien calibrage | 5 % | 0,0047 | 0,0051 | 499 |
| 2 plans | 5 % au hasard | 0,56 | 0,61 | 373 |
| 2 plans | rien | 0,61 | 0,68 | 362 |

- **La perte tient, marges comprises, dès 2 % de positions relues. L'accord n'est pas encore établi** : sa moyenne passe
  98,5 %, mais 512 positions ne suffisent pas à garantir la borne.
- **Le calibrage doit couvrir tout le contexte.** Les clés tournent avec leur position. Calibrée sur les positions 0 à 512,
  la matrice laisse l'erreur monter de 0,022 à 0,036 entre le premier et le dernier quart ; calibrée partout, l'erreur
  reste à 0,014.
- **Le modèle lui-même ne retrouve que 8 nombres enfouis sur 16** à cette longueur. Chaque variante avec relecture bien
  calibrée rend les 8 mêmes ; sans relecture, aucun.
- **La perte n'est pas la même partout** : environ deux fois plus forte sur la prose que sur les questions de la fin.

## L'essai sévère : tout le texte lu dans le cache compressé

Plus haut, seules les 128 dernières positions lisent le cache compressé. Ici chaque page de 128 positions est lue exacte
pendant qu'elle s'écrit, puis compressée, et tous les tokens suivants la lisent ainsi, comme dans un vrai moteur. L'erreur
se réinjecte donc d'une page à l'autre. Quatre textes de 2 048 positions, 7 680 positions jugées.

| Lu partout (clés / valeurs) | Relu en détail | Accord | Borne basse | Perte | Borne haute | Verdict |
|---|---|---:|---:|---:|---:|---|
| Q8 | tout | 99,77 % | 99,65 % | 0,00002 | 0,00002 | passe |
| **6 / 5 plans** | tout | 98,97 % | 98,78 % | 0,0004 | 0,0005 | **passe** |
| **3 / 3 plans** | 7,7 % (seuil 0,5) | 98,74 % | 98,50 % | 0,0004 | 0,0005 | **passe, de justesse** |
| 3 / 2 plans | 7,7 % (seuil 0,5) | 98,68 % | 98,45 % | 0,0005 | 0,0006 | accord manqué de peu |
| 2 / 2 plans | 11,9 % (seuil 0,25) | 98,28 % | 98,03 % | 0,0008 | 0,0012 | accord manqué |
| 2 / 2 plans | 10 % | 98,09 % | 97,70 % | 0,0010 | 0,0012 | accord manqué |
| mélange 6/4 bits | tout | 97,99 % | 97,62 % | 0,0012 | 0,0015 | accord manqué |
| 2 / 0 plans | 5 % | 96,02 % | 95,39 % | 0,0043 | 0,0049 | non |
| 1 / 0 plans | 3,9 % (seuil 1) | 93,28 % | 92,38 % | 0,022 | 0,036 | non |

Le seuil s'écrit en multiple de la probabilité moyenne, 1 / nombre de positions : il n'y a rien à trier.

- **L'accord est le seuil dur.** Ici, seules les variantes dont la perte ne dépasse pas 0,0005 l'atteignent, quatre fois
  sous le seuil de perte.
- **Les verdicts obtenus sur les 128 dernières positions étaient trop favorables.** Ils classent à peu près les formats,
  ils ne les qualifient pas.

## Ce qui tient

### Préparer les clés avant de les coder

Une partie de chaque clé est commune à toutes les positions. On la retire, puis on applique une
matrice par tête, calculée à partir des requêtes et des clés (méthode de WUSH-KV). À 4 plans partout :

| Préparation | Perte | Accords sur 512 |
|---|---:|---:|
| aucune | 0,0370 | 452 |
| moyenne retirée | 0,0143 | 488 |
| et une échelle par canal pour les clés | 0,0061 | 492 |
| et la matrice | 0,0023 | 499 |

La perte est divisée par 16 à taille égale. Pour les valeurs, la matrice compte moins mais elle compte : sans elle,
la perte passe de 0,0010 à 0,0014 à 512 positions, et de 0,0004 à 0,0005 à 32 768.

### Lire peu partout, lire bien au bon endroit

Tous les scores sont d'abord calculés sur 1 ou 2 plans. Chaque tête relit ensuite, avec le code
complet, les positions les mieux notées. Aucune position n'est sautée.

| Lu partout | Relu en détail | Texte | Perte | Accords |
|---|---|---|---:|---:|
| 6 / 5 plans | tout | étranger, 512 | 0,00032 | 1 010 / 1 024 |
| 2 plans | 10 % | étranger, 512 | 0,0011 | 1 005 / 1 024 |
| 1 plan | 25 % | étranger, 512 | 0,0008 | 1 010 / 1 024 |
| 2 plans | rien | étranger, 512 | 0,226 | 800 / 1 024 |
| 2 plans | 5 % | long, 2 048 | 0,0010 | 510 / 512 |
| 1 plan | 10 % | long, 2 048 | 0,0015 | 508 / 512 |
| 2 plans | rien | long, 2 048 | 0,185 | 445 / 512 |

Les 16 nombres enfouis ressortent exacts dans toutes les variantes avec relecture, et 10 sur 16 sans.
Le cache complet en rend aussi 16 : l'épreuve distingue un cache cassé, pas deux bons caches.

Selon le seuil d'accord (1 009 sur 1 024), « 2 plans + 10 % » échoue de 4, comme le mélange 6/4 échoue
de 3. « 1 plan + 25 % » et « 6 / 5 plans » passent les deux seuils.

### Corriger le biais du softmax

Un score grossier sous-estime la masse des positions anciennes. Ajouter la moitié de la variance de
son erreur, un nombre par tête et par requête, baisse la perte de 28 % à 2 plans et de 25 % à 1 plan. Le
signe opposé l'aggrave. Après relecture de 10 %, il ne reste que 7 % de gain : utile seulement si on relit peu.

## Ce qu'on abandonne

Les trois premières lignes viennent d'un seul texte de 32 768 positions, où 2 plans + 5 % perdent 0,0006.

- **Ne garder en mémoire que les plans fins choisis pendant les 64 derniers tokens, le reste sur SSD.** Il faudrait garder
  59 % des positions, 75 choix manquent par token et par tête, et la perte monte à 0,0022, au-dessus du seuil.
- **Relire les positions dont le score est proche du meilleur.** À 1 % relu, la perte est de 0,012, contre 0,003 avec une
  part fixe de 1 %.
- **Ajouter un deuxième plan sur 25 % des positions avant de choisir** : 0,0014, à peine mieux que sans (0,0017).
- **Les plans fins sur SSD pendant la génération.** À 10 % de positions relues, 98 à 99 % des pages de
  128 positions sont touchées, et encore 74 % à 2 % de positions. Le SSD lirait presque tout.
- **Donner plus de bits aux positions très lues par le passé.** Le gain venait de la toute première
  position. Une fois celle-ci gardée exacte, l'erreur devient 1,3 à 2,2 fois celle d'un partage égal.
- **Une échelle par canal et par page de 128 pour les valeurs** : un peu moins bon qu'une échelle par position.

## Une piste pour l'archive sur SSD

81 % de l'énergie des valeurs se prédit à partir des clés déjà compressées de la même couche (textes
tenus à l'écart, quatre couches). Coder seulement le reste sur 3 plans fait mieux que 4 plans directs :
erreur de 0,0067 contre 0,0118. C'est trop cher à lire à chaque token, mais adapté à une session fermée
qu'on relit en bloc. Les matrices de prédiction pèseraient environ 56 Mio, à partager entre sessions.

## Ce qu'on ne sait pas

- **Aucune vitesse.** La relecture est éparse. DeepSeek estime qu'à 4 plans et plus, un noyau Q8 entier
  demande moins d'instructions. Seul un essai sur le téléphone tranchera.
- **La page en cours d'écriture**, 128 positions au plus, est lue en 32 bits et comptée ainsi. En FP16, ce n'est pas essayé.
- **Un seul modèle ici.** Le bloc de 128 tombe juste pour le 1.7B ; les hybrides ont été jugés ensuite, à part.
- **Pas de dialogue libre** : les entrées sont imposées.

## Ce que DeepSeek a apporté

Il a lu les huit articles, attaqué les idées avant la mesure et écrit deux modules. La transformée est la
sienne, relue et vérifiée. Son codeur manquait son propre contrôle à 6 plans, parce que ma consigne
imposait un mauvais départ : il est remplacé. Il avait raison sur le SSD, et tort d'un facteur 37 au moins
sur la relecture (il annonçait 0,05 à 0,2).

## Suite proposée

1. Une lecture en deux passes sur la carte graphique du téléphone, à 32 768 positions (le maximum du fichier,
   choisi par le propriétaire), face au Q8. On arrête si la
   médiane ne descend pas sous 0,85 fois le temps du Q8.
2. S'il gagne : compression au fil de l'eau, puis les fichiers hybrides.
3. S'il perd : garder la préparation des clés et l'essayer sur les
   mélanges 8 / 6 / 4 bits, ce qui n'a pas été fait ici.
