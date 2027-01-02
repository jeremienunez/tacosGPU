# language: fr
Fonctionnalité: Réglages du moteur, les mêmes à la ligne de commande, dans l'API et dans le worker
  Chaque réglage est décrit une fois : son nom, son type, ce qui vaut quand il n'est pas
  donné, ses bornes et les valeurs proposées. La ligne de commande, l'API Rust et le
  worker lisent cette table. Un réglage fautif est refusé par son nom, avant l'ouverture
  du modèle, et aucune valeur n'est corrigée en silence. La borne haute du contexte est
  la longueur que le fichier du modèle déclare : elle seule attend son répertoire.
  Aucun défaut n'est écrit dans le moteur. Le fichier du modèle donne le contexte et la
  génération ; la config de la ligne de commande donne le reste.

  @implemented @bdd_n01_one_table
  Scénario: Tenir chaque réglage dans une seule table
    Étant donné la table des réglages du moteur
    Quand je la compare à la ligne de commande, à l'API et au worker
    Alors chaque réglage y a un nom, un type, ce qui vaut quand il n'est pas donné, des bornes et des valeurs proposées
    Et les trois entrées emploient ce nom
    Et chaque valeur proposée respecte les bornes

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
    Et une capacité que le fichier permet de compter, les places de son répertoire ou les octets de son plus long token, n'est pas une constante de format
    Et un nombre planté dans l'un d'eux, ou l'une de ces capacités récrite, fait échouer le contrôle, qui le nomme

  @implemented @bdd_n09_defaults_from_cli_config
  Scénario: Prendre les défauts dans la config de la ligne de commande
    Étant donné la config par défaut de la ligne de commande
    Quand je lance une commande sans donner un réglage qu'elle porte
    Alors la commande prend la valeur de la config
    Et la trace des réglages dit que la valeur vient de la config par défaut

  @implemented @bdd_n10_option_before_config
  Scénario: Faire passer une option devant la config par défaut
    Étant donné un réglage que la config par défaut porte
    Quand je le donne par son option, puis par --set
    Alors la valeur donnée est prise dans les deux cas
    Et la trace dit d'où elle vient

  # Le défaut planté est éprouvé par scripts/tests/test_literals.py.
  @implemented @bdd_n11_no_default_outside_config
  Scénario: Refuser un défaut ailleurs que dans la config
    Étant donné la table des réglages du cœur
    Quand un appelant de l'API ne donne pas un réglage exigé
    Alors il est refusé par son nom avant tout calcul
    Et le contrôle « rien en dur » échoue si un défaut est planté dans le cœur, le worker, le module web ou une page

  # La ligne de commande a son propre test, et la dernière ligne est tenue avec N08.
  @implemented @bdd_n12_capacities_counted_in_file
  Scénario: Compter les capacités du lecteur dans le fichier
    Étant donné un fichier dont le répertoire et le plus long token dépassent les capacités écrites avant
    Quand je l'ouvre en ligne de commande et dans le module web
    Alors il est lu et son texte est rendu
    Et aucune capacité du lecteur n'est écrite dans le code

  @implemented @bdd_n13_file_gives_context
  Scénario: Prendre le contexte et la génération dans le fichier du modèle
    Étant donné un fichier admis et la longueur de contexte qu'il déclare
    Quand je lance une commande sans donner ni contexte ni quota
    Alors le contexte est la longueur que le fichier déclare, et la génération va jusqu'à la fin du texte ou de ce contexte
    Et la trace des réglages dit d'où vient chacun des deux
    Et un contexte que le budget ne tient pas est refusé avec la raison, sans qu'un plus petit soit pris

  @implemented @bdd_n14_kv_format
  Scénario: Choisir le format du KV
    Étant donné un fichier admis et chaque format de KV que la table des réglages propose
    Quand je demande ce format par son option, puis par --set
    Alors le plan mémoire compte le KV dans ce format, et la trace le nomme
    Et sans format demandé, le KV reste en 32 bits, et la trace dit qui l'a choisi
    Et un budget entre f32 et f16 admet l'un et refuse l'autre
    Et un format que la table ne propose pas est refusé par le nom du réglage
    Et un texte que les 16 bits font continuer autrement a en f32 et en f16 le token de sa référence

  @implemented @bdd_n15_pages_without_a_file
  Scénario: Continuer en h4 et en h2 un texte de plus de 128 tokens
    Étant donné un petit modèle hybride dont le fichier déclare 512 tokens de contexte
    Quand la commande continue un texte de plus de 128 tokens dans chacun de ces formats
    Alors ses tokens sont ceux de la référence Python
    Et son plan mémoire compte les pages de tout le contexte
