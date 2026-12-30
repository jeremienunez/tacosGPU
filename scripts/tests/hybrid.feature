# language: fr
Fonctionnalité: La référence Python du graphe hybride et ses petits modèles

  # Ces scénarios jugent la référence elle-même. Aucun test Rust ne peut les porter : ils
  # restent hors du registre du produit. Chaque scénario réalisé a un test, et un seul,
  # nommé bdd_<identifiant>, dans test_hybrid_reference.py, qui vérifie cette règle.
  # Un scénario nomme une tolérance ou un réglage, jamais sa valeur : les valeurs vivent
  # dans fixtures/hybrid/tolerances.tsv et dans fixtures/hybrid/models.tsv.

  # Panne : une erreur de la référence reproduite fidèlement par le moteur.
  @implemented @bdd_f01_two_writings
  Scénario: Recouper la référence par une seconde écriture
    Étant donné les petits modèles et leurs textes
    Quand je calcule les états en convoluant le texte entier, puis en avançant token par token
    Alors les deux calculs en 64 bits concordent à la tolérance de recoupement
    Et ni l'un ni l'autre n'appelle le moteur

  # Panne : des relevés trop faibles pour voir une erreur de câblage, ou une tolérance trop large.
  @implemented @bdd_f02_faults_caught
  Scénario: Prouver que les relevés voient les fautes
    Étant donné une copie de la référence où une seule règle est faussée : signe de rotation, ordre des têtes, ordre de la convolution, porte, décroissance ou position
    Quand je la compare aux relevés avec les tolérances du dépôt
    Alors chaque faute sort de la tolérance sur au moins un état
    Et la comparaison nomme cet état

  # Panne : des petits modèles que les noyaux GPU ne peuvent pas exécuter, ou qui évitent les cas difficiles.
  @implemented @bdd_f03_model_shapes
  Scénario: Donner aux petits modèles des formes utiles
    Étant donné les dimensions des petits modèles
    Quand je les compare aux multiples exigés par les noyaux GPU
    Alors le chemin GPU peut les exécuter sans dimension arrondie
    Et ils couvrent ensemble une table de sortie partagée et une séparée, des têtes regroupées et des têtes égales, un groupe de rotation égal à la largeur et un plus petit

  # Panne : des relevés qui dépendent de la machine ou de l'ordre d'un dictionnaire.
  @implemented @bdd_f04_reproducible
  Scénario: Régénérer les relevés à l'identique
    Étant donné les scripts et la graine
    Quand je régénère les petits modèles et leurs relevés dans un dossier neuf
    Alors chaque fichier est identique à l'octet
    Et un relevé modifié est refusé en nommant sa première ligne différente
    Et le relevé d'un fichier figé dont un chiffre ne suit plus ses clés est refusé en le nommant

  # Panne : une tolérance recopiée ou élargie dans un test pour le faire passer.
  @implemented @bdd_f05_named_tolerances
  Scénario: Tenir les tolérances en un seul endroit
    Étant donné la table des tolérances
    Quand je contrôle les tests qui comparent à la référence
    Alors chaque tolérance utilisée vient de la table, avec son nom et son opérateur
    Et la page du dépôt affiche les mêmes valeurs, avec le plus grand écart observé

  # Panne : un GPU en activations INT8 jugé contre des activations flottantes.
  @implemented @bdd_f06_activation_rules
  Scénario: Relever les états pour chaque règle d'activation
    Étant donné un petit modèle, une règle en flottants et une règle INT8 par groupes
    Quand la référence calcule ses états
    Alors elle donne un relevé par règle, étiqueté
    Et une comparaison entre deux règles différentes est refusée au lieu d'élargir la tolérance
