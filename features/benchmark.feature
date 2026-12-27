# language: fr
Fonctionnalité: Mesures de génération du modèle Bonsai figé

  @implemented @bdd_gb01_timing
  Scénario: Mesurer uniquement les intervalles entre identifiants émis
    Étant donné les instants relatifs à la demande après chargement du modèle
    Quand je relève les instants de trois tokens puis un arrêt
    Alors le TTFT correspond au premier identifiant et le débit à deux intervalles
    Et le débit de prefill dépend uniquement du prompt et du temps de prefill
    Et sans token le TTFT est absent et sans deux tokens le débit de décodage est absent

  @implemented @bdd_gb02_memory
  Scénario: Séparer le pic résident et le plafond du processus
    Étant donné les compteurs Linux ou Android du processus
    Quand je lis VmHWM en Kio et la limite d'espace d'adressage en octets
    Alors les deux valeurs sont rapportées en octets
    Et les champs absents, invalides ou hors capacité restent indisponibles

  @implemented @bdd_gb03_refusals
  Scénario: Refuser les essais invalides sans inventer de mesure
    Quand le contexte ou la limite est invalide ou le fichier est tronqué
    Alors le processus échoue sans résultat et sans reproduire le texte privé

  @implemented @bdd_gb04_pinned
  Scénario: Mesurer une continuation de référence en conditions réelles
    Étant donné le modèle Bonsai figé et les huit tokens de l'entrée « code »
    Quand je demande trois tokens avec un contexte de 512
    Alors les identifiants du flux et du relevé correspondent à la référence
    Et le relevé indique un arrêt à la limite et les mesures de génération
