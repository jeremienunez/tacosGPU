# HorizonKV : ce qu'on en retient pour le cache KV de TacosGPU

Étude du 31 décembre 2026. Dépôt lu : [ashhart/HKV](https://github.com/ashhart/HKV),
commit `9e08461`, licence MIT. Les renvois [S1] à [S39] mènent à
[SOURCES.md](SOURCES.md), où chaque ligne citée a son lien permanent.

Quatre natures d'affirmation, jamais mélangées :

- **Lu** : dans leur code ou leurs documents. Rien de leur dépôt n'a été construit ni lancé.
- **Chez eux** : un chiffre mesuré par eux ou par un tiers, non reproduit ici.
- **Calculé ici** : par les scripts de ce dossier, sur des valeurs synthétiques ou par
  simple compte d'octets. Aucun modèle n'y entre.
- **Hypothèse** : ce qu'on propose d'essayer, avec sa règle de décision.

Les trois lectures confiées à des agents sont consignées telles quelles, pour l'arbre de
conjectures : [mécanismes](readings/mechanisms.md), [preuves](readings/evidence.md),
[reproductions et tickets](readings/replications.md). Elles valent comme relevé : seules
les lignes marquées « Lu » dans SOURCES.md ont été rouvertes.

La sonde sur les vrais poids a tourné le 1er janvier 2027 : ses résultats sont en partie 9.
Les autres parties datent du 31 décembre 2026 et n'ont pas été réécrites après elle.

**Décision du propriétaire, 31 décembre 2026 :** ces pistes se testeront quand on
poussera les longs contextes et la compaction, modèle par modèle (partie 8).

## 1. En bref

- HorizonKV garde sur le GPU une fenêtre fixe et envoie le reste du cache sur disque,
  par blocs de 16 positions. À chaque rafraîchissement il relit les blocs qu'il juge
  utiles. La mémoire GPU devient constante [S21] ; l'attention devient une
  approximation, ce qu'ils écrivent eux-mêmes [S23].
- Leur fenêtre fixe vaut 512 positions récentes plus 4 [S1] : c'est notre contexte
  entier. À notre échelle leur pagination ne fait rien. Ce qui se transpose est autour :
  les pages figées, le pré-remplissage exact, le noyau qui lit les octets, le format de
  session.
- Notre barre de qualité est plus haute que la leur. Nous exigeons un KL moyen de
  0,002 au plus. Leurs reçus affichent de 0,002 à 0,17 sur 32 jetons [S30] [S32], et
  une reproduction indépendante 0,012 avec 98,05 % d'accord [S38], sous nos 98,5 %.
- Leurs codes sur 4 bits ne peuvent pas tenir notre barre sur des valeurs ordinaires :
  aucun code de 4 bits ne perd moins de 6,25 %, le nôtre sur 8 bits perd 0,47 %
  (partie 4). Ils n'y gagnent que si les clés portent une grosse moyenne commune.
- **Mesuré sur nos vrais poids, à 512 positions** (partie 9) : en 8 bits, une échelle par
  canal et par page perd 24 à 30 fois moins que notre Q8, à place presque égale. Aucune des
  formes sur 3, 4 ou 6 bits ne tient les deux seuils. La plus proche, 6 bits par canal et
  par page, manque l'accord d'une position sur 1 024.

## 2. Ce que fait HorizonKV (lu)

| Mécanisme | Ce que fait le code | Source |
|---|---|---|
| Étages | 4 premières positions et 512 dernières sur le GPU, plus 256 emplacements choisis ; le reste part au « froid » | [S1] |
| Froid | En mémoire vive par défaut, sur disque si on donne un dossier ; blocs de 16 positions écrits quand ils sont pleins | [S2] [S6] |
| Ce qui est jeté | Par défaut la moitié des paires (couche, groupe KV) n'a pas de froid : leurs vieilles positions disparaissent | [S2] [S3] |
| Arrondi 8 bits | Une échelle par vecteur de 128 valeurs ; 264 octets par position et par tête | [S4] [S5] |
| Arrondi 2 à 4 bits | Moyenne des 64 premières positions retirée, rotation de Walsh-Hadamard signée, une RMS par vecteur, niveaux de Lloyd et Max ; 132 octets sur 4 bits, 100 sur 3 | [S9] [S11] [S12] [S28] |
| Relecture | Borne supérieure par bloc tirée du minimum et du maximum de ses clés ; moitié du budget par borne, moitié par milieu | [S7] [S8] |
| Noyau | Lit les octets du froid sans les reconvertir en tableau flottant | [S14] |
| Pré-remplissage | Couche par couche : attention du prompt sur les valeurs exactes, puis la couche part au froid | [S15] [S16] |
| Session | Fichiers temporaires, `fsync`, manifeste remplacé en dernier ; version entière, empreinte du modèle | [S17] à [S20] |

Deux détails comptent pour nous. Le froid sur 4 bits passe d'abord par l'arrondi
8 bits, puis est re-arrondi sur 8 bits à la relecture [S9] [S10] : trois arrondis de
suite. Et le centrage est une identité exacte, pas une approximation : retirer le même
vecteur à toutes les clés ne change pas le softmax, et la moyenne des valeurs se rajoute
une seule fois puisque les poids somment à 1 [S13].

## 3. Ce que valent leurs chiffres (chez eux)

- **Échantillons minuscules.** Chaque KL de leur reçu principal porte sur 32 jetons
  d'un seul texte [S32]. Le gain « 6,84 fois » de la version 0.6 compare deux mesures
  d'un seul pas de décodage [S33]. LongBench compte 11 questions, et 3 sur 11 pour tous les bras
  de Qwen2.5 [S29].
- **L'arrondi n'est jamais mesuré seul.** Tous leurs bras lisent en même temps un petit
  sous-ensemble du froid (1,61 % des blocs dans le reçu 0.6 [S33]). Aucun reçu ne donne
  l'attention complète sur un cache arrondi (lecture déléguée). C'est exactement la
  mesure que fait notre sonde.
- **Le rappel baisse sur du vrai texte.** RULER à 32 000 jetons : 72,0 % avec le cache
  complet, 55,0 % avec leur froid 8 bits. Sur 4 bits à 64 000 : 47,5 % contre
  63,5 % [S29]. Un tiers obtient 23 questions sur 32 contre 29 avec les réglages par
  défaut [S37].
- **Le disque coûte cher par jeton.** 3,9 s par question contre 0,245 s [S36]. Sur un
  portage indépendant, 0,37 jeton/s à 262 000 positions en relisant à chaque pas, et un
  cache 4 bits gardé en mémoire fait mieux que la relecture espacée : 9,55 jetons/s
  contre 4,65, même rappel [S38].
- **Ce qui tient.** La mémoire GPU plate est confirmée par un portage indépendant [S38],
  et par d'autres tiers sur leur banc synthétique (lecture déléguée). Ils publient leurs résultats négatifs : élagage exact inutile sur de vraies clés [S24],
  résidu de moments pire que l'abandon sur un modèle [S30]. Les corrections arrivent en
  quelques heures [S36].
- **Un « reçu » prouve peu.** Le contrôle vérifie que le README recopie bien le JSON,
  pas que la mesure a eu lieu [S31]. Les prompts de RULER changent d'un lancement à
  l'autre [S34]. Le dépôt a cinq jours et tout vient d'une seule machine [S22].

## 4. Ce que perd chaque arrondi (calculé ici)

[rounding.py](rounding.py) arrondit cinq familles de vecteurs de 128 valeurs et donne
l'erreur relative (RMS de l'écart sur RMS des valeurs). Extrait de
[rounding.csv](rounding.csv) :

