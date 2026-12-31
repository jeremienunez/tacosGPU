# language: fr
Fonctionnalité: Réglages du moteur, les mêmes à la ligne de commande, dans l'API et dans le worker
  Chaque réglage est décrit une fois : son nom, son type, sa valeur par défaut, ses
  bornes et les valeurs proposées. La ligne de commande, l'API Rust et le worker
  lisent cette table. Un réglage fautif est refusé par son nom, avant l'ouverture du
  modèle, et aucune valeur n'est corrigée en silence. La borne haute du contexte est
  la longueur que le fichier du modèle déclare : elle seule attend son répertoire.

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

  @implemented @bdd_n05_file_bound
  Scénario: Prendre la borne du contexte dans le fichier
    Étant donné chaque fichier admis et la longueur de contexte qu'il déclare
    Quand je demande cette longueur, puis une de plus
    Alors la première n'est refusée que si la mémoire manque, avec la raison
    Et la seconde est refusée avant tout calcul, par le nom du réglage et la valeur du fichier

  @implemented @bdd_n06_set_syntax
  Scénario: Changer un réglage par --set
    Étant donné chaque réglage de la table
    Quand je le donne par `--set nom=valeur`
    Alors l'effet est celui de son option
    Et la trace des réglages écrit la même valeur et la même origine

  @implemented @bdd_n07_set_faults
  Scénario: Refuser un --set fautif
    Étant donné un `--set` au nom inconnu, sans valeur, écrit deux fois, ou donné en même temps que son option
    Quand je lance la commande
    Alors elle est refusée avant l'ouverture du modèle, par le nom du réglage

  # Tenu par scripts/tests/test_literals.py : le registre ne compte que les tests Rust.
  @planned @bdd_n08_no_model_value
  Scénario: Ne porter aucune valeur de modèle dans le moteur
    Étant donné les fichiers de la ligne de commande et du module web qui servent le 1.7B et lisent ses valeurs dans son fichier
    Quand le contrôle « rien en dur » les lit
    Alors aucune longueur de contexte, aucun nombre de blocs et aucune largeur n'y est écrit hors d'une constante de format
    Et un nombre planté dans l'un d'eux fait échouer le contrôle, qui le nomme
