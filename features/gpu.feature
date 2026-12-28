# language: fr
Fonctionnalité: Projection de lignes Q1_0 sur un appareil WebGPU limité

  @implemented @bdd_w07_row_tiles
  Scénario: Borner les transferts sans découper de bloc ni de ligne
    Étant donné les dimensions Q1_0, le budget et les limites des buffers et du dispatch
    Quand je calcule le plus grand lot de lignes admissible
    Alors chaque transfert est aligné sur quatre octets, même pour un bloc de 18 octets
    Et le plan inclut l'entrée, les poids, la sortie et la copie de lecture
    Et un lot minimal trop grand ou une dimension invalide est refusé
