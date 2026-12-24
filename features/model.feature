# language: fr
Fonctionnalité: Lecture du vrai modèle figé
  Le fichier Bonsai 1.7B Q1_0 pèse 248 Mo et reste hors de Git. Le test ne
  tourne que si on lui fournit ce fichier ; sinon il est signalé comme ignoré.
  La référence est un manifeste écrit par le lecteur d'un autre projet.

  @implemented @bdd_g01
  Scénario: Importer un vrai GGUF Q1_0
    Étant donné un GGUF Bonsai 1.7B et son tokenizer à hash connu
    Quand le loader analyse les métadonnées et les tenseurs
    Alors les formes, offsets, types et échelles concordent avec la référence
    Et aucun fichier entier supplémentaire n'est conservé inutilement en RAM
    Et un manifeste modifié est refusé en nommant le tenseur ou la clé en cause