| Valeurs | Notre Q8, échelle par 16 | Leur 8 bits, échelle par 128 | Q8, échelle par canal et par page | 6 bits | 4 bits simple | 4 bits tourné, Lloyd-Max | idem, centré |
|---|---|---|---|---|---|---|---|
| Normales | 0,47 % | 0,65 % | 0,47 % | 2,19 % | 9,69 % | 9,63 % | 9,72 % |
| Quatre canaux 8 fois plus forts | 0,68 % | 1,65 % | 0,47 % | 3,86 % | 16,77 % | 9,26 % | 9,37 % |
| Une pointe par vecteur | 0,71 % | 1,87 % | 0,71 % | 4,01 % | 16,55 % | 9,20 % | 9,29 % |
| Moyenne 5 fois plus grande que l'écart | 0,51 % | 0,87 % | 0,28 % | 2,52 % | 11,13 % | 9,29 % | 1,90 % |
| Plancher de tout code, valeurs normales | 0,39 % | 0,39 % | 0,39 % | 1,56 % | 6,25 % | 6,25 % | 6,25 % |

Trois lectures :

1. **Sur 4 bits, la rotation rend l'erreur prévisible, pas petite.** Elle la ramène
   vers 9,3 % quelle que soit la forme des valeurs. Notre Q8 est à 0,47 % : vingt fois
   moins. L'étude edge avait mesuré 77 % d'accord sur 4 bits simples.
