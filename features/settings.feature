# language: fr
Fonctionnalité: Réglages du moteur, les mêmes à la ligne de commande, dans l'API et dans le worker
  Chaque réglage est décrit une fois : son nom, son type, sa valeur par défaut, ses
  bornes et les valeurs proposées. La ligne de commande, l'API Rust et le worker
  lisent cette table. Un réglage fautif est refusé par son nom, avant l'ouverture du
  modèle, et aucune valeur n'est corrigée en silence.

  @implemented @bdd_n01_one_table
  Scénario: Tenir chaque réglage dans une seule table
    Étant donné la table des réglages du moteur
    Quand je la compare à la ligne de commande, à l'API et au worker
    Alors chaque réglage y a un nom, un type, un défaut, des bornes et des valeurs proposées
    Et les trois entrées emploient ce nom
    Et le défaut et chaque valeur proposée respectent les bornes

  @implemented @bdd_n02_refusal_names
  Scénario: Refuser chaque réglage fautif par son nom
    Étant donné chaque réglage de la table
    Quand je le donne sans valeur, deux fois, d'un autre type, juste sous sa borne basse ou juste au-dessus de sa borne haute
    Alors il est refusé avant l'ouverture du modèle, avec son nom et ses bornes
    Et chaque borne elle-même est acceptée

  @implemented @bdd_n03_contradiction
  Scénario: Nommer les deux réglages qui se contredisent
    Étant donné des réglages permis séparément, comme un lot plus long que le contexte
    Quand je les donne ensemble
    Alors la demande est refusée avec les deux noms
    Et aucune valeur n'est corrigée en silence

  @implemented @bdd_n04_defaults
  Scénario: Garder les défauts quand un réglage s'ajoute
    Étant donné les valeurs par défaut relevées avant ce run
    Quand je résous une demande sans aucun réglage
    Alors chaque ancien réglage a sa valeur relevée
    Et la sortie est celle d'une demande qui donne ces mêmes valeurs explicitement
