# language: fr
Fonctionnalité: Essayer le moteur sur la page d'accueil
  Le registre relie @implemented aux tests Rust. Ces scénarios décrivent une
  page : web/tests/site.mjs et web/tests/site-browser.mjs les exécutent sous
  leur identifiant. Ils restent @planned dans le registre, et docs/BDD.md
  donne leur dernier résultat.

  @planned @bdd_w10_device_path
  Scénario: Choisir la voie de calcul selon le matériel
    Étant donné un navigateur qui annonce sa carte graphique et ses capacités WebAssembly
    Quand la page demande le moteur
    Alors elle choisit WebGPU avec une vraie carte et la suspension de WebAssembly
    Et sinon WASM SIMD, puis WASM scalaire
    Et elle affiche la voie que le moteur a réellement ouverte
    Et les modèles que le moteur n'exécute pas ne sont jamais annoncés comme utilisables

  @planned @bdd_w11_first_message
  Scénario: Répondre au premier message sans préparation
    Étant donné une première visite, sans modèle dans le navigateur
    Quand j'envoie un message
    Alors la page télécharge le fichier Bonsai épinglé depuis le dépôt de son éditeur
    Et elle affiche l'avancement, puis la réponse au message envoyé
    Et aucune requête ne sort de la page avant cette action

  @planned @bdd_w12_conversation
  Scénario: Tenir une conversation dans le contexte du moteur
    Étant donné une conversation commencée
    Quand j'envoie un nouveau message
    Alors le moteur relit les échanges précédents avant de répondre
    Et les plus anciens sont retirés un par un quand le contexte est plein
    Et un message refusé, trop long à lui seul, laisse la conversation intacte

  @planned @bdd_w13_live_figures
  Scénario: Mesurer chaque réponse pendant son écriture
    Étant donné une réponse en cours
    Quand les tokens arrivent
    Alors une ligne sous elle donne tokens par seconde, premier mot, lecture et mémoire
    Et le contexte occupé se lit sous le champ
    Et le chemin affiché est celui que le moteur a ouvert, avec son temps de démarrage
    Et le budget de mémoire n'apparaît que sur une carte graphique
    Et le temps de chargement du moteur n'entre pas dans le premier mot
    Et une valeur inconnue s'affiche comme un tiret, jamais comme zéro mesuré

  @planned @bdd_w14_stop_and_resume
  Scénario: Arrêter une réponse puis continuer
    Étant donné une réponse en cours
    Quand j'appuie sur Stop
    Alors le texte déjà écrit reste visible et l'échange sort de la conversation
    Et le message suivant rouvre le moteur sans nouveau téléchargement

  @planned @bdd_w15_saved_model
  Scénario: Garder ou retirer le modèle du navigateur
    Étant donné un modèle déjà téléchargé
    Quand je reviens sur la page
    Alors il s'ouvre sans téléchargement
    Et je peux le retirer du navigateur
    Et un fichier de taille différente est refusé

  @planned @bdd_w16_layout
  Scénario: Lire et écrire sur chaque largeur d'écran
    Étant donné un écran de 360 à 1920 pixels de large
    Quand la page s'affiche avec les valeurs les plus longues
    Alors aucun texte n'est coupé et rien ne défile sur le côté
    Et le champ de message reste visible dès le premier écran
    Et les mots restent sur le papier, sous les coins arrondis de l'arche

  @planned @bdd_w17_self_contained
  Scénario: Servir la page sans dépendance extérieure
    Étant donné le dossier construit
    Quand un serveur de fichiers le publie
    Alors chaque fichier, police comprise, vient de ce dossier
    Et la page n'utilise que l'interface publique du moteur

  @planned @bdd_w18_design_tokens
  Scénario: Dessiner la page avec ses seuls tokens
    Étant donné les feuilles de style et les scripts de la page
    Quand une couleur, une taille, une durée ou une police est écrite hors des tokens
    Alors le test de la page échoue en nommant le fichier et la valeur
    Et un token jamais lu ou jamais défini échoue aussi
    Et aucun script ne recopie une dimension de la mise en page

  @planned @bdd_w19_claims
  Scénario: Montrer chaque affirmation par un mouvement
    Étant donné une affirmation de la page et ses chiffres
    Quand elle entre dans l'écran
    Alors un seul mouvement la démontre, puis s'arrête sur l'état final
    Et les deux vitesses comparées viennent de la même session de mesure
    Et chaque piste joue à sa vitesse mesurée, en temps réel
    Et sans animation, l'état final est affiché directement

  @planned @bdd_w20_model_menu
  Scénario: Ne rien promettre en Auto
    Étant donné un menu avec Auto, Bonsai 1.7B, 2B, 4B, 9B et 27B
    Et un navigateur, dont aucun ne dit la mémoire libre d'une carte graphique
    Quand je laisse Auto
    Alors il prend le modèle qui s'ouvre sur tout appareil, et le dit
    Et chaque modèle plus grand que l'appareil peut ouvrir dit la mémoire qu'il lui faut, à un clic
    Quand je change de modèle pendant qu'un autre se charge
    Alors rien de l'autre ne reste, ni son fichier ni son refus

  @planned @bdd_w21_model_choice
  Scénario: Choisir le modèle et la voie soi-même
    Étant donné une conversation commencée avec un modèle
    Quand j'en prends un autre dans le menu
    Alors le message suivant le charge et lui donne la conversation à relire
    Et mon choix est retrouvé à la visite suivante
    Et un modèle que l'appareil ou les moteurs ne peuvent pas ouvrir est fermé, avec sa raison
    Et un téléphone ou une connexion limitée garde le plus petit en Auto
    Quand je change la voie de calcul entre Auto, WebGPU et CPU
    Alors le moteur se rouvre dessus au message suivant, sans nouveau téléchargement
    Et WebGPU reste fermé quand le navigateur ne peut pas l'ouvrir

  @planned @bdd_w22_wall
  Scénario: Voir le grand logo derrière la console
    Étant donné un mur de signes qui écrit le README du projet
    Quand j'ouvre la page sans avoir encore parlé au modèle
    Alors la console attend en bas et le grand logo l'entoure, sur le même centre
    Et la console reste devant, sans que le mur passe sur un mot
    Quand la première réponse commence
    Alors la console monte sous l'en-tête et le mur s'assombrit
    Et sans animation, chaque position est prise directement

  @planned @bdd_w23_loader
  Scénario: Suivre le téléchargement du modèle signe par signe
    Étant donné un chargeur de 128 signes en huit anneaux de même surface par signe
    Quand les octets du modèle arrivent
    Alors les signes s'allument du centre vers le bord, à la part reçue du fichier
    Et chaque signe prend un bit d'octets qui viennent d'arriver
    Et le grand logo du mur s'allume à la même part
    Quand le moteur vérifie le fichier puis démarre
    Alors tous les signes ondulent, sans pourcentage inventé
    Et une fois prêt, ils se replient en trois arches jusqu'au premier token

  @planned @bdd_w24_typefaces
  Scénario: Lire la page dans ses propres polices
    Étant donné les titres en Gabarito et le texte en Figtree
    Quand la page se dessine
    Alors chaque police vient du dossier de la page, avec sa licence
    Et un chiffre qui change garde la même largeur

  @planned @bdd_w25_woven_talk
  Scénario: Savoir qui parle sans lire
    Étant donné une question envoyée au modèle
    Alors elle est à droite, dans une arche ronde en haut et plate en bas
    Et tant que le moteur la lit, trois arches ondulent à la place de la réponse
    Quand la réponse s'écrit
    Alors elle est à gauche, à même la feuille, avec ses derniers octets tissés dessous sur un rang
    Quand je pose la question suivante
    Alors l'échange précédent pâlit et perd ses boutons
    Et un lecteur d'écran entend la réponse entière, jamais les signes

  @planned @bdd_w26_ask_and_stop
  Scénario: Écrire, envoyer et arrêter au clavier
    Étant donné le champ de message et son bouton, chacun avec son nom
    Quand j'envoie avec Entrée
    Alors l'arche Ask se retourne en Stop, et Stop reçoit le focus
    Et une touche Entrée restée enfoncée n'arrête rien
    Quand j'appuie de nouveau sur Entrée
    Alors la réponse s'arrête et le focus revient au champ
    Et sur un écran tactile il va au chat, pour que le clavier ne couvre pas la réponse

  @planned @bdd_w27_model_weights
  Scénario: Lire le menu des modèles
    Étant donné le menu du modèle ouvert au-dessus du champ
    Alors chaque ligne donne un nom, le poids réel du fichier, et la raison quand elle est fermée
    Et une seule arche est pleine, celle du modèle choisi
    Et les choix sont des boutons radio natifs, au clavier comme au toucher
    Et je peux y ouvrir un fichier local ou retirer le modèle gardé

  @planned @bdd_w28_motion
  Scénario: Finir chaque mouvement à sa place
    Étant donné un navigateur qui accepte les animations
    Quand la console monte, que le chargeur ondule, que Ask se retourne ou que le chat s'agrandit
    Alors à mi-course rien ne défile sur le côté et le champ reste à l'écran
    Et à la fin chaque élément est là où il serait sans animation

  @planned @bdd_w29_copy_and_again
  Scénario: Copier une réponse, reposer une question arrêtée
    Étant donné une conversation avec le modèle
    Quand une réponse va à son terme
    Alors seule la dernière réponse propose Copy, sans Try again
    Quand j'appuie sur Copy
    Alors son texte, sans les signes, est dans le presse-papiers et le bouton le dit
    Et sans presse-papiers, le texte est sélectionné et le bouton le dit aussi
    Quand j'arrête une réponse
    Alors Try again apparaît sous elle
    Quand j'appuie sur Try again
    Alors la même question part dans un nouvel échange, et le brouillon du champ reste
    Et le modèle répond en entier, sans relire la réponse arrêtée

  @planned @bdd_w30_online_page
  Scénario: Mettre la page en ligne sans héberger de modèle
    Étant donné la page construite, avec ses tests passés
    Quand un changement de la page arrive sur main
    Alors GitHub Pages reçoit ce dossier, et lui seul
    Et il ne contient aucun poids: l'appareil prend le modèle chez son éditeur
    Et une pull request construit la page sans la mettre en ligne
    Et tant que Pages n'est pas activé, rien ne part et le workflow dit quoi régler

  @planned @bdd_w31_end_in_view
  Scénario: Lire une réponse depuis son début
    Étant donné une réponse plus haute que l'écran
    Quand j'envoie la question
    Alors elle se place en haut du chat et la réponse grandit dessous
    Et rien ne défile tout seul pendant l'écriture
    Et une fois en bas, Copy est entier au-dessus du champ

  @planned @bdd_w32_wall_to_the_foot
  Scénario: Garder le mur derrière l'arche en descendant
    Étant donné une console plus haute que l'écran
    Quand je descends jusqu'à son pied
    Alors le mur de signes couvre tout le fond visible de la console

  @planned @bdd_w33_licences_shown
  Scénario: Lire les licences dans le navigateur
    Étant donné la page sur un hébergement statique
    Quand j'ouvre MIT License ou Notices
    Alors le navigateur affiche le texte complet, sans le télécharger

  @planned @bdd_w34_readme_opens_the_page
  Scénario: Ouvrir la page en ligne depuis le README
    Étant donné le README du dépôt
    Quand je cherche à essayer TacosGPU sans rien installer
    Alors un lien vers la page en ligne vient avant la première commande
    Et il dit ce que la page télécharge, d'où, et que mes messages restent chez moi

  @planned @bdd_w35_clear_box
  Scénario: Comprendre la boîte au premier regard
    Étant donné une première visite
    Quand je regarde la console
    Alors un seul champ de papier dit à qui j'écris
    Et le modèle, le raisonnement et Ask sont dans cette boîte, chacun avec son nom
    Et une ligne dit que ça tourne ici, et ce que la première question télécharge
    Et un menu ouvert se ferme avec Échap, un choix ou un clic ailleurs, et rend le focus

  @planned @bdd_w36_reasoning
  Scénario: Régler le raisonnement et la longueur
    Étant donné le menu du raisonnement
    Quand je choisis Step by step
    Alors un message système demande les étapes, et la conversation gardée ne le contient pas
    Quand je choisis One sentence
    Alors un message système demande une seule phrase
    Et Think first reste fermé, avec sa raison, pour un modèle qui ne réfléchit pas
    Quand le modèle sait réfléchir
    Alors Think first demande la réflexion et les autres modes la refusent, sans budget
    Et la réflexion s'écrit à part dans un tiroir fermé, avec son nombre de tokens, puis avec sa durée quand la réponse commence
    Et le tiroir ouvert montre les derniers mots au-dessus du champ, même quand un clavier prend le bas de l'écran
    Et une réponse coupée ou arrêtée pendant la réflexion le dit, sans rester vide et muette
    Et Think first reste choisi d'une question à l'autre, jusqu'à ce que je le retire
    Et il reste choisi après une nouvelle conversation, un Stop, une erreur et un moteur rouvert
    Quand je passe à un modèle qui ne réfléchit pas, puis reviens à un modèle qui réfléchit
    Alors mon choix revient

  @implemented @bdd_w140_site_shows_thinking_apart @navigateur
  Scénario: Montrer la réflexion à part de la réponse
    Étant donné un modèle hybride ouvert sur le site
    Quand le visiteur pose plusieurs questions de suite avec la réflexion, puis sans
    Alors chaque réponse a sa réflexion tant que le mode est activé, et aucune ensuite
    Et la réflexion se lit à part de la réponse, dans un tiroir que le visiteur ouvre
    Et la page ne propose ce choix qu'aux modèles qui l'ont

  @planned @bdd_w37_full_screen
  Scénario: Écrire en plein écran, puis revenir au site
    Étant donné la page d'accueil
    Quand je touche le champ, que je tape ou que j'envoie une question
    Alors le chat prend tout l'écran, avec un bouton Back to the site
    Et le champ reste visible au-dessus du clavier du téléphone
    Quand j'appuie sur ce bouton, sur Échap ou sur le retour du téléphone
    Alors le site revient, et mon brouillon, le téléchargement et la réponse continuent
    Et la console montre le dernier échange, avec un bouton pour rouvrir le chat
    Et parcourir la page au clavier n'ouvre rien tant que je n'écris pas

  @planned @bdd_w38_written_form
  Scénario: Lire les listes et le gras que le modèle écrit
    Étant donné une réponse avec des listes et du gras en Markdown
    Quand elle s'affiche, même à moitié écrite
    Alors je vois des listes et du gras, sans astérisques
    Et une formule sur une ligne montre ses signes, comme × ou ≤, sans ses commandes
    Et une puissance comme 2**3, une balise ou un lien restent du texte
    Et une ligne en retrait, comme dans du code, garde ses espaces
    Et Copy prend le texte tel que le modèle l'a écrit

  @planned @bdd_w39_readme_banners
  Scénario: Voir les bannières du README sur mon écran
    Étant donné le README du dépôt, en clair ou en sombre, sur un ordinateur ou un téléphone
    Quand il s'affiche
    Alors chaque bannière a un dessin pour chacun des quatre cas
    Et celui de l'ordinateur en clair sert quand rien d'autre ne convient
    Et un texte dit ce que l'image montre

  @planned @bdd_w40_banner_figures
  Scénario: Croire ce que les bannières montrent
    Étant donné les mesures de research/baseline/README.md et le bloc Q1_0 du moteur
    Quand je compare les dessins et le tableau du README avec ces sources
    Alors les 128 signes de la bannière de tête épellent « Local inference. »
    Et la course donne à chaque token son instant mesuré, dans les deux campagnes
    Et le tableau dessiné et sa version en texte portent les mêmes chiffres que la source

  @planned @bdd_w41_quiet_banners
  Scénario: Lire le README sans être dérangé
    Étant donné une bannière animée
    Quand elle joue
    Alors elle s'arrête en moins de cinq secondes, et la course se repose entre deux départs
    Et avec un mouvement réduit elle montre tout de suite son image finale
    Et aucune bannière n'exécute de script ni ne charge autre chose qu'elle-même

  @planned @bdd_w42_banner_links
  Scénario: Aller plus loin depuis une bannière
    Étant donné le README du dépôt
    Quand je touche une porte ou la réponse
    Alors j'arrive à une section qui existe, ou à la page en ligne
    Et le bloc plié s'ouvre sur place, sans script

  @planned @bdd_w43_sized_claims
  Scénario: Voir la taille d'un chiffre dire sa valeur
    Étant donné les chiffres de la page, pris dans le dépôt
    Quand une preuve joue
    Alors chaque débit de la course grandit avec ses tokens, et sa taille finale suit sa valeur
    Et le plan montre 232 MiB pendant que les tables se posent, puis 344 avec le cache
    Et les 18 octets prennent la place que les 512 laissent
    Et aucun chiffre intermédiaire n'est inventé, et rien ne bouge autour
    Et avec un mouvement réduit chaque chiffre est tout de suite à sa taille finale

  @planned @bdd_w44_sized_figures
  Scénario: Suivre un débit et un téléchargement à leur taille
    Étant donné un téléchargement ou une réponse en cours
    Quand sa valeur change
    Alors le nombre de MiB grandit avec la part reçue
    Et le débit grandit avec sa valeur, au rythme de son anneau et pas à chaque token
    Et il reste lisible quand il est lent, sans déplacer le reste de la ligne
    Et le premier mot, la lecture, la mémoire et le contexte gardent leur taille

  @planned @bdd_w105_models_today
  Scénario: Voir ce qui fait tourner chaque modèle aujourd'hui
    Étant donné les fichiers que le moteur accepte, en ligne de commande et dans le navigateur
    Quand je lis la liste des modèles de la page et son menu
    Alors chaque fichier y est une fois, du plus petit au plus grand, et aucun autre
    Et le menu n'ouvre que ceux que le navigateur et la machine peuvent tenir
    Et chaque autre est fermé, avec sa raison
    Et Auto dit qu'il prend le modèle qui s'ouvre sur tout appareil

  @planned @bdd_w106_figures_of_the_files
  Scénario: Lire les chiffres que les fichiers disent
    Étant donné les relevés du dépôt, écrits depuis l'en-tête de chaque fichier GGUF
    Quand la page est construite
    Alors le poids, le contexte, la mémoire et le cache par token de chaque modèle en viennent
    Et aucun de ces chiffres n'est écrit à la main dans la page
    Et la page dit que le chat a le contexte du fichier, sur toute voie
    Quand un relevé change et que la page construite ne le suit pas
    Alors son test échoue en nommant le modèle
    Et ce changement, même seul, fait construire de nouveau la page en ligne

  @planned @bdd_w107_whole_answer
  Scénario: Laisser une réponse aller à son terme
    Étant donné une question posée au modèle
    Quand il répond
    Alors sa réponse s'arrête à la fin de son texte ou du contexte, et la page ne fixe aucune autre limite
    Et quand le contexte la coupe, la page le dit, avec le nombre de tokens
    Quand la conversation ne laisse plus la place de sa plus longue réponse
    Alors les échanges les plus anciens sortent, un par un, avant que la question ne parte
    Et le dernier échange reste tant que la question tient à côté de lui
    Et il sort aussi quand le contexte a coupé sa réponse et ne laisse pas la place d'une autre aussi longue
    Et la page dit si toute la conversation est sortie, ou seulement le début

  @planned @bdd_w115_site_opens_file_context @navigateur
  Scénario: Ouvrir le contexte du fichier dans la conversation du site
    Étant donné un modèle que le navigateur tient
    Quand je l'ouvre et que la conversation s'allonge
    Alors le contexte est celui que le fichier déclare, et une réponse n'a pas d'autre borne
    Et le KV et la mémoire affichés sont ceux que le moteur a pris
    Et une carte garde les clés et les valeurs des hybrides en 4 bits, et celles du 1.7B en flottants
    Et sans WebGPU aussi, la mémoire suit le texte, et la page dit quand il n'y en a plus

  @planned @bdd_w116_site_offers_what_opens @navigateur
  Scénario: Ne proposer que ce que l'appareil ouvre
    Étant donné les modèles du moteur et l'appareil du visiteur
    Quand la page dresse sa liste
    Alors chaque modèle proposé s'ouvre et répond sur cet appareil
    Et un modèle que l'appareil ne tient pas reste dans la liste, avec la raison

  @planned @bdd_w141_phone_opens_within_its_limits @navigateur
  Scénario: Ouvrir sur un téléphone ce que ses limites permettent
    Étant donné un navigateur qui se dit sur un téléphone, et la liste des modèles
    Quand la page dresse sa liste
    Alors chaque modèle que ses limites permettent peut y être choisi, sauf le 27B, réservé à un ordinateur avec une carte graphique, qui le dit
    Et un modèle que personne n'a contrôlé sur un téléphone le dit, avec la mémoire qu'il demande
    Et une limite qui le ferme sur un ordinateur le ferme aussi, avec la même raison
    Et sa carte partage chaque ligne d'une table du 1.7B entre quatre voies, comme celle d'une machine ARM, et un modèle hybride en garde seize

  @planned @bdd_w144_site_reads_by_batches @navigateur
  Scénario: Lire une question par paquets dans la conversation du site
    Étant donné un modèle hybride ouvert sur une carte graphique
    Et un navigateur dont les shaders multiplient des octets groupés
    Quand je pose une question
    Alors la page la fait lire par autant de tokens à la fois qu'un envoi en tient
    Et la réponse est celle de la même question lue un token à la fois
    Et sans cette fonction du navigateur, ou pour le 1.7B, chaque token est lu seul
