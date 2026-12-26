# language: fr
Fonctionnalité: Un token dans un bloc, et les scores de sortie
  Un bloc prend l'état d'un token, en tire ses requêtes, sa clé et sa valeur,
  mélange les valeurs des tokens qu'il voit, puis passe par la couche
  feed-forward. Chaque étape est un opérateur des tranches précédentes ; la seule
  opération nouvelle est le produit d'une table par une rangée. Les valeurs
  attendues viennent d'un script Python qui ne partage aucun code avec le moteur
  et qui tient chaque résultat face à une arithmétique exacte.

  @implemented @bdd_b01_table_by_row
  Scénario: Multiplier chaque table du petit modèle par une rangée
    Étant donné les poids du petit modèle, dont le fichier est octet pour octet celui du relevé
    Quand je multiplie chacune des 15 tables par la rangée tirée pour elle
    Alors chaque résultat a l'empreinte que le script Python a relevée
    Et la table des tokens, multipliée par les cinq rangées écrites en toutes lettres, donne mot pour mot les résultats relevés
    Et une somme qui sort des 32 bits en cours de route puis y revient est un résultat comme un autre

  @implemented @bdd_b02_product_refused
  Scénario: Un produit refusé
    Étant donné chaque table du petit modèle
    Quand je lui donne une rangée ou une sortie d'une autre longueur
    Alors le produit est refusé, la sortie intacte
    Et une rangée dont la dernière valeur est infinie ou n'est pas un nombre est refusée, la sortie intacte
    Et une longueur fautive passe avant une valeur fautive
    Et une rangée des plus grandes valeurs finies donne un résultat qui sort des 32 bits : refusé
    Et le plus grand résultat fini est accepté, et une somme qui le dépasse à la dernière ligne seulement est refusée
    Et un produit infini est refusé, comme l'infini moins l'infini

  @implemented @bdd_b03_tokens_through_blocks
  Scénario: Trois tokens traversent les deux blocs du petit modèle
    Étant donné trois tokens du petit modèle, aux positions 0, 3 et 11
    Quand chaque token traverse les deux blocs, en voyant les tokens qui le précèdent
    Alors après chacune des six étapes, l'état, la clé et la valeur du token ont l'empreinte relevée par le script Python
    Et les mêmes mots sortent quand la rangée de travail et la place du token ne contenaient aucun nombre
    Et les clés et les valeurs des tokens précédents restent intactes
    Et un quatrième token à la plus grande position que 32 bits tiennent, puis un état de zéros, ont devant le premier bloc les empreintes relevées
    Et le deuxième token, à la même position et depuis le même état mais sans voir le premier, sort du premier bloc avec un autre état, celui que le script a relevé pour lui seul, et avec la même clé et la même valeur
    Et aux positions 16 777 216 et 16 777 217, qu'un nombre flottant à 32 bits ne sépare plus, le bloc donne les mêmes mots, et d'autres à la position d'avant comme à celle d'après

  @implemented @bdd_b04_block_refused
  Scénario: Un bloc refuse les longueurs fautives, puis les valeurs fautives
    Étant donné le deuxième token du texte, devant le premier bloc qui a déjà vu le premier
    Quand je donne un état, des clés, des valeurs ou une rangée de travail d'une longueur fautive
    Alors le bloc refuse, et rien n'est écrit
    Et un état, une clé ou une valeur d'un token précédent dont la dernière valeur est infinie ou n'est pas un nombre est refusé, et rien n'est écrit
    Et une longueur fautive passe avant une valeur fautive
    Et un état des plus grandes valeurs finies est refusé parce que son résultat sort des 32 bits
    Et des valeurs précédentes aussi grandes sont refusées de même, plus loin dans le bloc

  @implemented @bdd_b05_working_row
  Scénario: La longueur de la rangée de travail d'un bloc
    Étant donné la configuration du petit modèle et celle du modèle figé
    Quand je demande la longueur de la rangée de travail pour un nombre de tokens visibles
    Alors le petit modèle en demande 2 688 valeurs et une par token visible, comme le script Python
    Et le modèle figé en demande 22 784 et une par token visible
    Et un nombre de tokens qui fait déborder le compte est refusé, le plus grand compte possible accepté
    Et une rangée de travail plus longue est acceptée, donne les mêmes mots, et sa fin reste intacte

  @implemented @bdd_b06_output_scores
  Scénario: Les scores de sortie de chaque token
    Étant donné l'état de chacun des trois tokens après le dernier bloc
    Quand je demande ses scores de sortie
    Alors les cinq scores sont mot pour mot ceux du script Python
    Et la rangée du token 0, prise telle quelle dans la table, où l'epsilon du fichier pèse, a mot pour mot les scores relevés
    Et une rangée de travail plus longue est acceptée, sa fin intacte
    Et un état, des scores ou une rangée de travail d'une longueur fautive sont refusés, et rien n'est écrit
    Et un état dont la dernière valeur est infinie ou n'est pas un nombre est refusé, et rien n'est écrit
    Et une longueur fautive passe avant une valeur fautive
    Et un état des plus grandes valeurs finies est refusé parce que son résultat sort des 32 bits

  @implemented @bdd_b07_pinned_first_block
  Scénario: Le premier bloc du vrai modèle figé, face aux valeurs d'un autre moteur
    Étant donné le GGUF Bonsai 1.7B figé, en entier, et les 12 tokens des valeurs de référence d'un autre moteur
    Quand chaque token traverse le premier bloc à sa position, en voyant ceux qui le précèdent
    Alors la rangée de chaque token dans la table des tokens a, mot pour mot, l'empreinte relevée
    Et chaque valeur relevée de son état après le bloc, une sur 32, est à moins d'un dix-millième de la nôtre
    Et la taille de son état est à moins de deux dix-millièmes de la taille relevée
    Et les mêmes tokens, tous une position plus loin, restent à ces distances : seuls les écarts entre positions comptent
    Et les mêmes tokens, deux fois plus espacés, s'écartent de plus de mille fois ces distances
