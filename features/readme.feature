# language: fr
Fonctionnalité: Un README qui suit le dépôt
  Chaque chiffre du README vient d'un fichier du dépôt. Quand la preuve change, le
  README change dans la même PR, sans commit automatique sur main.

  @planned @bdd_rd01_figures_follow
  Scénario: Une mesure change dans le dépôt
    Étant donné un README dont les chiffres citent leur source
    Quand une source change et que je lance python3 scripts/readme_facts.py --write
    Alors chaque chiffre qui en dépend change, avec la même écriture
    Et le reste du README ne bouge pas d'un caractère
    Et sans --write, le contrôle échoue et nomme le chiffre, sa ligne et sa source

  @planned @bdd_rd02_rewrite
  Scénario: Réécrire une section du README
    Étant donné quelqu'un qui réécrit, déplace ou raccourcit une section
    Quand il garde les marqueurs autour des chiffres
    Alors les chiffres restent suivis où qu'ils soient
    Et un chiffre sans marqueur passe tant qu'il est égal à une source
    Et un chiffre sans source est refusé avec sa ligne

  @planned @bdd_rd03_rust_version
  Scénario: Relever la version minimale de Rust
    Étant donné la version de Rust déclarée dans Cargo.toml
    Quand elle change et que je lance l'écriture
    Alors le badge, son texte, les titres, les phrases et les liens vers ces titres suivent ensemble

  @planned @bdd_rd04_drawings
  Scénario: Ne pas faire mentir une image
    Étant donné un chiffre dessiné dans une bannière ou un panneau
    Quand sa source change
    Alors l'écriture ne touche pas au texte de l'image
    Et le contrôle demande de refaire ce dessin, en le nommant

  @planned @bdd_rd05_links
  Scénario: Renommer un fichier ou un titre
    Étant donné les liens du README vers des fichiers et des titres du dépôt
    Quand l'un d'eux n'existe plus
    Alors le contrôle échoue et nomme le lien

  @planned @bdd_rd06_models
  Scénario: Un modèle de plus tourne sur la page
    Étant donné la liste des modèles de la page, avec ceux qui attendent un moteur
    Quand un modèle reçoit son moteur
    Alors le README le range parmi ceux qui tournent après l'écriture

  @planned @bdd_rd07_ci
  Scénario: Contrôler sans écrire
    Étant donné une PR ou un push
    Quand la CI contrôle le README et ses bannières
    Alors elle n'écrit rien, n'appelle aucun service et ne pousse rien

  @planned @bdd_rd08_what_runs
  Scénario: Savoir où chaque modèle tourne
    Étant donné les fichiers que la commande admet et le menu de la page en ligne
    Quand je lis le tableau « What runs today » du README
    Alors chaque modèle a sa ligne, avec le poids et le contexte de son fichier
    Et la page en ligne n'est promise que pour les modèles qui y ont un moteur

  @planned @bdd_rd09_family
  Scénario: Comparer la taille des modèles d'un coup d'œil
    Étant donné la bannière des cinq modèles
    Quand je compare leurs arches
    Alors leurs surfaces sont dans le rapport de leurs fichiers
    Et leur couleur dit où chacun tourne, avec les mots du tableau

  @planned @bdd_rd10_wall
  Scénario: Finir le README sur le mur de signes
    Étant donné le mur de signes au bas du README
    Quand je lis ses signes, arche pour 1 et bol pour 0
    Alors ils épellent la phrase du projet, et le mur mène à la page en ligne

  @planned @bdd_rd11_nunu
  Scénario: Voir les signes n u n u sautiller sur les étapes
    Étant donné la bannière du Quick start, avec quatre arches et un signe sur chacune
    Quand elle joue
    Alors les signes n, u, n, u sautillent l'un après l'autre et se retournent, un n devient un u
    Et ils se reposent plus longtemps qu'ils ne bougent
    Et avec un mouvement réduit ils restent posés et se lisent n u n u
    Et les quatre arches portent les titres des étapes du README, dans le même ordre

  @planned @bdd_rd13_band
  Scénario: Voir n et u agir entre les sections
    Étant donné une bannière avant chaque section, avec les signes n et u comme personnages
    Quand elles jouent
    Alors n et u dansent, se battent, rebondissent, se cachent, se serrent, montent une tour et saluent
    Et aucune section ne s'ouvre sans eux, le Quick start avec ses quatre étapes
    Et chaque scène finit comme elle a commencé, puis se repose au moins quatre dixièmes du temps
    Et avec un mouvement réduit chaque signe garde sa pose de départ
    Et aucune scène ne porte de chiffre ni de texte à lire

  @planned @bdd_rd14_short
  Scénario: Lire une infographie, puis la documentation
    Étant donné l'ouverture du README et les sections Generate from Rust, FAQ, Architecture, Memory, Validation et Contributing
    Quand je lis le README
    Alors chacune tient dans une infographie et une ligne de liens vers la documentation
    Et le texte de remplacement de l'image dit ce que l'infographie montre
    Et le README reste court : le détail est dit une fois, dans docs/
