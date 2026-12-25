# language: fr
Fonctionnalité: Attention à têtes partagées
  Un jeton lit les jetons qu'il voit. Les résultats attendus viennent d'un
  oracle Python qui ne partage aucun code avec le moteur. Ils sont écrits en
  mots de 32 bits : le même calcul doit donner les mêmes mots sur toutes les
  machines.

  @implemented @bdd_c01_score_scale
  Scénario: Échelle des scores
    Étant donné les 13 tailles de tête de l'oracle
    Quand je construis la forme de l'attention
    Alors chaque échelle est le mot de l'oracle
    Et une tête de 1, 4, 16, 64 ou 256 valeurs donne exactement 1, 1/2, 1/4, 1/8 ou 1/16
    Et l'échelle est l'inverse de la racine : pour une tête de 6 ou de 7 valeurs, la racine de l'inverse est un mot au-dessus ou un mot au-dessous
    Et une taille au-delà de 16 777 216 est d'abord arrondie à un nombre 32 bits : l'échelle de 17 236 289 valeurs est celle de 17 236 288
    Et sur une machine 64 bits la taille est arrondie une seule fois : l'échelle de 2^53 + 2^29 + 1 valeurs est celle de 2^53 + 2^30, de mot 323504f2, et non celle de 2^53, de mot 323504f3, que donnent deux arrondis ; la plus grande taille, 2^64 - 1, a l'échelle 2^-32
    Et le modèle épinglé, 16 têtes de requêtes sur 8 têtes de clés de 128 valeurs, a l'échelle de mot 3db504f3, des lignes de 2048 requêtes et de 1024 clés

  @implemented @bdd_c02_shares_of_one_head
  Scénario: Parts qu'une tête prend à chaque jeton visible
    Étant donné les requêtes d'un jeton et les clés des jetons qu'il voit
    Quand j'écris les parts d'une tête
    Alors chaque mot des 21 cas est celui de l'oracle, soit 101 parts
    Et chaque part est entre 0 et 1, et les parts d'une tête valent ensemble 1 à 2^-22 près
    Et un seul jeton visible reçoit exactement 1
    Et 3 ou 7 jetons de même score reçoivent chacun le nombre 32 bits le plus proche de 1/3 ou de 1/7
    Et pour les produits 2^24, 1 et -2^24, la somme sur 64 bits garde le 1 : les parts ont les mots 3f1f597f et 3ec14d03
    Et pour les produits 2^60, 1 et -2^60, ajoutés dans l'ordre, le 1 est perdu : deux parts de 1/2
    Et pour les produits 2^60, -2^60 et 1, puis 1, 2^60, -2^60 et 1, un 1 est gardé : les additions partent du premier produit et se font une par une
    Et l'inverse de la somme des exponentielles est arrondi à 64 bits puis à 32 bits : pour les scores 0, -0,5045885 et -15,71312 la première part a le mot 3f1fa01e, alors que l'inverse exact est au-dessus du milieu des deux nombres 32 bits
    Et deux scores très éloignés donnent exactement 1 et exactement zéro
    Et parmi les cas figurent la première et la dernière tête du modèle épinglé avec 9 jetons visibles, et sa tête 7 avec 33

  @implemented @bdd_c03_attention
  Scénario: Attention d'un jeton sur les jetons qu'il voit
    Étant donné les requêtes d'un jeton, et les clés et les valeurs des jetons qu'il voit
    Quand il lit ces jetons
    Alors chaque mot des 18 cas est celui de l'oracle, soit 4 154 valeurs
    Et la ligne de travail contient au retour les parts de la dernière tête
    Et avec un seul jeton visible chaque tête rend les valeurs de ce jeton, sauf qu'un zéro négatif revient positif
    Et deux jetons de même score, de valeurs 1, 2 et 3, 4, donnent leur moyenne : 2 et 3
    Et une part d'exactement 1 rend les valeurs de son jeton
    Et quatre parts de 1/4 sur des produits 2^24, 1, -2^24 et 0 donnent exactement 1 : la somme sur 64 bits garde le 1
    Et avec 2^60 à la place de 2^24, ajoutés dans l'ordre, le 1 est perdu : le résultat est zéro
    Et les produits 2^60, -2^60, 1 et 0, puis 1, 2^60, -2^60 et 1, donnent 1 : les additions partent du premier produit et se font une par une
    Et deux parts de 1/2 du plus grand nombre 32 bits rendent ce nombre
    Et parmi les cas figure le modèle épinglé avec 9 et avec 5 jetons visibles

  @implemented @bdd_c04_shared_heads
  Scénario: Têtes de requêtes qui partagent une tête de clés et de valeurs
    Étant donné 4 têtes de requêtes sur 2 têtes de clés et de valeurs, 3 jetons visibles, et la même requête dans les têtes 0, 1 et 2
    Quand le jeton lit ces jetons
    Alors les têtes 0 et 1, qui partagent une tête de clés, donnent les mêmes mots, et la tête 2, qui lit l'autre, en donne d'autres
    Et changer une tête de clés et de valeurs dans chaque jeton laisse leurs mots aux têtes qui lisent l'autre, et change ceux des têtes qui la lisent
    Et avec une tête de requêtes par tête de clés, on retrouve les mots des têtes 0 et 3
    Et avec la forme du modèle épinglé, chaque paire de têtes calculée seule sur sa tête de clés et de valeurs donne les mots de l'ensemble

  @implemented @bdd_c05_chain_of_a_block
  Scénario: Enchaînement d'un bloc du modèle épinglé
    Étant donné la forme et les positions du modèle épinglé, des gains, les requêtes du dernier jeton, et les clés et les valeurs de tous les jetons
    Quand je normalise les clés et les requêtes tête par tête, puis les fais tourner à la position de leur jeton, puis demande l'attention
    Alors les 2048 valeurs de chacun des 2 cas sont celles de l'oracle
    Et le premier cas a 5 jetons à partir de la position 0, le second 3 jetons à partir de la position 32 765

  @implemented @bdd_c06_refusals
  Scénario: Refus des formes, des longueurs et des valeurs invalides
    Étant donné une forme, des lignes ou des valeurs invalides
    Quand je demande une forme, les parts d'une tête ou l'attention
    Alors une forme est refusée pour un nombre nul, chacun seul, ou pour des têtes de requêtes que les têtes de clés ne divisent pas (InvalidShape), puis pour une ligne de têtes trop longue pour être comptée (SizeOverflow)
    Et les plus longues lignes qui se comptent sont acceptées
    Et les parts sont refusées pour une tête qui n'est pas une tête de requêtes (RowOutOfRange), puis pour des longueurs incohérentes (InvalidLength), puis pour une requête ou une clé infinie ou NaN (NonFiniteInput), sans rien écrire
    Et l'attention est refusée pour les mêmes longueurs, pour des valeurs qui ne sont pas aussi nombreuses que les clés ou pour un résultat qui n'a pas la longueur des requêtes (InvalidLength), puis pour une requête, une clé ou une valeur infinie ou NaN (NonFiniteInput), sans rien écrire
    Et chaque longueur fautive est essayée seule, et la valeur fautive est la dernière de sa ligne, y compris dans une tête que l'appel ne lit pas
    Et un score qui sort des nombres 32 bits donne NonFiniteOutput, dans le dernier jeton visible : un produit infini, deux produits infinis de signes opposés, puis une somme trop grande
    Et un résultat qui sort des nombres 32 bits donne NonFiniteOutput : deux parts dont la somme dépasse un peu 1 et deux fois le plus grand nombre, y compris dans la seule dernière valeur de la dernière tête