2. **Le centrage gagne ce que pèse la moyenne.** Avec une moyenne 5 fois plus grande
   que l'écart, l'erreur tombe de 9,3 % à 1,9 %. Pour rejoindre 0,47 % il faudrait une
   moyenne environ 20 fois plus grande. Ils mesurent 39 fois sur un modèle dont les clés
   portent un biais [S27] [S13]. Le nôtre n'a pas de biais de clé et normalise chaque
   clé par tête : on attend beaucoup moins. La sonde le mesure sur chaque couche.
3. **Une échelle par canal et par page résiste aux canaux inégaux.** Elle reste à
   0,47 % là où notre découpage actuel monte à 0,68 % et le leur à 1,65 %, pour le même
   nombre d'octets que notre Q8. C'est la piste la plus neuve de cette étude.

## 5. Pourquoi le cache pèse plus chez nous (calculé ici)

Nos poids sur 1 bit tiennent en 241,9 Mo. Une position de cache sur 32 bits pèse
229 376 octets : à 1 054 positions le cache égale les poids, et chaque jeton décodé relit
les deux. [budget.py](budget.py) fait le compte ([budget.csv](budget.csv)) :

| Cache | 512 positions | 2 048 | 8 192 | Borne de vitesse à 512 / 2 048 / 8 192 |
|---|---|---|---|---|
| 32 bits (actuel sur GPU) | 112 Mio | 448 Mio | 1 792 Mio | 1,00 |
| Q8, échelle par 16 (nommé par l'étude edge) | 31,5 Mio | 126 Mio | 504 Mio | 1,31 / 1,90 / 2,75 |
| 64 dernières en Q8, le reste sur 6 bits | 23,9 Mio | 92 Mio | 365 Mio | 1,35 / 2,10 / 3,39 |
| 64 dernières en Q8, le reste sur 4 bits | 17,8 Mio | 65 Mio | 254 Mio | 1,38 / 2,29 / 4,17 |

La borne est le gain si seule la lecture mémoire fixait le temps d'un pas : un plafond,
pas une prévision. Elle dit l'ordre des travaux. À 512 positions, passer de 32 bits à Q8
vaut jusqu'à 31 % ; descendre ensuite à 4 bits n'ajoute que 5 %. Un étage lointain ne
commence à payer qu'à partir de 2 048 positions (environ 20 % de plus que Q8).

## 6. Ce qu'on reprend, en mieux (hypothèses)

| Leur idée | Ce qu'on en fait | En quoi c'est mieux pour nous |
|---|---|---|
| Blocs de 16 positions écrits quand ils sont pleins [S6] | La page de 16 positions devient l'unité de tout : arrondi, empreinte, sauvegarde, envoi au GPU. Une échelle par canal et par page. La page en cours reste sur 32 bits (3,7 Mo au plus) | Même taille que notre Q8 ; résiste aux canaux inégaux (partie 4) ; le noyau fait une somme par clé au lieu de huit sommes partielles |
| Pré-remplissage exact, couche par couche [S15] | L'attention du prompt lit les valeurs exactes de la couche ; la couche est arrondie à l'écriture | Pic de 35,5 Mio au lieu de 112 à 512 positions ; le prompt ne subit aucun arrondi |
| Noyau qui lit les octets [S14] | L'échelle de la page est pliée dans la requête une fois par page, puis les 16 clés se lisent en entiers | Eux multiplient flottant par octet converti ; on vise des produits entiers (NEON, et les produits 4 × 8 bits de WGSL, à vérifier sur le téléphone) |
| Centrage exact [S13] | À ne prendre que si la sonde montre une moyenne qui pèse | Coût nul au décodage : rien à rajouter pour les clés, une addition par tête pour les valeurs |
| Session atomique [S17] à [S20] | Sauvegarde par pages, uniquement les pages nouvelles ; empreinte par page et empreinte du modèle obligatoires | Chez eux l'empreinte du modèle est facultative et celle des données absente sans chiffrement [S18] ; nos octets sur disque sont ceux de la mémoire, sans les trois arrondis de [S9] [S10] |
| Reçus contrôlés [S31] | Critères et prédictions écrits avant la mesure, contrôles à retrouver, textes tenus à l'écart, pertes par quart de texte | Leur contrôle vérifie une recopie ; le nôtre peut faire échouer une mesure |

## 7. Ce qu'on ne reprend pas

- **Le disque dans la boucle de décodage.** Latence par jeton [S36] [S38], usure de la
  mémoire flash d'un téléphone, et aucun accès direct au disque dans un navigateur. Le
  stockage ne sert qu'à reprendre une session (TG-014).
- **Jeter des positions ou n'en lire qu'une partie.** C'est la cause de leurs pertes de
  rappel [S3] [S35] [S37]. Leur propre simulation ne retrouve que 34 % de la masse du
  softmax [S25], et leur rapport rappelle que tout retenir demande un état qui croît
  avec le contexte [S26]. Chez nous toutes les positions restent lues.
- **Bornes par boîte, élagage certifié, résidu de moments.** Ils n'ont d'objet que si
  l'on saute des blocs, et leurs propres résultats sont négatifs [S24] [S30].
- **Leur enregistrement 8 bits tel quel.** Une échelle pour 128 valeurs perd 1,4 fois
  plus que notre Q8 sur des valeurs normales, et l'étude edge a déjà vu une échelle pour
  32 rater l'accord (98,14 %).
- **Les codes 4 et 3 bits tournés**, tant que la sonde ne montre pas la grosse moyenne
  qui les justifie.

## 8. Longs contextes et compaction : là où cela peut valoir le coup

Le compte d'octets va dans le sens de la décision (partie 5). À 512 positions un étage
lointain ne rapporte presque rien. À 8 192 positions le cache Q8 pèse 504 Mio, deux fois
les poids ; un étage lointain le ramène à 365 Mio sur 6 bits, 254 Mio sur 4 bits.

Quatre façons de tenir un contexte long, de la plus sûre à la plus risquée :

| Façon | Ce qu'elle coûte | Ce qu'on en sait |
|---|---|---|
| Tout garder, par étages de précision | Une mémoire qui croît avec le contexte, 3,5 à 7 fois moins vite qu'en 32 bits | Rien n'est jeté. La qualité dépend de la part d'attention qui tombe loin : à mesurer |
| Compacter par résumé, puis pré-remplir de nouveau | Un pré-remplissage du contexte raccourci | Exact pour la suite. Les pages du préfixe inchangé se gardent telles quelles |
| Cesser de lire le milieu, garder le début et la fin | Rien | Chez eux c'est le bras de contrôle, qui garde aussi 256 positions choisies : RULER tombe à 25,0 % et 35,0 %, contre 72,0 % et 63,5 % avec le cache complet [S29]. Ce bras se pré-remplit aussi autrement : deux causes mêlées [S39] |
| Relire le milieu depuis le stockage (HorizonKV) | De la latence par jeton, des écritures sur la mémoire flash | Chez eux 55,0 % et 63,5 % [S29] ; rappel en baisse chez un tiers [S37] |

Ce qu'il faudra mesurer à ce moment-là, sur chaque modèle :

1. **La part de l'attention qui tombe loin** : au-delà des 64, 128 et 512 dernières
   positions, à 2 048 puis 8 192 positions. C'est elle qui dit si un étage lointain est
   possible.
2. **Les caches par âge de la sonde**, avec les deux mêmes seuils, plus un essai de
   rappel de longs nombres placés loin. L'accord sur le jeton suivant ne suffit pas à
   juger une mémoire lointaine. Dans leur reçu sur Qwen2.5-7B, sur 36 nombres de sept
   chiffres, le cache complet en manque 1, le froid 8 bits 5, le froid 4 bits 9 ; huit de
   ces neuf réponses commencent juste et finissent faux [S39]. Trois réserves : deux
   exemples par tâche ; le bras 4 bits active aussi le résidu ; sur DeepSeek-V2-Lite les
   deux codes en manquent autant, 2 sur 18.
3. **Les trois compactions sur les mêmes dialogues** : résumé puis pré-remplissage,
   abandon du milieu, étage lointain. Mesures : rappel, délai, mémoire.
4. **La reprise après compaction** : quelles pages restent valables.

Deux travaux préalables. La sonde est liée au fichier du modèle épinglé, dont les adresses
sont écrites en dur : il faudra la généraliser aux autres modèles. Et à 2 048 positions
ses tableaux d'attention sont seize fois plus gros : les conditions passeront par lots.

## 9. La sonde sur les vrais poids (1er janvier 2027)

[tiers.py](tiers.py) reprend la sonde de l'étude edge sans la modifier : mêmes poids
épinglés, mêmes textes, même référence, mêmes deux seuils. Elle ajoute quatorze conditions
à 512 positions, toutes avec l'attention complète :

- deux contrôles qui doivent redonner les chiffres de l'étude edge ;
- leur enregistrement 8 bits, et leur code 4 et 3 bits reconstruit fidèlement
  (centrage, rotation signée, RMS par vecteur, niveaux de Lloyd et Max) ;
- la rotation seule, le centrage seul, 6 bits ;
- l'échelle par canal et par page (16 et 64 positions, 8 et 6 bits) ;
- trois caches par âge : les 64 dernières positions en Q8, le reste sur 6 ou 4 bits.

Elle imprime aussi, couche par couche, ce que pèse la moyenne des clés et des valeurs,
et quelle part de l'attention tombe sur les 64 dernières positions. La règle de décision
et les prédictions sont écrites d'avance dans [criteria.md](criteria.md).

Vingt essais à blanc passent sans modèle (`tests/test_tiers.py`) : la rotation, les
niveaux contre la table de Max (1960), la causalité de chaque condition, l'égalité avec
l'attention de la sonde edge pour la référence et les deux contrôles.

### Ce qu'elle a mesuré

Une passe de dix minutes par paire de textes, sur un Xeon x86-64 avec AVX-512, quatre fils,
NumPy 2.3.5. Relevés : [textes de sélection](data/selection.json) (PO.md et FORMAT.md),
[textes de contrôle](data/holdout.json) (BDD.md et q1.rs). Seuils : 1 009 accords sur 1 024
et une perte moyenne (KL) de 0,002 au plus. La taille est celle de 2 048 positions.

| Cache | Taille | Accords, sélection | Perte | Accords, contrôle | Perte | Seuils |
|---|---|---|---|---|---|---|
| Q8, échelle par 16 valeurs (contrôle) | 126,0 Mio | 1 010 | 0,000887 | 1 009 | 0,000676 | tient |
| Q8, par canal et page de 16 | 128,5 Mio | 1 021 | 0,000029 | 1 024 | 0,000025 | tient |
| Q8, par canal et page de 64 | 125,9 Mio | 1 021 | 0,000033 | 1 023 | 0,000028 | tient |
| 6 bits, par canal et page de 16 | 100,7 Mio | 1 008 | 0,000463 | 1 014 | 0,000451 | non |
| 8 bits de HorizonKV, échelle par 128 | 113,8 Mio | 993 | 0,0052 | 998 | 0,0044 | non |
| 6 bits, échelle par 32 valeurs | 91,0 Mio | 951 | 0,0222 | 946 | 0,0158 | non |
| 64 dernières en Q8, le reste sur 6 bits | 92,2 Mio | 999 | 0,0035 | 993 | 0,0028 | non |
| 64 dernières en Q8, le reste sur 4 bits tourné et centré | 62,1 Mio | 982 | 0,0053 | 993 | 0,0038 | non |
| 64 dernières en Q8, le reste sur 4 bits simples | 65,1 Mio | 935 | 0,0241 | 951 | 0,0247 | non |
| 4 bits tourné et centré, Lloyd-Max | 60,0 Mio | 922 | 0,0315 | 962 | 0,0263 | non |
| 4 bits centré | 65,1 Mio | 890 | 0,0553 | 942 | 0,0441 | non |
| 4 bits tourné | 63,0 Mio | 857 | 0,0804 | 903 | 0,0635 | non |
| 3 bits tourné et centré | 46,4 Mio | 820 | 0,155 | 874 | 0,139 | non |
| 4 bits simple (contrôle) | 63,0 Mio | 789 | 0,188 | 820 | 0,201 | non |

### Ce que la [règle](criteria.md) en décide

1. **Le passage compte.** Les contrôles redonnent les chiffres de l'étude edge : 1 010 et
   789 accords, perte de 0,000887. Sur les textes de contrôle, le Q8 par 16 valeurs redonne
   aussi les siens.
2. **Le plus petit cache qui tient les deux seuils** est le Q8 par canal et par page de 64
   positions. Il les tient encore sur les textes de contrôle. Il ne gagne que 0,1 % de place
   à 2 048 positions et 6 % à 8 192 sur le Q8 actuel : son intérêt est la perte, pas la taille.
3. **Le Q8 par canal et par page de 16** est retenu pour le travail de noyau de TG-015.
4. **Cela ne fait que désigner.** 512 positions, quatre documents du projet, un seul modèle.
   L'étude du [seuil](../kv-threshold/README.md) juge ces formes sur 8 192 positions, sur
   quatre modèles et sur le rappel de nombres ; aucun réglage ne change avant elle.

### Ce que valaient les prédictions

- Les cinq prédictions écrites d'avance sont justes : une échelle par 128 échoue, aucun code
  sur 3 ou 4 bits ne passe, 6 bits par 32 valeurs échoue, l'échelle par canal et par page
  passe, et le centrage gagne peu. La moyenne des clés vaut de 0,8 à 2,0 fois leur écart, celle
  des valeurs 0,8 fois au plus ; il en faudrait environ vingt.
- Pourquoi l'échelle par canal gagne autant : dans une tête, les canaux des clés sont très
  inégaux (rapport de 4 à 55 selon la couche, contre 1,7 à 2,5 pour les valeurs). Une échelle
  partagée entre eux sacrifie les plus faibles.
- La règle de travail sur la part lointaine n'est pas contredite : 24 à 25 % des poids de
  l'attention tombent au-delà des 64 dernières positions et des 4 premières, plus que le
  cinquième au-dessus duquel 6 bits devaient échouer.

### Garder les premières positions en 16 bits

L'étude edge l'avait essayé sur une seule paire de textes. Son programme, relancé sans
changement sur la [seconde paire](../edge/data/probe512_holdout.json), donne 1 006 accords sans
protection, 999 en gardant une position et 1 004 en en gardant huit. Sur la première : 1 005,
1 002 et 1 002. La perte moyenne baisse un peu, l'accord non : la piste est abandonnée.

### Refaire la mesure

Les textes sont ceux du commit `94ccf76`. Le contrôle sur 4 bits dépend du processeur : avec
les noyaux AVX2 de la même bibliothèque, il s'écarte de 4 à 14 accords, et la règle demande
alors d'écarter le passage. Celui-ci a tourné avec les noyaux AVX-512.

## 10. Expériences, par ordre

Avec le cache Q8 paginé (TG-014, TG-015), au contexte actuel :

1. **Pages de 16 positions dans le moteur.** Hypothèse : avec un prompt pré-rempli sur
   valeurs exactes, les jetons générés sur cache Q8 paginé tiennent les deux seuils et le
   pic reste sous 40 Mio à 512 positions. Contrôle : stockage contigu 32 bits, mêmes
   prompts indépendants. Sinon : garder le stockage contigu.
2. **Noyau de lecture sans conversion.** Mesure : octets de cache lus par seconde, à
   comparer à la ligne mémoire de l'appareil ([labo des planchers](../magnitude/README.md)).
   Contrôle : noyau 32 bits actuel. Décision : ne garder que si le pas complet est plus
   rapide ; un cache plus petit mais plus lent à lire ne vaut rien.
3. **Reprise de session.** Mesure : temps de relecture des pages contre temps de
   pré-remplissage du même prompt, sur le téléphone ; logits identiques au bit près avant
   et après ; une page altérée est refusée. Décision : adopter si la reprise est au moins
   deux fois plus rapide à 384 jetons.
4. **Invite système pré-calculée.** Même mécanisme : les pages du préfixe commun à toutes
   les conversations sont calculées une fois. Mesure : délai du premier jeton.

Avec les longs contextes et la compaction (décision du propriétaire) :

5. **La sonde** : faite à 512 positions (partie 9). La suite, à 8 192 positions et modèle
   par modèle, est l'étude du [seuil](../kv-threshold/criteria.md).
6. **Étage lointain sur 6 ou 4 bits**, selon ce que la sonde aura dit des caches par âge
   et de la part d'attention qui tombe loin.
7. **Comparaison des compactions** de la partie 8, sur les mêmes dialogues.

## 11. Limites

- Lecture seule : aucun de leurs chiffres n'a été reproduit, et leur dépôt bouge vite
  (neuf versions en trois jours). Les lignes citées valent pour le commit lu.
- Une partie du relevé vient de lectures déléguées ; SOURCES.md dit lesquelles, et aucune
  conclusion ne repose sur elles seules. Leurs rapports sont consignés tels quels.
- Les chiffres de tiers viennent de leurs pages, pas de leurs données brutes.
- La table de la partie 4 porte sur des valeurs synthétiques : elle dit quelle structure
  un arrondi exige, pas celle de notre modèle. La partie 9 la donne, à 512 positions.
- Les bornes de la partie 5 sont des plafonds par compte d'octets.
- Le dépôt étudié est `ashhart/HKV` ; d'autres portent le même nom (SOURCES.md, partie F).
