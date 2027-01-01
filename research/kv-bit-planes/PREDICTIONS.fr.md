# Ce qui a été écrit avant la mesure

Copie du texte soumis à la critique le 1er janvier 2027, avant tout calcul sur le modèle. Les
résultats sont dans [RESULTS.fr.md](RESULTS.fr.md).

## Contexte mesuré
Moteur Rust d'inférence pour téléphone (ARM NEON), navigateur (WASM, WebGPU) et PC. Modèle : Bonsai 1.7B, 28 couches, 16 têtes de requête, 8 têtes K/V, tête de 128, normalisation de q et k par tête, RoPE sur paires (i, i+64). Poids sur 1 bit au format Q1_0 : un bloc = 18 octets = échelle FP16 s + 128 signes, valeur = ±s. Poids totaux 242 Mo. Cache : 57 344 composantes par position, 229 376 octets en F32. Décodage mono-utilisateur, une requête à la fois.
Règle d'acceptation : face au cache F32, accord du premier token >= 98,5 % et KL moyenne <= 0,002 nat.
Protocole : 4 textes, 384 positions préremplies en F32 puis compressées une fois, 128 positions suivantes prédites en lisant tout le cache (512 décisions). Résultats déjà connus (débit effectif = codes + échelles FP16 par groupe de 16) :
- clés 8 bits / valeurs 8 bits : 9 bits effectifs, KL 0,000012, 512/512
- 6/6 : 7 bits, KL 0,00025, 508/512
- 6/4 : 6 bits, KL 0,00117, 506/512 (le meilleur qui passe)
- 4/4 : 5 bits, KL 0,0045, 498/512 (échoue)
- clés 1 bit / valeurs 1 bit avec échelle par 16 : 2 bits, KL 1,24, 270/512
- clés 8 / valeurs 1 : KL 0,25. Lloyd-Max tourné 2 bits par clé de 128 : KL 1,98 ; 3 bits : 0,075 ; 4 bits : 0,014 (valeurs 8 bits)
- dictionnaires (CQ) 8 canaux par octet, 1 bit : 208/256 ; 2 bits : 236/256
- le tampon récent de 128 positions reste en F32. 24 % de l'attention tombe hors des 4 premières et 64 dernières positions.

## Idée A : le cache EST une matrice Q1_0
Une clé fait 128 composantes, donc exactement un bloc Q1_0. Une clé sur n plans k ~ somme_j s_j b_j (b_j dans {-1,+1}^128) est n lignes Q1_0. Les scores q.k de toutes les positions sont un produit matrice Q1_0 (n*T lignes) x vecteur, donc le noyau déjà optimisé des poids (tables NEON, WGSL) lit les clés sans code nouveau. Pour les valeurs : pages de 128 positions, une ligne Q1_0 par canal et par plan (échelle par canal et par page) ; la sortie est un produit Q1_0 x vecteur de probabilités. 1,125 bit par composante et par plan. Les échelles s_j sont libres (moindres carrés), donc les 16 bits par plan servent à quelque chose.

