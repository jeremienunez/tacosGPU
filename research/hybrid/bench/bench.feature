# language: fr
Fonctionnalité: Banc de mesure réglable pour comparer les moteurs dans les mêmes conditions

  # Un scénario nomme un réglage, jamais sa valeur : les valeurs vivent dans campaign.json.
  # Chaque scénario réalisé a un test, et un seul, nommé bdd_<identifiant>. tests.py les lance
  # et vérifie cette règle. Les tests sont dans engines/tests/, sauf trois : le contexte du
  # chargeur de laboratoire (../tests.mjs) et le contrôle des nombres (scripts/tests/test_literals.py).

  # Panne : une version d'usine prise pour la version installée, comme dans les exports actuels. Sert D2, D12, OP-9. Preuve : banc.
  @implemented @bdd_e01_installed_version
  Scénario: Lire la version installée du navigateur
    Étant donné un relevé du téléphone qui cite la version installée et la version d'usine du navigateur
    Quand le banc lit la version du navigateur, quel que soit l'ordre des deux lignes
    Alors il garde la version installée
    Et un relevé sans version lisible donne « inconnue », et aucune série ne démarre

  # Panne : une correction qui réécrit les données brutes ou s'applique deux fois. Sert D2, D6. Preuve : banc.
  @implemented @bdd_e02_errata
  Scénario: Corriger une étiquette sans toucher aux relevés
    Étant donné des relevés bruts et un fichier de corrections
    Quand je régénère les exports une fois, puis une seconde fois
    Alors les deux exports sont identiques et portent l'étiquette corrigée
    Et l'empreinte de chaque relevé brut est celle d'avant
    Et une correction qui vise une session absente est refusée en la nommant

  # Panne : une médiane tirée d'une série partielle ou de deux sessions mêlées. Sert D3, D12, OP-9. Preuve : banc.
  @implemented @bdd_e03_partial_series
  Scénario: Ne jamais compléter une série avec une autre
    Étant donné une série interrompue et une série plus récente du même modèle
    Quand je calcule les médianes
    Alors la série interrompue garde ses passages mais n'a pas de médiane
    Et aucun passage d'une session n'entre dans la médiane de l'autre

  # Panne : un point oublié, mesuré deux fois, ou un moteur qui reçoit toujours le téléphone frais. Sert D12, D13, OP-9. Preuve : banc.
  @implemented @bdd_e04_campaign_list
  Scénario: Dérouler la campagne par défaut
    Étant donné les moteurs, backends et points déclarés dans la campagne
    Quand je demande la liste des séries sans rien lancer
    Alors chaque combinaison demandée y est une seule fois
    Et le premier moteur change d'un point à l'autre
    Et la même campagne donne toujours la même liste, dans le même ordre

  # Panne : une valeur changée qui déborde sur d'autres séries, ou un relevé qui ment sur ses réglages. Sert D13, OP-6, OP-9. Preuve : banc.
  @implemented @bdd_e05_set_one_key
  Scénario: Changer une seule clé au lancement
    Étant donné la campagne par défaut
    Quand je change une clé avec --set
    Alors seules les séries qui lisent cette clé changent
    Et chaque relevé écrit la valeur utilisée et son origine : défaut, fichier ou lancement
    Et le fichier de campagne n'est pas modifié

  # Panne : une faute de frappe découverte après une heure de téléphone. Sert D13, OP-6. Preuve : banc.
  @implemented @bdd_e06_settings_refused
  Scénario: Refuser une campagne fautive avant de toucher au téléphone
    Étant donné une clé inconnue, mal typée, hors bornes ou donnée deux fois
    Ou un point dont les tokens lus et générés dépassent ensemble son contexte
    Quand je lance la campagne
    Alors elle est refusée avec le nom de chaque clé en cause
    Et aucune commande n'est partie vers le téléphone et aucun relevé n'est créé

  # Panne : une série arrêtée par le banc alors que le téléphone gérait sa température, ou un passage bridé jeté sans le dire. Règle de Jerem du 2026-12-30. Sert D11, D13, N-10. Preuve : banc.
  @implemented @bdd_e07_thresholds_kept
  Scénario: Mesurer en conditions réelles par défaut
    Étant donné la campagne par défaut
    Quand un capteur de température monte pendant un passage, sans que le téléphone annonce l'état critique
    Alors la série continue
    Et le passage est gardé, avec sa température la plus haute et son statut thermique
    Et un passage dont le statut thermique a dépassé le statut de repos est marqué « bridé » dans le relevé

  # Panne : un seuil jamais lu, ou comparé dans le mauvais sens. Sert D11, OP-9. Preuve : banc.
  @implemented @bdd_e08_each_stop
  Scénario: Arrêter sur chaque seuil déclaré, pris seul
    Étant donné des capteurs simulés tous dans leurs limites
    Et les seuils d'arrêt de la campagne : par défaut l'état critique du téléphone et la batterie basse
    Quand un seul d'entre eux atteint exactement son seuil d'arrêt, pour chaque seuil déclaré
    Alors le moteur est arrêté avant le relevé suivant et la série est marquée interrompue, avec le capteur et sa valeur
    Et la dernière valeur permise avant le seuil n'arrête rien

  # Panne : un capteur absent compté comme froid : le pilote actuel remplace une température absente par zéro. Sert D11, OP-9. Preuve : banc.
  @implemented @bdd_e09_blind_sensor
  Scénario: Traiter un capteur muet comme un danger
    Étant donné un capteur exigé absent, illisible, ou dont l'horodatage n'avance plus
    Quand le banc juge l'état du téléphone
    Alors aucune série ne démarre et une série en cours s'arrête
    Et le relevé dit « capteur illisible » et nomme le capteur, sans inventer de température

  # Panne : une attente sans fin, ou une série lancée à chaud. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e10_cooldown
  Scénario: Attendre le départ que donne le téléphone, pas indéfiniment
    Étant donné un téléphone dont le statut thermique n'est pas celui du départ
    Quand la campagne arrive à cette série
    Alors elle attend, puis démarre dès que le téléphone annonce ce statut, sans lire aucun seuil de température
    Et si la durée maximale d'attente est atteinte, la série est abandonnée, consignée sans mesure, et la campagne passe à la suite

  # Panne : un moteur natif qui continue à chauffer le téléphone après la perte d'adb. Sert D11, OP-9. Preuve : banc.
  @implemented @bdd_e11_link_lost
  Scénario: Perdre la liaison en pleine série
    Étant donné une série en cours sur le téléphone
    Quand la liaison adb disparaît
    Alors le moteur s'arrête de lui-même, sur le téléphone, avant le délai de garde
    Et la série est marquée interrompue
    Et au retour de la liaison, le banc vérifie qu'aucun processus ni tunnel ne reste avant toute autre série

  # Panne : un passage arrêté dès son départ parce que l'attente avant lui a duré plus que le délai de garde ; vu le 2026-12-31 sur trois séries du téléphone. Sert D11, D12, OP-9. Preuve : banc.
  @implemented @bdd_e43_guard_after_wait
  Scénario: Lancer un passage après une longue attente
    Étant donné un moteur lancé à chaque passage, sous le garde-fou de l'appareil
    Quand l'attente avant un passage dure plus longtemps que le délai de garde
    Alors le passage va à son terme et sa sortie est lue
    Et un moteur dont le banc ne donne plus signe est toujours arrêté par le garde-fou

  # Panne : un passage lent parce que l'écran s'est éteint, compté comme une mesure. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e12_phone_state
  Scénario: Écarter un passage dont les conditions ont changé
    Étant donné un passage en cours
    Quand l'écran se verrouille, que la charge est débranchée ou que le navigateur n'est plus au premier plan
    Alors le passage est écarté avec sa cause, quel que soit son débit
    Et la série n'a de médiane que s'il reste le nombre demandé de passages valides
    Et le premier plan du navigateur n'est exigé que d'un moteur qui passe par le navigateur ; l'écran et la charge le sont de tous

  # Panne : une série refusée faute de mémoire parce que les applications du propriétaire occupaient le téléphone, et un lancement perdu. Vue le 2026-12-30 sur la relance 9B ; règle donnée par Jerem : « on fait de l'espace à chaque fois ». Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e42_memory_freed
  Scénario: Libérer la mémoire du téléphone avant chaque série
    Étant donné une série à lancer sur le téléphone
    Et la liste réglée des applications à ne jamais fermer
    Quand le banc prépare la série
    Alors il ferme les applications en arrière-plan, sauf celles de la liste
    Et il relève la mémoire disponible avant et après, et le besoin du modèle et de son cache
    Et ce relevé n'empêche jamais la série : le téléphone déplace les autres applications quand un moteur demande leur place

  # Panne : une série longue coupée par la durée maximale, puis présentée comme complète. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e13_series_duration
  Scénario: Réduire une série trop longue avant de la perdre
    Étant donné un premier passage plus long que la durée d'un passage lent
    Quand le banc prévoit la suite de la série
    Alors il passe au nombre réduit de chauffes et de mesures et l'écrit sur la ligne
    Et si même la série réduite dépasse la durée maximale, elle n'est pas poursuivie et la raison est consignée
    Et le temps déjà passé est déduit de la durée maximale avant chaque passage : des chauffes rapides ne cachent pas des mesures lentes
    Et un passage qui atteint la durée maximale est arrêté là, et la série abandonnée avec la raison

  # Panne : une chauffe dans la médiane, une valeur gênante retirée en silence. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e14_series_statistics
  Scénario: Résumer une série sans l'embellir
    Étant donné un moteur factice aux durées connues, dont une aberrante
    Quand la série se termine
    Alors les chauffes et le premier lancement après installation sont exclus
    Et la médiane et la dispersion portent sur toutes les mesures, l'aberrante étant gardée et signalée
    Et avec moins de mesures que demandé, il n'y a pas de médiane

  # Panne : des moteurs comparés avec deux définitions du débit. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e15_rate_definition
  Scénario: Appliquer la même définition du débit à tous
    Étant donné des moteurs factices aux instants connus, qui comptent ou non le premier token dans leur débit
    Quand le banc lit leurs sorties
    Alors chaque débit de décodage vaut les tokens produits après le premier, divisés par le temps écoulé depuis le premier
    Et un moteur dont la sortie ne permet pas cette conversion porte la mention de sa propre définition
    Et avec un seul token produit, le débit est absent, même si le moteur donne le sien

  # Panne : un moteur « rapide » parce qu'il a fait moins de travail. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e16_wrong_workload
  Scénario: Refuser un passage qui n'a pas fait le travail demandé
    Étant donné un moteur qui lit ou produit un nombre de tokens différent du point
    Ou qui annonce un cache de prompt réutilisé ou des tokens acceptés par spéculation
    Quand le banc lit sa sortie
    Alors le passage est invalide et la raison est écrite

  # Panne : un code de sortie nul qui cache une erreur, une ligne coupée lue comme un chiffre. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e17_unreadable_output
  Scénario: Reconnaître une sortie illisible ou partielle
    Étant donné une sortie vide, coupée au milieu d'une ligne, en erreur malgré un code de réussite, ou portant un débit nul, négatif ou non fini
    Ou des instants de token qui ne sont pas un par token produit, pas des nombres, ou négatifs
    Quand le module du moteur la lit
    Alors la série est « non mesuré », avec la raison, et la sortie brute est gardée hors de Git
    Et les autres séries continuent

  # Panne : un double comptage après une coupure de courant. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e18_resume
  Scénario: Reprendre une campagne coupée n'importe où
    Étant donné une campagne coupée entre deux séries, pendant un passage ou pendant l'écriture d'un relevé
    Quand je la relance
    Alors aucune série terminée n'est refaite
    Et la série coupée recommence de zéro dans une nouvelle session
    Et le tableau final est celui d'une campagne sans coupure, aux temps près

  # Panne : des séries de deux moteurs différents réunies sous le même nom. Sert D12, D13, OP-9. Preuve : banc.
  @implemented @bdd_e19_resume_changed
  Scénario: Ne pas réutiliser une série devenue autre
    Étant donné une série terminée
    Quand je relance après avoir changé un de ses réglages, son modèle, son moteur, la version du navigateur ou le contenu du texte public
    Alors elle est refaite et l'ancienne reste lisible, à part
    Et un fichier du moteur ou du modèle remplacé sous le même nom, ou une autre version dans la fiche, en fait aussi une autre série
    Et l'essai court et le choix des threads faits avec les anciens fichiers ne servent plus

  # Panne : deux bancs qui se disputent le téléphone et mesurent leur propre gêne. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e20_one_bench
  Scénario: Interdire deux bancs sur le même téléphone
    Étant donné un banc en cours
    Quand j'en lance un second sur le même appareil, vers le même répertoire de sortie ou vers un autre
    Alors le second refuse de démarrer et le premier n'est pas perturbé
    Et un verrou laissé par un banc mort est reconnu et repris

  # Panne : un prompt répété, ou d'une longueur fausse, qui avantage un moteur. Sert D12, D6. Preuve : banc.
  @implemented @bdd_e21_prompts
  Scénario: Préparer le même prompt pour tous
    Étant donné le texte public et la longueur de chaque point
    Quand je prépare les prompts pour chaque vocabulaire
    Alors chaque prompt a exactement la longueur demandée, ou l'écart le plus petit possible, écrit sur la ligne
    Et deux moteurs de même vocabulaire reçoivent les mêmes identifiants, prouvés par l'empreinte
    Et un texte trop court est refusé, jamais répété

  # Panne : un prompt, une réponse ou le numéro du téléphone dans un commit. Sert D6, N-6. Preuve : banc.
  @implemented @bdd_e22_nothing_private
  Scénario: Garder les données privées hors des fichiers versionnés
    Étant donné une campagne faite avec un prompt, une réponse et un numéro d'appareil reconnaissables
    Quand le banc écrit les fichiers destinés à Git
    Alors aucun des trois n'y figure, ni aucun chemin personnel
    Et les prompts et réponses y sont remplacés par leur empreinte et leur longueur

  # Panne : des gigaoctets et un tunnel laissés sur le téléphone, ou un fichier de l'utilisateur effacé. Sert D6, D12, OP-9. Preuve : banc.
  @implemented @bdd_e23_cleanup
  Scénario: Rendre le téléphone comme il était
    Étant donné une campagne terminée, en échec ou arrêtée au clavier
    Quand le banc se ferme
    Alors les fichiers, processus et tunnels qu'il a créés ont disparu
    Et ce qu'il n'a pas créé est intact
    Et si le nettoyage échoue, il le dit et la campagne suivante refuse de démarrer avant qu'il soit fait

  # Panne : un dossier entier effacé parce que son nom est celui d'un moteur, et le repère d'un voisin au nom plus long. Sert D6, D12, OP-9. Preuve : banc.
  @implemented @bdd_e44_remove_only_installed
  Scénario: Ne retirer que ce que le banc a installé
    Étant donné un moteur installé par le banc, un fichier témoin à côté, un dossier au nom voisin et un modèle que le banc n'a pas posé
    Quand je retire ce moteur
    Alors seuls les chemins que l'installation a enregistrés sont effacés, puis les dossiers devenus vides
    Et le témoin, le dossier voisin et le modèle sont intacts
    Et un moteur sans liste d'installation n'est pas retiré : le banc le dit

  # Panne : un service de mesure ouvert au réseau, ou un fichier téléchargé en douce. Sert D6, N-5. Preuve : banc.
  @implemented @bdd_e24_local_only
  Scénario: Ne rien faire sortir de la machine
    Étant donné un banc qui sert la page et le modèle au téléphone
    Quand une requête arrive d'une autre interface ou sans le chemin secret de la session
    Alors elle est refusée
    Et un fichier absent de la machine arrête la préparation au lieu d'être téléchargé pendant une mesure

  # Panne : un moteur ajouté qui oblige à modifier le banc, ou un module incomplet découvert trop tard. Sert D13, OP-9. Preuve : banc.
  @implemented @bdd_e25_engine_module
  Scénario: Ajouter un moteur par un module et une entrée
    Étant donné un module de moteur factice et son entrée de campagne
    Quand je lance la campagne
    Alors il est mesuré sans modifier un autre fichier du banc
    Et un module auquel manque une fonction de l'interface est refusé avant le lancement, avec le nom de la fonction

  # Panne : un témoin mesuré à un contexte qu'il n'applique pas. Sert D12, D13. Preuve : banc.
  @implemented @bdd_e26_lab_context
  Scénario: Régler le contexte du chargeur de laboratoire
    Étant donné le chargeur de laboratoire et chaque contexte proposé
    Quand je calcule son plan mémoire
    Alors sans réglage le plan et les refus sont ceux d'avant
    Et le cache d'attention suit le contexte demandé, l'état récurrent ne change pas
    Et si le moteur témoin annonce un autre contexte que celui demandé, le point est « non mesuré »

  # Panne : un nombre en dur caché dans un shader, une chaîne ou une autre écriture. Sert D13, N-3. Preuve : contrôle Python.
  @implemented @bdd_e27_literals_seen
  Scénario: Voir un nombre en dur sous toutes ses écritures
    Étant donné un fichier surveillé où un nombre interdit est écrit en décimal, en hexadécimal, avec un exposant, un suffixe, des séparateurs, dans un shader ou dans un gabarit de chaîne
    Quand je lance le contrôle
    Alors il échoue et nomme le fichier, la ligne et la valeur
    Et le même nombre dans une constante nommée ou un fichier de réglages est accepté
    Et un nombre dans un commentaire ou un nom ne déclenche rien

  # Panne : un nouveau fichier oublié dans la liste surveillée. Sert D13, N-3. Preuve : contrôle Python.
  @implemented @bdd_e28_literals_coverage
  Scénario: Surveiller tout nouveau fichier sans l'inscrire à la main
    Étant donné un fichier de code ajouté au chemin hybride ou au banc
    Quand je lance le contrôle sans modifier sa configuration
    Alors le fichier est contrôlé
    Et une exemption n'est acceptée que si elle nomme le fichier et sa raison
    Et une exemption qui ne vise plus aucun fichier fait échouer le contrôle

  # Panne : un binaire remplacé, une conversion d'un tiers présentée comme officielle. Sert D12, D6, OP-9. Preuve : banc.
  @implemented @bdd_e29_provenance
  Scénario: Refuser un fichier qui n'est pas celui de la fiche
    Étant donné la fiche de provenance d'un moteur et de son modèle
    Quand l'empreinte, la version ou la source manque ou ne correspond pas
    Alors le moteur est refusé avant tout lancement, avec le fichier en cause
    Et une conversion faite par un tiers porte cette mention jusque dans le tableau

  # Panne : un moteur qui annonce le GPU et calcule sur le CPU. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e30_real_backend
  Scénario: Confirmer le backend réellement utilisé
    Étant donné un moteur lancé sur un backend demandé
    Quand l'essai court se termine
    Alors le moteur n'est « préparé » que s'il a produit le nombre demandé de tokens
    Et le backend écrit est celui que sa sortie prouve
    Et un repli sur un autre backend est refusé, un backend sans preuve est marqué « non confirmé »
    Et chaque passage garde le backend que sa sortie prouve : un repli annoncé ou scalaire arrête la série
    Et un passage sans preuve est écrit « non confirmé » jusque dans le tableau, jamais le backend demandé

  # Panne : un tableau qui compare des conditions différentes sans le dire. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e31_same_conditions
  Scénario: Écrire tout écart de condition sur sa ligne
    Étant donné les relevés de plusieurs moteurs au même point
    Quand un relevé diffère par l'empreinte du prompt, le contexte, le nombre de tokens ou l'état thermique de départ
    Alors l'écart est écrit sur sa ligne, avec la valeur demandée et la valeur obtenue
    Et une ligne sans écart déclaré a exactement les conditions du point

  # Panne : un concurrent mal réglé, donc battu injustement. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e32_thread_trial
  Scénario: Choisir les threads par un essai consigné
    Étant donné chaque nombre de threads proposé pour un moteur
    Quand l'essai court est fait
    Alors le plus rapide est gardé pour toute la série et chaque essai est consigné
    Et à égalité, le plus petit nombre est gardé
    Et une valeur que le moteur refuse est consignée sans arrêter l'essai
    Et un essai repris avec d'autres nombres classe aussi les essais déjà consignés dans la même configuration

  # Panne : un chiffre anormal d'un concurrent publié tel quel. Sert D12, OP-9. Preuve : banc.
  @implemented @bdd_e33_doubtful_setup
  Scénario: Signaler un réglage douteux
    Étant donné le chiffre publié par un moteur et la tolérance de contrôle
    Quand la mesure au point long sort de cette tolérance
    Alors toutes les lignes de ce moteur sur cet appareil portent « réglage douteux »
    Et sans chiffre publié comparable, elles portent « non vérifié »
    Et le tableau écrit par un lancement et celui que l'on reconstruit de ses relevés sont identiques, contrôle compris

  # Panne : un contexte long mesuré sur CPU seul. Sert D12. Preuve : banc.
  @implemented @bdd_e45_load_points_on_gpu_only
  Scénario: Garder les points de charge pour les backends GPU
    Étant donné la campagne par défaut et ses points de charge
    Quand le banc déroule la liste des séries
    Alors chaque point de charge tombe sur le meilleur backend GPU de son moteur, et sur lui seul
    Et aucun backend CPU ne reçoit un point au-dessus de la frontière de contexte du CPU

  # Panne : un point de charge qui échoue sans dire pourquoi, ou un contexte réduit en silence. Sert D12, D16. Preuve : banc.
  @implemented @bdd_e46_load_refusal_on_the_line
  Scénario: Écrire le refus d'un point de charge sur sa ligne
    Étant donné le point dont le contexte est celui que le fichier déclare
    Quand un moteur ne sait pas régler son contexte, ou qu'il refuse lui-même le point
    Alors le point est marqué refusé avec la raison, sur la ligne du moteur
    Et aucun contexte plus petit n'est mesuré à sa place

  # Panne : le plus gros modèle lancé sur le téléphone. Sert D11, D12. Preuve : banc.
  @implemented @bdd_e47_largest_model_on_desk_only
  Scénario: Garder le plus gros modèle pour le PC
    Étant donné l'entrée du plus gros modèle, pour llama.cpp
    Quand la campagne le demande sur le PC, puis sur le téléphone
    Alors la série du PC est déroulée
    Et celle du téléphone est refusée avant tout lancement

  # Panne : deux moteurs comparés avec des KV de formats différents, sans que la ligne le dise. Sert D12, D19, OP-9. Preuve : banc.
  @implemented @bdd_e48_kv_format_on_the_line
  Scénario: Écrire le format du KV sur chaque ligne
    Étant donné une campagne où un moteur tient son KV dans un format et le nôtre dans deux
    Quand le banc écrit les relevés, puis les réunit
    Alors chaque ligne porte le format de son KV, et deux formats ne se mêlent jamais
    Et face à un moteur, la ligne du nôtre au même format et aux mêmes tailles est désignée

  # Panne : un gain annoncé sur une seule session, ou plus petit que ce que le banc sait distinguer. Sert D12, D20, OP-9. Preuve : banc.
  @implemented @bdd_e49_gain_needs_paired_sessions
  Scénario: N'annoncer un gain que sur des sessions appariées
    Étant donné un plan écrit d'avance, avec un nombre minimal de sessions et un écart minimal
    Quand je compare deux séries qui ont moins de sessions, un ordre jamais alterné ou un écart plus petit
    Ou dont un côté a changé, n'a pas reçu les mêmes tailles, ou ne prouve pas le format de son KV
    Alors la ligne dit « non concluant » et nomme ce qui manque
    Et avec assez de sessions appariées et un écart qui garde son signe, elle annonce le gain et cite sa feuille de l'arbre
