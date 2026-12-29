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
    Alors la page affiche tokens par seconde, premier token, lecture, contexte, mémoire et démarrage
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
    Et le chat tient dans un seul écran, champ de message compris

  @planned @bdd_w17_self_contained
  Scénario: Servir la page sans dépendance extérieure
    Étant donné le dossier construit
    Quand un serveur de fichiers le publie
    Alors chaque fichier, police comprise, vient de ce dossier
    Et la page n'utilise que l'interface publique du moteur
