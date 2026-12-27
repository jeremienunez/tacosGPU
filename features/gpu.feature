# language: fr
Fonctionnalité: Projection de lignes Q1_0 sur un appareil WebGPU limité

  @implemented @bdd_w07_row_tiles
  Scénario: Borner les transferts sans découper de bloc ni de ligne
    Étant donné les dimensions Q1_0, le budget et les limites des buffers et du dispatch
    Quand je calcule le plus grand lot de lignes admissible
    Alors chaque transfert est aligné sur quatre octets, même pour un bloc de 18 octets
    Et le plan inclut l'entrée, les poids, la sortie et la copie de lecture
    Et un lot minimal trop grand ou une dimension invalide est refusé

  @implemented @bdd_w08_resident_bonsai
  Scénario: Admettre une seule copie des projections de Bonsai
    Étant donné les 197 matrices Q1_0 du modèle vérifié et trois buffers de travail
    Quand je prépare la génération avec le budget et les limites de l'appareil
    Alors le plan de 243099464 octets accepte la limite exacte et refuse un octet de moins
    Et il découpe la tête de sortie en lots compatibles avec les limites de stockage et de dispatch
    Et il refuse un appareil qui ne peut pas projeter une matrice de bloc entière
