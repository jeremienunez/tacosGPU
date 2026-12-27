# language: fr
Fonctionnalité: Admission d'une génération dans le worker CPU

  @implemented @bdd_w06_worker_limits
  Scénario: Borner chaque requête avant le prefill
    Étant donné une fenêtre de 512 tokens et une limite de 128 nouveaux tokens
    Quand je présente les nombres de tokens et d'octets UTF-8 d'une requête
    Alors le prompt et le quota positifs sont admis jusqu'à la limite exacte
    Et une entrée de plus de 65 536 octets ou un dépassement sont refusés sans débordement
    Et un fichier de taille incorrecte est refusé avant toute lecture GGUF
