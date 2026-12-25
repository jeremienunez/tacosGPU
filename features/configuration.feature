# language: fr
Fonctionnalité: Configuration d'un modèle lue dans son fichier
  Avant de lire un seul poids, le moteur lit dans le répertoire du fichier ce
  que le modèle fixe du calcul, et vérifie que le fichier porte les tenseurs
  dont un bloc a besoin. Les lignes attendues viennent d'un script Python qui
  ne partage aucun code avec le moteur : il les tire d'un manifeste.

  @implemented @bdd_r01_small_model_configuration
  Scénario: Lire la configuration d'un petit modèle depuis son seul répertoire
    Étant donné le répertoire d'un petit modèle Qwen3 dense, sans aucun poids
    Quand je lis sa configuration
    Alors je lis ses chiffres, l'epsilon de ses normalisations et la base de ses positions
    Et le plan de l'attention et celui des positions sont ceux de ces chiffres
    Et chaque ligne est celle que le script Python tire du manifeste du petit modèle
    Et le plan mémoire lit les mêmes sept chiffres
    Et la normalisation accepte l'epsilon lu
    Et ce que la configuration ne juge pas peut changer sans la changer

  @implemented @bdd_r02_pinned_figures
  Scénario: Les chiffres du modèle figé, sans son fichier
    Étant donné un répertoire qui porte les clés et les tenseurs relevés pour le modèle figé
    Quand je lis sa configuration
    Alors chaque ligne est celle que le script Python tire du manifeste de référence
    Et ce sont les chiffres du modèle figé
    Et un relevé modifié est refusé en nommant la ligne en cause

  @implemented @bdd_r03_keys_refused
  Scénario: Une clé absente, d'un autre type ou non lue ne donne aucune configuration
    Étant donné le répertoire du petit modèle, altéré dans ses clés
    Quand je lis sa configuration
    Alors je reçois un refus typé qui nomme la clé, et aucune configuration
    Et l'epsilon est celui que la normalisation accepte : zéro ou plus
    Et seule l'extension yarn est lue
    Et une clé qui n'est pas lue est refusée à sa place dans le fichier
    Et deux clés qui se contredisent sont nommées toutes les deux
    Et la base et le facteur sont ceux que le plan des positions accepte
    Et de deux fautes, la première dans l'ordre annoncé est rendue
    Et une rangée de têtes que la machine ne peut pas compter est refusée

  @implemented @bdd_r04_tensors_refused
  Scénario: Un tenseur absent, rangé autrement ou non lu ne donne aucune configuration
    Étant donné le répertoire du petit modèle, altéré dans ses tenseurs
    Quand je lis sa configuration
    Alors chaque tenseur absent, rangé autrement ou d'autres dimensions est refusé et nommé
    Et chacune des sept tailles que les clés donnent aux tenseurs est tenue par un tenseur
    Et un tenseur que le moteur ne lit pas est refusé à sa place dans le fichier
    Et de deux fautes, la première dans l'ordre annoncé est rendue
    Et ce que le plan mémoire refuse de ses tenseurs ne donne pas de configuration non plus
    Et un modèle dont une ligne de table à 1 bit n'est pas un multiple de 128 valeurs n'a pas de répertoire que le lecteur accepte

  @implemented @bdd_r05_pinned_model_configuration
  Scénario: La configuration du vrai modèle figé
    Étant donné le répertoire du GGUF Bonsai 1.7B figé, sans ses poids
    Et la lecture s'arrête exactement au début du premier tenseur
    Quand je lis sa configuration
    Alors les lignes sont celles que le script Python tire du manifeste de référence
    Et un relevé modifié est refusé en nommant la ligne en cause
    Et le plan mémoire lit les mêmes sept chiffres dans le même répertoire
