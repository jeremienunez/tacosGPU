# language: fr
Fonctionnalité: Le prototype WebGPU du laboratoire, gardé comme témoin

  # Le prototype qui a calculé les modèles hybrides dans Chrome est importé tel quel. Il sert de
  # témoin : ses sorties sont comparées à la référence CUDA et à BitGPU, et le moteur du dépôt lui
  # sera comparé. Il ne fait pas partie du produit.
  # Un scénario nomme un réglage, jamais sa valeur : les valeurs vivent dans settings.json.
  # Chaque scénario réalisé a un test, et un seul, nommé bdd_<identifiant> ; tests.py les lance.

  # Panne : un témoin retouché, ou importé par le produit. Sert D4, D14, N-4. Preuve : contrôle Python.
  @implemented @bdd_y01_untouched_import
  Scénario: Garder le témoin intact et hors du produit
    Étant donné les empreintes du prototype d'origine
    Quand je contrôle le dossier du témoin et les fichiers du produit
    Alors chaque fichier du témoin a son empreinte d'origine
    Et aucun fichier du produit n'importe le témoin ni BitGPU

  # Panne : un état récurrent ou un cache laissé par la requête d'avant. Sert D4, OP-10. Preuve : navigateur.
  @implemented @bdd_y02_replay_isolated
  Scénario: Rejouer une requête quel que soit ce qui précède
    Étant donné une requête de contrôle
    Quand je la joue seule, après une plus longue, après une plus courte et après une annulée
    Alors ses tokens sont identiques d'un passage à l'autre
    Et le témoin ne rend aucun score : seuls ses tokens sont tenus, par leur empreinte

  # Panne : des tokens comparés après la divergence, donc sans aucun sens. Sert D4, OP-10. Preuve : navigateur.
  @implemented @bdd_y03_first_gap
  Scénario: Décrire le premier écart et rien après
    Étant donné une requête où le témoin et la référence CUDA divergent
    Quand je compare les deux suites
    Alors le relevé donne la position du premier écart, le choix de chacun, les deux meilleurs candidats et leur marge
    Et la marge est calculée hors chronométrage, sur le préfixe commun
    Et une suite plus courte que l'autre compte comme un écart

  # Panne : une vraie erreur rangée en quasi-égalité. Sert D4, D5, OP-10. Preuve : contrôle Python.
  @implemented @bdd_y04_gap_class
  Scénario: Classer un écart par sa marge, pas par confort
    Étant donné la marge d'un écart et le seuil de quasi-égalité
    Quand je classe l'écart
    Alors il est « quasi-égalité » seulement si les deux choix sont les deux meilleurs candidats et si la marge est sous le seuil
    Et sinon il est « à expliquer » et le contrôle échoue pour ce modèle

  # Panne : une base incomplète acceptée, ou des réponses codées dans le dépôt. Sert D4, D6, OP-10. Preuve : contrôle Python.
  # Le corpus est celui du laboratoire : sa première requête y est jouée « first_request_plays » fois, puis
  # chaque autre une fois. La base a une ligne par passage, et chaque passage y est une seule fois.
  @implemented @bdd_y05_base_file
  Scénario: Écrire une base sans texte et sans trou
    Étant donné la base d'empreintes d'un modèle
    Quand je la contrôle face au corpus
    Alors chaque requête du corpus y est une seule fois, avec ses réglages, le navigateur et le GPU
    Et une requête absente, en trop ou changée d'un token fait échouer le contrôle
    Et la base ne contient ni texte ni identifiant de réponse

  # Panne : un changement de pilote accusé à tort d'être un défaut du moteur, ou l'inverse. Sert D4, D5, OP-10. Preuve : navigateur.
  @implemented @bdd_y06_environment_changed
  Scénario: Distinguer un moteur changé d'un navigateur changé
    Étant donné une base relevée avec un navigateur et un pilote
    Quand je la rejoue avec une autre version de l'un d'eux
    Alors le résultat signale ce changement avant tout écart
    Et le témoin est rejoué dans le même environnement avant d'accuser le moteur
