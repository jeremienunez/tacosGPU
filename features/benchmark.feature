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
    Et une longueur valide n'est refusée que par le fichier du modèle, jamais par un nombre du programme

  @implemented @bdd_gb04_pinned
  Scénario: Mesurer une continuation de référence en conditions réelles
    Étant donné le modèle Bonsai figé et les huit tokens de l'entrée « code »
    Quand je demande trois tokens avec un contexte de 512
    Alors les identifiants du flux et du relevé correspondent à la référence
    Et le relevé indique un arrêt à la limite et les mesures de génération

  @implemented @bdd_gb05_profile_bounds
  Scénario: Refuser les profils non reproductibles
    Quand je demande une longueur autre que 32 ou 512, un argument supplémentaire ou un modèle absent
    Alors le profil échoue sans publier de mesures

  @implemented @bdd_gb06_profile
  Scénario: Isoler les projections et l'attention sur un préfixe connu
    Étant donné les identifiants de référence de « even-numbers » répétés sur 32 tokens
    Quand je rejoue le dernier token du premier bloc de Bonsai
    Alors les trois échauffements et cinq mesures reproduisent chacun les bits de l'état et des nouvelles clés et valeurs
    Et le profil sépare sept projections, l'attention et les tailles des tampons en octets

  @implemented @bdd_gb07_panel_pair
  Scénario: Mesurer deux projections sur le même dernier token du premier bloc
    Étant donné les 32 premières positions du profil Bonsai de référence
    Quand je compare le noyau scalaire et le panneau de quatre lignes en alternance
    Alors chaque noyau reproduit tous les mots de l'état et des lignes KV de production
    Et le profil contient trois échauffements et cinq mesures par noyau

  @implemented @bdd_gb08_threads
  Scénario: Contrôler le nombre de threads avant le chargement du modèle
    Quand je lance le processus de mesure avec un nombre de threads hors limites ou absent après l'option
    Alors le programme refuse la demande avant le chargement et ne produit aucun relevé

  @implemented @bdd_gb09_engine
  Scénario: Mesurer le chemin natif réellement exécuté par Bonsai
    Étant donné les huit identifiants de l'entrée « code » et le modèle vérifié
    Quand je demande trois tokens avec un thread puis quatre threads
    Alors les deux flux et arrêts correspondent à la référence
    Et les compteurs indiquent les projections des 28 blocs, la tête, les threads et les jointures
