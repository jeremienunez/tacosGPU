# language: fr
Fonctionnalité: Admission d'une génération dans le worker CPU

  @implemented @bdd_w06_worker_limits
  Scénario: Borner chaque requête avant le prefill
    Étant donné une fenêtre de 512 tokens et une limite de 128 nouveaux tokens
    Quand je présente les nombres de tokens et d'octets UTF-8 d'une requête
    Alors le prompt et le quota positifs sont admis jusqu'à la limite exacte
    Et une entrée de plus de 65 536 octets ou un dépassement sont refusés sans débordement
    Et un fichier de taille incorrecte est refusé avant toute lecture GGUF

  @implemented @bdd_w09_messages
  Scénario: Lire les messages d'une conversation transmis par la page
    Étant donné des messages transmis avec leur rôle, leur longueur et leur texte UTF-8
    Quand le worker lit la conversation
    Alors chaque message garde son rôle et tous les octets de son texte
    Et une conversation vide, un rôle inconnu, une longueur fausse ou un texte non UTF-8 sont refusés
    Et une conversation de plus de 80 messages est refusée
