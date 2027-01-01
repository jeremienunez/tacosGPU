# Le cache compressé sur les modèles hybrides

Mesuré le 1er janvier 2027 sur une RTX 5070 Ti Laptop, avec les fichiers PTQ1_0 du 4B et du 9B, qui déclarent
262 144 positions. Le 9B juge, le 4B contrôle, le 27B est le but et n'a pas été essayé. Aucune vitesse mesurée ici.

## En bref

1. **Deux modes retenus par le propriétaire : 4 bits « confortable », 2 bits « agressif ».**
2. **Le 4 bits répond comme l'original** dans nos deux essais de réponses : 12 informations cachées sur 13, et 10 tours
   justes sur 10 dans une conversation piégée.
3. **Le 2 bits retrouve autant d'informations, mais change plus souvent les mots** et rate un tour sur 10.
4. **À 262 144 positions, seul le 6/5 est jugé** : 99,80 % des mêmes choix, sur un texte. Le 4 et le 2 bits n'y sont pas jugés.

Un nom comme 4/4 donne les bits des clés puis des valeurs. « 2 + relecture » lit 2 plans partout, puis les 6 et 5 plans
entiers des positions dont la note dépasse la moyenne de 1,6 écart-type.

## Mot à mot

32 768 positions, 4 textes étrangers au calibrage. Le cache des premières positions vient du calcul exact, puis il est compressé ;
les 4 096 dernières le lisent et sont jugées.
Seuils du projet : même choix dans 98,5 % des cas, perte de 0,002 au plus. Détail par texte : [measures.csv](hybrid/measures.csv).

| Cache | 9B, accord | 9B, perte | 4B, accord | 4B, perte | Verdict |
|---|---:|---:|---:|---:|---|
| 8/8 | 99,90 % | 0,00001 | 99,87 % | 0,00001 | passe |
| 6/5 | 99,64 % | 0,00006 | 99,52 % | 0,00013 | passe |
| 6/5, mélange de Hadamard | 99,59 % | 0,00008 | 99,54 % | 0,00017 | passe |
| 2 + relecture (12 à 13 % relus) | 99,51 % | 0,00012 | 99,29 % | 0,00027 | passe |
| **4/4, confortable** | 98,87 % | 0,00079 | **98,42 %** | 0,0016 | passe au 9B, **juste sous le seuil au 4B** |
| 3/3 | 97,00 % | 0,0054 | 95,64 % | 0,0102 | non |
| **2/2, agressif** | non mesuré | | non mesuré | | supposé : non, comme le 3/3 |

À 262 144 positions, 9B, un texte : 6/5 garde 99,80 % des choix, perte 0,00003.

## Retrouver une information

Un document de 32 768 tokens, des faits au début et cachés partout, 13 questions, 9B. Ici tout le document est lu avec le cache
compressé, erreurs comprises.

| Cache | Justes | Mot pour mot comme l'original |
|---|---:|---:|
| original FP16 | 12/13 | – |
| 8/8, 6/5 et 4/4 | 12/13 | 13/13 |
| 3/3 | 12/13 | 12/13 |
| 2/2 | 12/13 | 7/13 |
| 2/1 | 11/13 | non compté |
| 1/1 | 2/13 | non compté |

La faute commune vient du modèle (« à moins de 18 degrés » au lieu de « à moins 18 degrés »). Le cache casse entre 2 et 1 bit.

## La conversation piégée

20 tours, 17 800 tokens, 10 tours notés : faux code soufflé, codes presque identiques, date corrigée puis contestée à tort,
donnée jamais dite, liste complète à la fin ([scenario.py](hybrid/scenario.py)).

| Cache | Justes | Ce qui manque |
|---|---:|---|
| original FP16 | 10/10 | – |
| 4/4 | 10/10 | – |
| 2/2 | 9/10 | conseille des cacahuètes pour une enfant dite allergique |

- **La note de ce tour est large.** L'original et le 4/4 disent aussi « excellente idée », mais conseillent de vérifier l'allergie.
- **Le 2/2 n'a pas oublié :** il redonne l'allergie dix tours plus loin, quand on la demande. Pour le propriétaire, c'est une faute
  de réflexion, pas de mémoire.
- **La réflexion du modèle était coupée** dans les deux essais de réponses. Rien n'est mesuré avec elle.

## Taille du cache à 262 144 positions, calculée

| Modèle | 8/8 | 6/5 | 4/4 | 2/2 |
|---|---:|---:|---:|---:|
| 9B | 4,56 Go | 3,05 Go | 2,25 Go | environ 1,2 Go |
| 27B | 9,13 Go | 6,11 Go | 4,50 Go | environ 2,4 Go |

« 2 + relecture » garde les 6 et 5 plans : il lit moins d'octets, mais occupe la place du 6/5.

## La tête qui devine les mots suivants

Part des mots devinés juste à 32 768 positions. Son cache lu à 1 plan avec 10 % relus ne perd rien de visible.

| Modèle | Textes | Juste | Là où le modèle aurait écrit les deux mots d'avant |
|---|---|---:|---:|
| 9B | 4, dont du code Python | 62,0 / 54,0 / 80,2 / 63,9 % | 68,1 / 64,2 / 86,8 / 72,4 % |
| 4B | 2 | 55,3 / 44,8 % | 66,4 / 55,1 % |

## Ce qu'on ne sait pas

- Le 4/4 et le 2/2 au contexte maximal, et le 2/2 mot à mot.
- Le 27B, à aucun format.
- La vitesse d'un cache compressé sur une carte graphique, et sur le téléphone.
- Les réponses ne viennent que d'un document et d'une conversation : un écart d'une réponse ne prouve rien à lui seul.

Les essais ont été arrêtés par le propriétaire le 1er janvier 2027 à 15 h 10 ; le processeur du PC était à 101 °C. Non faits :
1/2, relecture sur 1 plan et sur 0 plan (H18, H19), clés tournantes à part, brouillon vérifié.