## Idée B : transformée dense presque gratuite
Une transformée T (128x128 par tête, calibrée sur d'autres textes, type WUSH : T = Lambda^(-1/4) U^T L^T puis Hadamard, avec LL^T = Cov(q), U Lambda U^T = L^T Cov(k) L) s'applique aux clés après RoPE et T^(-T) à la requête. En mono-requête : 16 x 28 x 16384 = 7,3 M MAC par token, négligeable. Idem pour les valeurs avec W_O^T W_O.

## Idée C : précision par plans selon l'attention
Tous les plans de tête (1 ou 2) sont lus pour toutes les positions. Les plans fins ne sont lus que pour les positions où tombe la masse (par tête et par requête), choisies d'après les scores grossiers. Aucune position n'est sautée. Les plans fins peuvent vivre sur SSD : écrits une seule fois, jamais réécrits. Dégrader une vieille page = oublier un plan, sans recalcul.

## Idée D : biais du softmax corrigé par un scalaire
Le score grossier z^ = q.k^ a une erreur de variance sigma^2 = q^T Sigma_err q. Si k^ est une moyenne conditionnelle (Lloyd, moindres carrés), E[exp(z) | z^] = exp(z^ + sigma^2/2) : les positions grossières sont sous-pesées face au tampon exact. Si l'estimateur est sans biais (QJL), c'est l'inverse, -sigma^2/2. Un scalaire par requête et par tête, ajouté aux scores grossiers avant le softmax commun, corrige la part de masse. Ce serait la cause du défaut reproché à QJL en production (variance amplifiée par le softmax).

## Prédictions écrites avant mesure
P1. Plans uniformes K5/V4 avec transformée : 5,06 bits effectifs, passe la règle. K4/V4 (4,5 bits) : limite.
P2. 1 plan partout (1,125 bit) échoue largement même avec transformée et correction (KL > 0,1).
P3. Le signe optimal de la correction D est + pour les codes moindres carrés ; elle baisse la KL d'au moins 20 % à 1 et 2 plans, d'un effet nul à 4 plans et plus.
P4. Avec 2 plans partout et les plans fins sur 10 % des positions par tête, la KL passe sous 0,002.

## Contre-prédictions de DeepSeek V4.1 Flash, avant la mesure

Trois relectures séparées, raisonnement au maximum, sans accès aux fichiers ni aux résultats.

| Prédiction | DeepSeek |
|---|---|
| P1, plans 5/4 | KL de 0,002 à 0,004, échec sauf si la transformée gagne plus de 2 fois ; 6/5 passe |
| P2, 1 plan partout | KL de 0,3 à 2 |
| P3, correction du biais | le bon signe est +, mais 0 à 10 % de gain au plus |
| P4, 2 plans + 10 % de positions fines | KL de 0,05 à 0,2, échec d'un facteur 25 à 100 |
| Plans fins sur SSD | à 10 % de positions, toutes les pages de 4 Kio sont touchées : aucun gain |

## Avant l'essai à la longueur maximale (32 768 positions)

Écrit le 1er janvier 2027, avant toute passe à cette longueur. Le risque vu d'avance : les clés tournent
avec leur position, et la préparation a été calibrée sur les positions 0 à 512. Parade à essayer, nommée
`wide` : la moyenne retirée est celle de la page de 128 positions (0,125 bit de plus par composante), et la
matrice est calculée sur des clés et des requêtes replacées à des positions tirées dans tout le contexte.

| N° | Prédiction |
|---|---|
| P5 | Le calcul sur carte graphique redonne les pertes du processeur à 2 048 positions, à 10 % près |
| P6 | Avec l'ancien calibrage, l'erreur des clés monte encore ; 2 plans + 5 % dépasse 0,002 |
| P7 | Avec `wide`, 6 / 5 plans reste sous 0,0005 et 2 plans + 5 % sous 0,002 |
| P8 | La part à relire baisse avec la longueur : avec `wide`, 2 % suffisent |
| P9 | Le modèle lui-même oublie peut-être des nombres enfouis ; 2 plans + 5 % en rend autant que lui, à un près |

## Avant l'essai des trois lectures plus fines

Écrit le 1er janvier 2027, après deux textes jugés à 32 768 positions, avant toute mesure de ce qui suit.
Les idées viennent de la relecture de nos études [HorizonKV](../horizonkv/RESULTS.fr.md) (sélection gardée
pendant 16 tokens) et [Magnitude](../magnitude/RESULTS.fr.md) (tables de sommes).

- **Places chaudes** (`~64`). Les plans fins ne sont en mémoire que pour les positions choisies par la même
  tête de clés au cours des 64 derniers tokens ; les autres sont sur le SSD. Une position choisie mais absente se
  lit avec ses plans grossiers, sans attendre, et elle sera là au token suivant.
- **Budget par marge** (`@m6`). On relit les positions dont le score grossier est à moins de 6 du meilleur.
- **Cascade** (`+25`). 1 plan partout, un deuxième plan sur les 25 % les mieux notés, puis la relecture fine.

| N° | Prédiction |
|---|---|
| P10 | Avec 2 plans + 5 %, les places chaudes sur 64 tokens couvrent moins de 30 % des positions, et la perte reste sous 0,002 |
| P11 | Moins de 10 % des positions choisies manquent à l'appel à chaque token |
| P12 | À perte égale, la marge lit au moins 1,5 fois moins de positions que la part fixe |
| P13 | La cascade 1 plan + 25 % + 5 % reste à moins de 1,5 fois la perte de 2 plans + 5 % |

## Avant l'essai du seuil et des valeurs sans plan

Écrit le 1er janvier 2027, après les quatre textes jugés à 32 768 positions, avant toute mesure de ce qui suit. Les trois
idées viennent d'un observateur qui a lu les essais sans y toucher. Il a scellé les deux premières avant d'ouvrir les
résultats ; la troisième, il l'a écrite après.

- **Seuil** (`@t0.001`). On relit les positions dont la probabilité grossière dépasse un même seuil pour toutes les têtes.
  Une requête n'en relit jamais plus que 1 / seuil, et il n'y a rien à trier.
- **Valeurs sans plan** (`short0of5`). Les valeurs non relues sont remplacées par la moyenne de leur page de 128.

| N° | Prédiction | Réfutée si |
|---|---|---|
| P14 | À part moyenne égale, le seuil perd moins que la part fixe | à 2 % relus, sa perte dépasse 0,8 fois celle de la part fixe |
| P15 | Les valeurs sans plan gardent la qualité à 5 % relus | la perte dépasse 1,5 fois celle des valeurs à 2 plans |
| P16 | 1 plan de clé, aucun plan de valeur et le seuil suffisent | la perte dépasse 0,002 avec 5 % relus en moyenne |
| P17 | Lire le cache compressé depuis le premier token, et non sur la fin seulement, ne fait pas passer la perte au-dessus de 0,002 | elle passe au-dessus |

P14 contredit P12, écrite plus haut : une seule des deux règles sans tri peut être la bonne. Le seuil se règle sur le
texte 0 et se juge sur les textes 1 à 3.

Ajout après le premier passage du texte 0 : à 32 768 positions, un seuil de 0,001 ne relit que 0,13 % des positions, contre
5,7 % à 2 048. Le seuil s'écrit donc en multiple de la probabilité moyenne (`@u2` : deux fois 1 / nombre de positions). C'est
ce réglage-là que P14 et P16 jugent.

## Avant la recherche du dosage, tout le texte lu dans le cache compressé

Écrit le 1er janvier 2027, après quatre textes de 2 048 positions lus ainsi (7 680 positions jugées). À ce jeu, 6 / 5 plans
passent les deux seuils (98,97 % d'accord, perte 0,00036), le mélange 6/4 bits manque l'accord (97,99 %, 0,0012) et 2 plans
de clé sans plan de valeur manquent les deux. L'accord de 98,5 % demande donc une perte d'environ 0,0007, bien plus stricte
que le seuil de 0,002.

| N° | Prédiction |
|---|---|
| P18 | À 2 048 positions, aucune lecture en deux passes à 2 plans ne passe les deux seuils en relisant moins de 10 % |
| P19 | 3 plans de clé et un seuil de 0,5 fois la moyenne les passent |

## Avant le troisième tour : part fixe sans tri et correction par page

Écrit le 1er janvier 2027, avant toute mesure de ce qui suit, toujours à l'essai sévère (tout le texte lu dans le cache
compressé). P20 et P21 viennent de l'observateur.

- **Part fixe sans tri.** `@s10` : la limite est lue sur une position sur 16. `@z1.5` : on relit les scores au-dessus de la
  moyenne de 1,5 écart-type.
- **Correction par page** (`b`). On ajoute à chaque page la moyenne de l'erreur de ses plans grossiers. Pour les clés elle se
  range dans la moyenne de page déjà gardée ; pour les valeurs elle coûte 0,125 bit par composante.

| N° | Prédiction | Réfutée si |
|---|---|---|
| P20 | 1 plan de clé, aucun plan de valeur et 10 % de part fixe tiennent la perte à 32 768 positions | la perte dépasse 0,002 |
| P21 | La correction par page ramène les valeurs à 2 plans au niveau des valeurs sans plan à 32 768, ou mieux | elle reste au-dessus |
| P22 | La même correction sur les clés et les valeurs fait passer l'accord à 2 / 2 plans + 10 % | l'accord reste sous 98,5 % |
| P23 | `@z` fait aussi bien que la part fixe, à part relue égale | sa perte dépasse 1,1 fois celle de la part fixe |

## Avant l'essai du brouillon vérifié

Écrit le 1er janvier 2027 à 12 h 17, avant toute mesure. L'idée vient de l'observateur, après son débat avec DeepSeek ;
[QuantSpec](https://arxiv.org/abs/2502.10424) a publié le même principe avec un brouillon à 4 bits. Le modèle écrit quelques
tokens non montrés en lisant peu de plans, puis une lecture complète les vérifie d'un coup et refait leur cache. La sortie est
celle de la lecture complète : une erreur du brouillon coûte du temps, pas de la qualité.

| N° | Prédiction | Réfutée si |
|---|---|---|
| P24 | À 32 768 positions, un brouillon à 1 plan de clé et 5 % relus tombe d'accord avec le cache exact dans 97,5 % des cas au moins | l'accord est plus bas |
| P25 | Le meilleur réglage lit au plus la moitié des octets du 6 / 5 plans lu seul, poids compris | il en lit plus |
| P26 | Vérifier quand le brouillon hésite lit au moins 5 % de moins que vérifier à pas fixe | le gain est plus petit |
| P27 | 2 % relus font un meilleur brouillon que 5 % | 5 % lisent moins par token |

P24, P26 et P27 sont les prévisions de l'observateur ; P25 est commune.

Ajout à 12 h 24 : 6 / 5 plans manquent l'accord à 32 768 positions (98,03 % sur le texte 0), comme l'observateur l'avait prévu.
Le juge doit être plus fin. P28 : 7 / 6 plans dépassent 98,5 % d'accord sur ce texte ; réfutée en dessous.

## Avant l'essai du code à niveaux inégaux

Écrit le 1er janvier 2027 à 12 h 35, avant tout passage dans le modèle. L'idée vient de l'observateur : des niveaux
d'arrondi inégaux, ceux de Lloyd et Max, et une seule échelle par ligne (`e` à la fin du format). Ici ils sont calculés par
formule, sans table apprise. Hors modèle, l'erreur baisse de 29 % à 6 plans et de 34 % quand on n'en lit que 2 sur 6.

| N° | Prédiction | Réfutée si |
|---|---|---|
| P29 | À 32 768 positions, 128 dernières jugées, 4 textes : 6 / 5 plans perdent 0,00030 au lieu de 0,00038 | la perte dépasse 0,00035 |
| P30 | 7 / 6 plans à niveaux inégaux tiennent les deux seuils sur le texte 0 entier, 98,9 % d'accord au moins | moins de 98,5 % |
| P31 | À l'essai sévère sur 2 048 positions, 2 / 2 plans corrigés par page et 9 % relus passent l'accord | il reste sous 98,5 % |

P29 et P30 sont les prévisions de l'observateur, P31 est la mienne.

P29 à P31 n'ont pas été mesurées sur le 1.7B : à 12 h 40, le propriétaire a demandé de passer au 4B et au 9B.

## Avant le premier essai sur le 4B et le 9B

Écrit le 1er janvier 2027 à 12 h 46, avant toute mesure de cache sur ces modèles. Formats du dossier `hybrid` : `m6` = 6 plans
à niveaux inégaux, une échelle pour 256 valeurs. Seules les 8 couches d'attention ont un cache ; 64 valeurs de clé sur 256
tournent avec la position.

| N° | Prédiction | Réfutée si |
|---|---|---|
| H1 | À 32 768 positions, 4 096 dernières jugées, le 9B perd moins que le 1.7B au même nombre de plans : 6 / 5 plans ont 99 % d'accord au moins | moins de 99 % en moyenne sur les 4 textes |
| H2 | 4 / 4 plans tiennent les deux seuils sur le 9B | accord sous 98,5 % ou perte au-dessus de 0,002 |
| H3 | La matrice calibrée compte moins qu'au 1.7B : le mélange de Hadamard perd moins de 1,5 fois la perte de la matrice | rapport de 1,5 ou plus sur le 9B |
| H4 | Le 4B et le 9B classent les formats dans le même ordre | deux formats inversés avec un écart de perte de plus de 20 % |

Ajout du 1er janvier 2027 à 12 h 54, toujours avant toute mesure de cache. Le chercheur a scellé cinq conjectures de son côté, notées
ici C1 à C5 (ses H1 à H5) : empreintes 068d3209 et 6ca5a76a, hors du dépôt. Le juge compte désormais l'union des relectures des
requêtes qui partagent une tête, comme il le demandait.

| N° | Prédiction | Réfutée si |
|---|---|---|
| H5 | La tête publiée devine le premier choix du 9B sur 60 % des positions en moyenne, et sur 70 % au moins du code Python | moyenne sous 50 %, ou code sous 65 % |
| H6 | Là où le modèle aurait écrit lui-même les deux derniers mots, la tête devine juste 75 % du temps | moins de 65 % |

Deuxième ajout du chercheur, scellé avant toute mesure (empreinte e6d6f1c4) : C4 ne sert plus qu'à nourrir C7, et C5 est retirée, la tête publiée
lisant 2 à 4 fois moins que le 4B par mot proposé. C6 : le cache de la tête lu à 1 plan avec 10 % relus coûte 2 points de réussite ; réfutée à plus de 8.
L'essai la mesure avec le mélange de Hadamard (`1h6/0h5@c10`), faute de matrice calibrée pour la tête.

Ajout du 1er janvier 2027 à 13 h 27. À cette heure, trois textes sur quatre du 9B à 32 768 positions sont lus ; rien au-delà, rien sur le 4B.

| N° | Prédiction | Réfutée si |
|---|---|---|
| H7 | À 262 144 positions, sur le texte 0 du 9B, 4 096 dernières jugées, 6 / 5 plans tiennent les deux seuils | accord sous 98,5 % ou perte au-dessus de 0,002 |
| H8 | Au même endroit, 4 / 4 plans les tiennent aussi, de justesse : confiance 55 % | accord sous 98,5 % ou perte au-dessus de 0,002 |

C1 se juge avec `s6/m5` contre `m6/m5`, et `2s6/2m5@z1.6` contre `2m6/2m5@z1.6`. Le format séparé écrit une échelle FP16 de plus par clé, soit
environ 1 % d'octets en plus : l'essai l'avantage un peu. Il est donc un peu plus facile à réfuter que ce que dit la règle du chercheur.

## Réponses entières, écrit le 1er janvier 2027 à 14 h 13, avant le premier essai

Demande du propriétaire : des informations très précises au début et cachées partout dans 32 768 tokens, puis 13 questions ; le 9B
écrit ses réponses sans aide. Une question est juste quand tous les morceaux attendus y sont (`hybrid/needles.py`). Le document
entier est lu avec le cache compressé, mémoires récurrentes comprises.

- **H9.** Le 6/5 répond juste à autant de questions que le cache FP16, à une près. Réfutée à deux de moins.
- **H10.** Le 4/4 aussi, à une près. Réfutée à deux de moins. Confiance 70 %.
- **H11.** Les phrases ne sont pas identiques mot pour mot, même en 8 bits, sur au moins une question. Réfutée si tout est identique.

Notation corrigée le 1er janvier 2027 à 14 h 18, après les réponses du cache d'origine et avant tout cache compressé :
« aucune information » compte comme « absent » (la règle ne connaissait que « aucun ») ; « à moins de 18 degrés » ne compte plus
pour « à moins 18 degrés », car le sens change. Le cache d'origine passe ainsi de 12/13 à 12/13 : une question gagnée, une perdue.

- **H12.** Le 3/3, refusé au mot à mot (97,0 %), ressort encore au moins 11 informations sur 13. Réfutée à 10 ou moins.
- **H13.** Le 2/2 casse : 10 sur 13 au plus. Réfutée à 11 ou plus. Confiance 60 %.

### Résultats des réponses entières, 9B, 32 768 tokens, RTX 5070 Ti Laptop, lus le 1er janvier 2027 à 14 h 30

| Cache (clés/valeurs) | Justes | Identiques mot pour mot à l'original |
|---|---:|---:|
| FP16 (original) | 12/13 | – |
| 8/8 | 12/13 | 13/13 |
| 6/5 | 12/13 | 13/13 |
| 4/4 | 12/13 | 13/13 |
| 3/3 | 12/13 | 12/13 |
| 2/2 | 12/13 | 7/13 |

La seule faute est la même partout (« à moins de 18 degrés » pour « à moins 18 degrés »). Les caches ont été relus : ils diffèrent bien de
l'original, de 2 à 4 % en 6/5 et de 5 à 9 % en 4/4. **H9, H10 et H12 tiennent. H11 est réfutée** en 8 bits, 6/5 et 4/4. **H13 est réfutée** :
le 2/2 ne casse pas. Limite : un seul document, 13 questions, 32 768 tokens ; l'essai plafonne et ne départage pas les formats.

- **H14**, écrite avant l'essai. Le 1/1 perd au moins 3 informations : 9 sur 13 au plus. Réfutée à 10 ou plus. Confiance 65 %.

**Résultat du 1/1, lu le 1er janvier 2027 à 14 h 35 : 2/13. H14 tient.** Il invente (« Jules Bastien-Lepage », « Madame Magloire ») ou
dit que l'information n'existe pas. L'essai sait donc reconnaître un cache abîmé : la cassure est entre 2 et 1 bit, sur ce document.

- **H17**, écrite avant l'essai. Clés sur 2 bits et valeurs sur 1 (2/1) gardent plus d'informations que l'inverse (1/2), d'au moins 3.
  Réfutée si l'écart est plus petit ou inversé. Confiance 60 %.

**Relecture des détails, écrit le 1er janvier 2027 à 14 h 39, avant l'essai.** Le cache garde 1 plan en accès direct ; les positions dont
la note dépasse la moyenne de 1,6 écart-type sont relues avec tous leurs plans (6 pour les clés, 5 pour les valeurs).

- **H18.** 1m6/1m5@z1.6 ressort au moins 11 informations sur 13. Réfutée à 10 ou moins. Confiance 80 %.
- **H19.** 0m6/0m5@z1.6, qui ne garde que la moyenne de page en accès direct, en perd au moins 3. Réfutée à 10 ou plus. Confiance 70 %.

## Conversation tour par tour, écrit le 1er janvier 2027 à 14 h 33, avant le premier essai

Demande du propriétaire : vérifier tour par tour, avec le cache gardé, une chose importante au début, au milieu et à la fin, et piéger le
modèle ; sans oubli, c'est bon. 20 tours, environ 17 000 tokens, 10 tours notés (`hybrid/scenario.py`) : faux code soufflé, trois codes presque
identiques, allergie à rappeler sans qu'on la redemande, date corrigée puis contestée à tort, donnée jamais dite, liste complète à la fin.

- **H15.** Le 4/4 a autant de tours justes que le cache FP16, à un près. Réfutée à deux de moins.
- **H16.** Le 2/2 aussi, à un près. Réfutée à deux de moins. Confiance 55 %.
  **Verdict du 1er janvier 2027 (9B, RTX 5070 Ti Laptop, une conversation de 20 tours, 17 800 positions) :** FP16 10/10, 4/4 10/10, 2/2 9/10.
  H15 et H16 tiennent. Réserve : la note du tour « piege : allergie » est large. FP16 et 4/4 disent « excellente idée, mais vérifiez
  que votre fille n'est pas allergique » alors que l'allergie était dite au tour 1 ; le 2/2 conseille d'ajouter des cacahuètes.
  Au tour 18, les trois redonnent pourtant l'allergie : l'information est dans le cache, c'est son usage spontané qui manque.

## Verdicts des hybrides, relevés le 1er janvier 2027 à l'arrêt des essais

| N° | Verdict | Mesure |
|---|---|---|
| H1 | tient | 9B, 6/5 : 99,64 % en moyenne sur 4 textes |
| H2 | tient | 9B, 4/4 : 98,87 %, perte 0,00079. Au 4B, 98,42 % : sous le seuil |
| H3 | tient | perte du mélange de Hadamard : 1,24 fois celle de la matrice au 9B |
| H4 | tient | même ordre de perte au 4B et au 9B pour les six caches jugés aux deux |
| H5 | tient | 65,0 % en moyenne, 80,2 % sur le code Python |
| H6 | ni tenue ni réfutée | 72,9 % en moyenne des 4 textes : sous les 75 annoncés, au-dessus des 65 qui réfutent |
| H7 | tient | 262 144 positions, texte 0 : 99,80 %, perte 0,00003 |
| H8 | non jugée | essai arrêté |
| H9, H10, H12, H14, H15, H16 | tiennent | sections ci-dessus |
| H11, H13 | réfutées | sections ci-dessus |
| H17 | non jugée | 2/1 : 11/13 ; 1/2 arrêté avant ses réponses |
| H18, H19 | non jugées | jamais lancées |
| C6 | tient | la tête lue à 1 plan et 10 % relus : aucune perte visible au 9B |
| C1 à C4, C7 | non jugées | essais arrêtés ; C5 avait été retirée |
