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
  Scénario: Tenir une conversation dans 512 tokens
    Étant donné une conversation commencée
    Quand j'envoie un nouveau message
    Alors le moteur relit les échanges précédents avant de répondre
    Et les plus anciens sont retirés un par un quand la fenêtre est pleine
    Et un message refusé, trop long à lui seul, laisse la conversation intacte

  @planned @bdd_w13_live_figures
  Scénario: Mesurer chaque réponse pendant son écriture
    Étant donné une réponse en cours
    Quand les tokens arrivent
    Alors la page affiche tokens par seconde, premier token, lecture, contexte et mémoire
    Et le chemin affiché est celui que le moteur a ouvert, avec son temps de démarrage
    Et le budget de mémoire n'apparaît que sur une carte graphique
    Et le temps de chargement du moteur n'entre pas dans le premier token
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
  Scénario: Choisir le modèle en Auto selon le matériel
    Étant donné un menu avec Auto, Bonsai 1.7B, 4B, 9B et 27B
    Et une vraie carte graphique dont les limites acceptent chaque table
    Quand les moteurs de la page savent exécuter les quatre modèles
    Alors Auto prend le plus grand dont le plan tient dans un quart de la mémoire
      | mémoire annoncée | modèle      |
      | inconnue         | Bonsai 1.7B |
      | 4 Gio            | Bonsai 1.7B |
      | 8 Gio            | Bonsai 4B   |
      | 16 Gio           | Bonsai 9B   |
      | 32 Gio           | Bonsai 27B  |

  @planned @bdd_w21_model_choice
  Scénario: Choisir le modèle soi-même
    Étant donné une conversation commencée avec un modèle
    Quand j'en prends un autre dans le menu
    Alors le message suivant le charge et lui donne la conversation à relire
    Et mon choix est retrouvé à la visite suivante
    Et un modèle que l'appareil ou les moteurs ne peuvent pas ouvrir est grisé, avec sa raison
    Et un téléphone ou une connexion limitée garde le plus petit en Auto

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
  Scénario: Lire un échange plié et tissé
    Étant donné une question envoyée au modèle
    Quand le moteur la lit
    Alors la lumière passe sur les signes de cette question
    Quand la réponse s'écrit
    Alors elle reste du texte, avec ses 64 derniers octets tissés dessous
    Et la question est un onglet du papier, qui sort du bord de la feuille
    Quand je pose la question suivante
    Alors l'échange précédent se replie sur un seul rang de signes
    Et un lecteur d'écran entend la réponse entière, jamais les signes

  @planned @bdd_w26_ask_and_stop
  Scénario: Écrire, envoyer et arrêter au clavier
    Étant donné le champ de message, son bouton et le menu, chacun avec son nom
    Quand je tape
    Alors les derniers octets du message s'écrivent en signes au-dessus du champ
    Quand j'envoie avec Entrée
    Alors l'arche Ask se retourne en Stop, et Stop reçoit le focus
    Et une touche Entrée restée enfoncée n'arrête rien
    Quand j'appuie de nouveau sur Entrée
    Alors la réponse s'arrête et le focus revient au champ

  @planned @bdd_w27_model_weights
  Scénario: Voir le poids de chaque modèle à côté du menu
    Étant donné quatre arches emboîtées, une par modèle
    Quand un modèle est choisi, par Auto ou par moi
    Alors la surface de chaque arche suit le poids réel de son fichier
    Et seule l'arche du modèle choisi est pleine
    Et le menu reste une liste native, au clavier comme au toucher

  @planned @bdd_w28_motion
  Scénario: Finir chaque mouvement à sa place
    Étant donné un navigateur qui accepte les animations
    Quand la console monte, que le chargeur ondule ou que Ask se retourne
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
  Scénario: Voir la fin d'une réponse et ses boutons
    Étant donné une réponse plus haute que l'écran
    Quand elle se termine et que je n'ai pas remonté la page
    Alors Copy est entier au-dessus de la bande du champ
    Mais si j'ai remonté la page, elle ne bouge pas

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
