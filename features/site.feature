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
