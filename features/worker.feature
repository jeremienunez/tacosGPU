# language: fr
Fonctionnalité: Admission d'une génération dans le worker CPU

  @implemented @bdd_w06_worker_limits
  Scénario: Borner chaque requête avant le prefill
    Étant donné la fenêtre du contexte choisi à la création du module
    Quand je présente les nombres de tokens et d'octets UTF-8 d'une requête
    Alors le prompt et le quota positifs sont admis tant que leur somme tient dans la fenêtre
    Et une entrée de plus de 65 536 octets ou un dépassement sont refusés sans débordement
    Et un fichier de taille incorrecte est refusé avant toute lecture GGUF

  @implemented @bdd_w09_messages
  Scénario: Lire les messages d'une conversation transmis par la page
    Étant donné des messages transmis avec leur rôle, leur longueur et leur texte UTF-8
    Quand le worker lit la conversation
    Alors chaque message garde son rôle et tous les octets de son texte
    Et une conversation vide, un rôle inconnu, une longueur fausse ou un texte non UTF-8 sont refusés
    Et une conversation de plus de 80 messages est refusée

  @implemented @bdd_w94_web_context_chosen
  Scénario: Choisir le contexte à la création du module web
    Étant donné le module web et le fichier 1.7B
    Quand je le crée sans contexte, puis avec un contexte proposé plus grand
    Alors le premier prend le défaut et rend les sorties d'aujourd'hui
    Et le second accepte un prompt et une génération que le défaut refusait, bornés par ce contexte seul

  @implemented @bdd_w95_web_memory_refusal
  Scénario: Refuser un contexte que la mémoire ne tient pas
    Étant donné un contexte que le fichier permet mais que la mémoire accordée ne tient pas
    Quand je crée le module
    Alors la création est refusée avec la raison et le nom du réglage
    Et aucun contexte plus petit n'est pris à la place

  @implemented @bdd_w96_webgpu_waits
  Scénario: Dire que le WebGPU du 1.7B attend son plan calculé
    Étant donné le backend WebGPU du 1.7B avant les nœuds GPU
    Quand je demande un autre contexte que celui de ses noyaux
    Alors la création est refusée avec la raison
    Et rien ne bascule vers le CPU ni vers un autre contexte
