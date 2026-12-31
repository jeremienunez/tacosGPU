# language: fr
Fonctionnalité: Un arbre de conjectures qui suit les mesures du dépôt
  Chaque affirmation mesurable du projet est écrite avec ce qu'elle interdit. Un programme
  la confronte aux mesures consignées : les mêmes fichiers donnent les mêmes verdicts.
  Le contrôle ne mesure rien, ne lit aucun modèle et n'ouvre pas le réseau.

  @planned @bdd_cj01_verdicts_follow
  Scénario: Une mesure consignée change
    Étant donné un arbre dont chaque verdict cite l'empreinte des fichiers qu'il a lus
    Quand un de ces fichiers change et que je lance python3 scripts/check_conjectures.py
    Alors le contrôle échoue et nomme le fichier et les feuilles qui le lisent
    Et après python3 research/conjectures/falsify.py, il passe et le diff montre les verdicts qui ont bougé

  @planned @bdd_cj02_kept_claim_refuted
  Scénario: Une affirmation gardée est réfutée
    Étant donné un arbre dont la racine devient réfutée
    Quand je lance le contrôle
    Alors il échoue et nomme les feuilles réfutées qui pèsent
    Et il passe quand elles sont écartées avec leur leçon et la conjecture qui les remplace, et que la phrase de leur parent est relue

  @planned @bdd_cj03_open_claims_do_not_block
  Scénario: Une affirmation contestée ou sans mesure ne bloque pas
    Étant donné des feuilles contestées ou à éprouver, et une racine qui n'est pas réfutée
    Quand je lance le contrôle
    Alors il passe et l'arbre calculé les montre telles quelles

  @planned @bdd_cj04_unknown_scenario
  Scénario: Une feuille nomme un scénario qui n'existe pas
    Étant donné une feuille dont le champ scenario cite un identifiant absent de features/
    Quand je lance le contrôle
    Alors il échoue et nomme la feuille et l'identifiant

  @planned @bdd_cj05_passed_too_early
  Scénario: La matrice annonce trop tôt un scénario mesuré
    Étant donné un scénario nommé par une feuille qui pèse et qui ne tient pas
    Quand sa ligne de docs/BDD.md commence par « Passed »
    Alors le contrôle échoue et nomme le scénario et la feuille

  @planned @bdd_cj06_rule_changed_afterwards
  Scénario: La règle d'un essai change après la mesure
    Étant donné un essai dont la règle a été écrite avant la mesure et son empreinte consignée
    Quand le texte de cette règle change
    Alors le contrôle échoue et nomme l'essai

  @planned @bdd_cj07_parent_read_again
  Scénario: La phrase d'un parent dit encore ce qu'une de ses feuilles a perdu
    Étant donné une feuille écartée que les mesures réfutent ou contestent
    Et un parent dont la phrase n'a pas été relue depuis
    Quand je lance le contrôle
    Alors le parent ne peut pas tenir, et le contrôle échoue en nommant le parent et la feuille
    Et il passe quand la phrase est corrigée ou justifiée et que l'empreinte de la relecture est consignée
    Et une phrase corrigée fait relire la phrase du parent au-dessus
    Et si le relevé de la feuille écartée change, le même verdict ne dispense pas de relire le parent

  @planned @bdd_cj08_missing_data
  Scénario: Les données qu'une feuille demande manquent
    Étant donné une feuille qui déclare les chemins, les sessions, les appareils ou les textes que son test doit lire
    Quand un seul d'entre eux manque et que rien ne la contredit
    Alors la feuille est « à éprouver », jamais « tient », et son relevé nomme ce qui manque
    Et une empreinte vide ne prouve aucune égalité et une empreinte mal formée est signalée
    Et chaque médiane exige tous les tours appariés, sans doublon
    Et une protection du cache exige les mêmes textes dans la référence et dans l'essai
    Et si toutes les lignes du 9B concordent, le relevé dit zéro écart et la feuille tient

  @planned @bdd_cj09_kind_of_evidence
  Scénario: Des répétitions dans une seule session contredisent une feuille
    Étant donné une feuille qui déclare la nature de sa preuve
    Quand toutes les observations contraires viennent d'une même session
    Alors la feuille est contestée et non réfutée, sauf si un compte exact ou une règle écrite avant la mesure suffit
    Et le verdict dit s'il repose sur une observation, sur plusieurs ou sur plusieurs appareils

  @planned @bdd_cj10_checks_turn_red
  Scénario: Un test qui ne peut pas échouer
    Étant donné une copie modifiée des mesures de chaque feuille testée
    Quand la copie contredit une feuille qui tient, ou ôte la contradiction d'une feuille réfutée
    Alors le verdict change, sans quoi la suite de tests échoue et nomme la feuille
    Et une feuille laissée hors de cette suite est nommée avec sa raison
