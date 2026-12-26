# language: fr
Fonctionnalité: Poids d'un modèle, donnés comme les vues que lisent les opérateurs
  Une fois la configuration lue, le moteur donne chaque table et chaque gain du
  fichier comme une vue : rien n'est copié. Chaque poids est contrôlé une fois,
  à la lecture. Les valeurs attendues viennent d'un script Python qui ne partage
  aucun code avec le moteur : il écrit le fichier d'un petit modèle et le relit.

  @implemented @bdd_v01_small_model_views
  Scénario: Lire les vues des poids d'un petit modèle
    Étant donné le fichier d'un petit modèle Qwen3 dense, octet pour octet celui que le script Python a écrit
    Quand je lis ses poids
    Alors chaque table et chaque gain a les tailles et l'empreinte que le script Python a relevées
    Et aucun tenseur n'a les valeurs d'un autre
    Et les blocs 0 et 1 sont donnés, pas le bloc 2 ni le plus grand numéro
    Et la configuration gardée est celle que le répertoire donne seul
    Et un bloc reste lisible une fois le répertoire et son index disparus
    Et les mêmes vues sont lues quand le fichier range ses tenseurs dans un autre ordre

  @implemented @bdd_v02_views_in_operators
  Scénario: Les vues passent telles quelles aux opérateurs qui les lisent
    Étant donné les poids du petit modèle
    Quand je cherche quatre tokens dans la table des tokens
    Et que je normalise une rangée avec chacun des neuf gains, écrit dans une rangée
    Alors chaque résultat est mot pour mot celui du script Python
    Et chaque gain normalise autant de valeurs qu'un bloc lui en donne

  @implemented @bdd_v03_weights_refused
  Scénario: Un fichier coupé ou un poids qui n'est pas un nombre ne donne aucun poids
    Étant donné le fichier du petit modèle, altéré dans ses poids
    Quand je lis ses poids
    Alors un refus de la configuration passe avant tout
    Et chaque tenseur coupé d'un octet est refusé et nommé avec son bloc
    Et un tenseur qui finit exactement avec les octets donnés est entier
    Et de plusieurs tenseurs coupés, le premier dans l'ordre de la table est nommé, pas le premier du fichier
    Et chaque table dont une échelle est infinie ou n'est pas un nombre est refusée et nommée
    Et chaque gain infini ou qui n'est pas un nombre est refusé et nommé
    Et de deux tenseurs fautifs, le premier dans l'ordre de la table est nommé
    Et un fichier coupé est refusé avant qu'une valeur soit lue
    Et les plus grandes et les plus petites valeurs finies sont acceptées et rendues
    Et un gain écrit dans une rangée d'une autre longueur est refusé, la rangée intacte

  @implemented @bdd_v04_pinned_model_weights
  Scénario: Les poids du vrai modèle figé
    Étant donné le GGUF Bonsai 1.7B figé, en entier
    Quand je lis ses poids
    Alors je reçois 197 tables et 113 gains, autant que le manifeste de référence a de tenseurs
    Et leurs tailles sont celles du manifeste, pour 242 357 152 octets, 13 436 752 échelles et 123 904 gains
    Et chaque gain a la somme de contrôle que le lecteur de référence a relevée
    Et chaque table, décodée ligne par ligne puis rangée de nouveau, a la somme de contrôle relevée
    Et la première ligne de chaque table a la somme de contrôle relevée
    Et le répertoire seul donne la configuration, mais aucun poids
