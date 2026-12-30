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
