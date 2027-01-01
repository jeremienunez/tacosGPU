# language: fr
Fonctionnalité: Admission d'une génération dans le worker CPU

  @implemented @bdd_w06_worker_limits
  Scénario: Borner chaque requête avant le prefill
    Étant donné la fenêtre du contexte de la création du module
    Quand je présente les nombres de tokens et d'octets UTF-8 d'une requête
    Alors un prompt positif est admis tant qu'il tient seul dans la fenêtre, quel que soit le quota positif
    Et une entrée vide, un quota nul ou un prompt plus long que la fenêtre sont refusés sans débordement
    Et la taille d'une entrée n'a pas de borne écrite : aucun texte qui tient dans la fenêtre n'est refusé pour ses octets
    Et un fichier de taille incorrecte est refusé avant toute lecture GGUF

  @implemented @bdd_w09_messages
  Scénario: Lire les messages d'une conversation transmis par la page
    Étant donné des messages transmis avec leur rôle, leur longueur et leur texte UTF-8
    Quand le worker lit la conversation
    Alors chaque message garde son rôle et tous les octets de son texte
    Et une conversation vide, un rôle inconnu, une longueur fausse ou un texte non UTF-8 sont refusés
    Et le nombre de messages n'a pas de borne écrite : seule la fenêtre du contexte le limite

  @implemented @bdd_w94_web_context_chosen
  Scénario: Donner le contexte à la création du module web
    Étant donné le module web et le fichier 1.7B
    Quand je le crée avec deux contextes que la table des réglages propose
    Alors avec le premier il rend les sorties relevées
    Et avec le second il accepte un prompt que le premier refusait, borné par ce contexte seul
    Et un quota plus grand que la place ne change rien à la réponse : le contexte seul borne une génération

  @implemented @bdd_w95_web_memory_refusal
  Scénario: Refuser un contexte que la mémoire ne tient pas
    Étant donné un contexte que le fichier permet mais que le budget accordé ne tient pas
    Quand je crée le module
    Alors la création est refusée avec la raison et le nom du réglage
    Et aucun contexte plus petit n'est pris à la place
    Et le module construit sans réglage n'écrit aucun plafond de mémoire : seule la machine refuse

  @implemented @bdd_w142_processor_follows_the_text
  Scénario: Prendre la mémoire d'un texte sur le processeur quand il avance
    Étant donné un fichier qui déclare un contexte, et le processeur
    Quand j'ouvre le modèle, puis que je demande des textes courts et longs
    Alors l'ouverture ne prend la place d'aucun token, et le contexte est celui demandé
    Et un texte prend au plus deux fois ses places
    Et des places pleines sont doublées, et non prises une à une
    Et chaque token est celui d'une session qui a pris toutes ses places d'abord
    Et quand la machine n'a plus de place, la réponse le dit et garde ce qui précède
    Et un prompt sans place est refusé, puis le modèle répond encore

  # Son nom date d'avant le plan calculé, que le WebGPU du 1.7B attendait. Il ne change pas.
  @implemented @bdd_w96_webgpu_waits
  Scénario: Ne refuser au WebGPU du 1.7B que ce que son plan refuse
    Étant donné le fichier 1.7B et une carte qui n'offre que ce que la norme garantit
    Quand je demande un contexte, de 1 à celui que le fichier déclare
    Alors il est admis, qu'il soit ou non celui des anciens noyaux
    Et un budget d'un octet de moins le refuse avant toute création, avec la raison et le nom du réglage
    Et rien ne bascule vers le CPU ni vers un autre contexte

  @planned @bdd_w99_page_encodes_within_capacity
  Scénario: Ne pas encoder au-delà de ce que le moteur prend
    Étant donné un module créé, et ce que le moteur dit qu'une requête peut envoyer pour son contexte
    Quand je demande un texte plus grand que cette capacité
    Alors la page le refuse sans rien envoyer au worker
    Et elle n'a pas pris plus de mémoire que cette capacité
    Et aucun nombre n'est écrit dans la page

  @planned @bdd_w100_request_after_refusal
  Scénario: Servir une requête valide après un refus
    Étant donné un module dont une requête vient d'être refusée pour sa taille
    Quand je demande ensuite un texte que son contexte tient, plus long que l'ancienne borne d'octets
    Alors il est servi avec les tokens de la ligne de commande

  # Les deux suivants sont tenus par des tests Rust sans scénario, par Node et par le navigateur.
  @planned @bdd_w112_quota_past_the_room
  Scénario: Générer jusqu'à la fin du texte ou du contexte
    Étant donné un module web et un prompt que son contexte tient
    Quand je génère sans quota, puis avec un quota plus grand que la place qui reste
    Alors la génération s'arrête à la fin du texte ou du contexte, et dit laquelle
    Et les tokens sont ceux de la ligne de commande au même contexte
    Et seul un prompt trop long pour le contexte est refusé

  @planned @bdd_w113_web_file_answers
  Scénario: Laisser le fichier répondre dans le module web
    Étant donné un module web créé sans contexte
    Quand le chemin choisi tient la longueur que le fichier déclare, puis quand il ne la tient pas
    Alors le contexte est cette longueur dans le premier cas
    Et dans le second la création est refusée avec la raison et le nom du réglage, sans contexte plus petit
    Et le chemin de calcul et la précision, que le fichier ne dit pas, sont refusés par leur nom quand ils manquent

  # Un modèle hybride sur la carte : le fichier, puis le texte.

  @implemented @bdd_w45_import_any_cut
  Scénario: Préparer les poids quel que soit le découpage
    Étant donné un fichier hybride d'essai
    Quand je le donne d'un seul morceau, octet par octet, ou coupé à chaque place d'un bloc
    Alors les plans de signes, les échelles et les poids flottants sont identiques
    Et la mémoire de travail est celle d'un morceau mis en forme pour la carte, jamais celle du fichier

  @implemented @bdd_w46_digest_first
  Scénario: Vérifier tout le fichier avant de le dire prêt
    Étant donné un fichier dont un octet diffère dans le premier, le dernier ou un morceau du milieu
    Quand le worker l'importe par morceaux
    Alors l'empreinte calculée au fil de l'eau est celle du fichier entier
    Et le modèle n'est jamais annoncé prêt et aucun token ne sort

  @implemented @bdd_w47_large_file
  Scénario: Suivre une position au-delà de 32 bits
    Étant donné un répertoire dont des tenseurs commencent au-delà de ce que le WASM adresse
    Quand le worker calcule les morceaux à lire et leur destination
    Alors chaque position est exacte
    Et un modèle hors de portée est refusé avant la lecture des poids, avec la raison

  @implemented @bdd_w48_file_changes @navigateur
  Scénario: Refuser un fichier qui change pendant sa lecture
    Étant donné un chargement en cours
    Quand le fichier devient plus court, plus long ou illisible
    Alors le chargement s'arrête avec la raison et rien n'est gardé sur le GPU
    Et le bon fichier se charge ensuite sans recharger la page

  @implemented @bdd_w51_backend_reason @navigateur
  Scénario: Dire quel chemin est ouvert et pourquoi
    Étant donné un navigateur sans WebGPU, sans suspension du WebAssembly, ou dont la seule carte est émulée par logiciel
    Quand je charge un modèle hybride en demandant le GPU
    Alors le worker rend la raison précise
    Et il n'annonce jamais le GPU pour un calcul fait ailleurs

  @implemented @bdd_w52_worker_decides
  Scénario: Décider de l'arrêt dans le worker Rust
    Étant donné un exécutant simulé qui rend des suites de tokens connues
    Quand le worker mène une génération
    Alors le quota, la fin de texte et le contexte plein arrêtent au même token que la session CPU
    Et un caractère réparti sur plusieurs tokens sort entier
    Et une réponse vide, trop longue ou hors du vocabulaire arrête avec une erreur, sans texte de plus

  @implemented @bdd_w53_request_refused
  Scénario: Refuser une demande avant le premier appel GPU
    Étant donné un exécutant simulé et des réglages résolus
    Quand je donne un texte vide, trop long ou non UTF-8, un identifiant hors du vocabulaire ou un quota nul
    Alors la demande est refusée avec son motif et l'exécutant n'a rien reçu
    Et la demande exactement à la limite est acceptée
    Et la demande valide suivante donne sa sortie habituelle

  @implemented @bdd_w54_result_trace
  Scénario: Joindre les réglages à chaque résultat du worker
    Étant donné une génération terminée, arrêtée ou refusée
    Quand le worker rend son compte
    Alors il donne les réglages résolus, leur origine, l'emplacement des blocs et la raison de l'arrêt
    Et il ne donne ni le prompt ni un chemin de fichier

  @implemented @bdd_w55_requests_in_turn @navigateur
  Scénario: Enchaîner des demandes sans contamination
    Étant donné un moteur chargé
    Quand je joue une demande seule, puis après une plus longue, une plus courte, une annulée et une refusée
    Alors ses tokens et ses scores sont identiques au bit à chaque fois
    Et une demande lancée pendant une autre reçoit « occupé » sans la perturber

  @implemented @bdd_w56_late_read @navigateur
  Scénario: Ignorer une lecture arrivée trop tard
    Étant donné une demande annulée alors qu'une lecture GPU est en attente
    Quand cette lecture arrive, avant ou après le début de la demande suivante
    Alors aucun de ses tokens n'est remis
    Et la demande suivante a sa sortie habituelle

  @implemented @bdd_w111_web_no_hidden_bound
  Scénario: Ne laisser aucune borne dans le budget ni dans la requête
    Étant donné le backend WebGPU et un contexte que la carte tient
    Quand je ne donne pas de budget, puis un budget au-delà d'un entier de 32 bits, puis un budget plus petit que le contexte entier demandé
    Alors les deux premiers sont admis, et le troisième refusé avec les deux montants avant tout tampon
    Et un prompt et un quota plus grands que ce que l'ancienne demande pouvait ranger sont servis
  @implemented @bdd_w138_same_conversation_in_worker
  Scénario: Tenir la même conversation dans le worker
    Étant donné un fichier hybride et une conversation de plusieurs tours, réflexion comprise
    Quand la ligne de commande et le worker l'écrivent
    Alors ils donnent les mêmes identifiants et s'arrêtent au même token

  # Quand la carte manque de mémoire ou se perd

  @implemented @bdd_w49_load_memory @navigateur
  Scénario: Échouer proprement quand la mémoire manque en route
    Étant donné un appareil simulé qui refuse la mémoire à chaque étape du chargement
    Quand je charge un modèle
    Alors le worker rend la raison avant d'annoncer « prêt »
    Et tous les tampons déjà créés sont détruits
    Et un nouveau chargement avec un contexte plus petit peut réussir

  @implemented @bdd_w50_device_lost @navigateur
  Scénario: Perdre le GPU à chaque étape
    Étant donné la perte de l'appareil pendant le chargement, la lecture du prompt ou le décodage
    Quand le worker l'apprend
    Alors la demande finit une seule fois, avec la raison
    Et les tokens déjà remis sont un préfixe de la bonne sortie et rien ne suit
    Et une fermeture voulue du moteur n'est pas annoncée comme une perte
  # Le même arrêt, sur le processeur et sur la carte

  @implemented @bdd_w65_cpu_gpu_placement @navigateur
  Scénario: Passer du tout CPU au tout GPU
    Étant donné un petit modèle et la même règle d'activation
    Quand le même worker génère en « tout CPU » puis en « tout GPU »
    Alors les tokens, le texte et la raison de l'arrêt sont les mêmes

  @implemented @bdd_w143_processor_kv_format
  Scénario: Donner le format du KV au processeur du module
    Étant donné un fichier que le processeur du module sert
    Quand je l'ouvre sans format du KV, puis en 16 bits
    Alors chaque ouverture est refusée par le nom du réglage
    Et le KV n'est gardé dans aucun autre format à la place
    Et le même fichier ouvert en 32 bits répond
