# Bibliographie technique et code examiné

Sélection du 23 décembre 2026. La sélection des articles repose sur une
publication en conférence, des expériences identifiables et un code public.
Les dépôts d'implémentation et la fiche des poids servent à fixer les formats
et les hypothèses. Les chiffres des auteurs restent attachés à leur matériel.

## Projections à très faible précision

- **Wei et al., T-MAC, EuroSys 2025, p. 278–292.**
  [Actes, DOI 10.1145/3689031.3696099](https://doi.org/10.1145/3689031.3696099) ·
  [programme officiel](https://2025.eurosys.org/accepted-papers.html) ·
  [construction des tables](https://github.com/microsoft/T-MAC/blob/b7dd3dc51e69f7ebf25d6c1176f8824b2266eced/python/t_mac/intrins/lut_ctor.cc#L39-L81) ·
  [recherche en registre ARM](https://github.com/microsoft/T-MAC/blob/b7dd3dc51e69f7ebf25d6c1176f8824b2266eced/python/t_mac/intrins/tbl.cc#L344-L356).
  Les auteurs rapportent environ 11 tokens/s sur Raspberry Pi 5 pour
  BitNet-b1.58-3B. Leur code exploite notamment des tables quantifiées et
  des poids réordonnés. Notre expérience garde l'ordre GGUF et les sommes F32.
- **Wang et al., Bitnet.cpp, ACL 2025.**
  [Publication et PDF, tableau 7](https://aclanthology.org/2025.acl-long.457/) ·
  [code LUT](https://github.com/microsoft/BitNet/blob/0b341e582afbf9e1011f24744b554c96a3477eb5/src/ggml-bitnet-lut.cpp#L96-L135).
  Les écarts de débit entre TL, I2_S et leurs références varient avec la taille
  et le processeur. Ces formats ternaires seront pertinents pour TG-013.
  Le format binaire Q1_0 de l'expérience exige un traitement distinct.

## Attention et mémoire

- **Dao et al., FlashAttention, NeurIPS 2022.**
  [Article, algorithme 1](https://proceedings.neurips.cc/paper_files/paper/2022/hash/67d57c32e20fd0a7a302cb81d36e40d5-Abstract.html) ·
  [réduction et renormalisation](https://github.com/Dao-AILab/flash-attention/blob/928cdea0aaa96ea99a366109cc64d4207a69b84d/csrc/flash_attn/src/softmax.h).
  Le gain rapporté de 15 % sur BERT-large concerne l'entraînement GPU.
  Nous testons la récurrence du softmax à mémoire bornée et ses erreurs numériques.
- **Liu et al., KIVI, ICML 2024.**
  [Actes PMLR 235, tableau 1](https://proceedings.mlr.press/v235/liu24bz.html) ·
  [groupes et suffixe incomplet](https://github.com/jy-yuan/KIVI/blob/876b4d2d08e3b1d5f70d0969c299d8c7c42ddfb6/models/llama_kivi.py#L106-L175).
  À deux bits sur Llama-2-13B, leur score CoQA passe de 52,93 à 63,53
  quand les clés sont groupées par canal avec les valeurs par token.
  Notre test synthétique reprend les axes de groupement avec un suffixe FP16
  simplifié. Il ne reproduit ni leurs noyaux CUDA ni leur protocole complet.
- **Xiao et al., StreamingLLM, ICLR 2024**, [tableau 1](https://openreview.net/pdf?id=NG7sS51zVF) ·
  [gestion du préfixe](https://github.com/mit-han-lab/streaming-llm/blob/2e5042606d69933d88fbf909bd77907456b9b4dd/streaming_llm/kv_cache.py).
  **Hooper et al., KVQuant, NeurIPS 2024**, [section 3.5 et tableau 18](https://proceedings.neurips.cc/paper_files/paper/2024/hash/028fcbcf85435d39a40c4d61b42c99a4-Abstract-Conference.html) ·
  [first_few_fp16](https://github.com/SqueezeAILab/KVQuant/blob/57a238357f0ffe50084670fcd5781c9848f80ea2/quant/kvquant/simquant_module_quantizer.py).
  StreamingLLM étudie l'importance des positions initiales lors d'évictions.
  KVQuant teste la conservation du premier token en FP16. Nous testons
  0, 1 et 8 positions protégées sans éviction, pour ce modèle précisément.
- **Quantize What Counts, Findings of ACL 2026.**
  [Publication](https://aclanthology.org/2026.findings-acl.1314/) ·
  [allocation sous contrainte](https://github.com/mohsenhariri/spectral-kv/blob/e9ed423873eb48802f3486984082773cc970a2a8/kvq/bit_pattern.py).
  Les auteurs évaluent un budget supérieur pour K. Nous confrontons K8/V4
  à K8/V8 et K4/V4, avec et sans préfixe selon le cas.
- **Peng et al., YaRN, ICLR 2024.**
  [Article](https://openreview.net/pdf?id=wHBfxhZu1u).
  La sonde reprend le réglage de position du modèle pour les deux longueurs testées.

## Formats et implémentations de comparaison

- [Fiche Bonsai](https://huggingface.co/prism-ml/Bonsai-1.7B-gguf) ·
  [fichier et empreinte](https://huggingface.co/prism-ml/Bonsai-1.7B-gguf/blob/main/Bonsai-1.7B-Q1_0.gguf) ·
  [configuration de la version décompactée](https://huggingface.co/prism-ml/Bonsai-1.7B-unpacked/blob/main/config.json).
  La fiche indique 151 936 entrées. La configuration et le tenseur commun
  entrée/sortie du manifeste en donnent 151 669. Le calcul suit ce dernier.
  Révision GGUF `210a9e99f79cb184909d49595906526eb2b3dd9a`, SHA-256
  `3d7c6c90dd98717a203adb22d5eacd2581850e40aa5327e144b97766cae5f7e3`.
- **BitGPU**, révision `fb2d6c0`.
  [Manifeste](https://github.com/stfurkan/bitgpu/blob/fb2d6c00a9a6800a1d92722b87af03007c59ab10/models/bonsai-1.7b-gguf/manifest.json) ·
  [référence dense](https://github.com/stfurkan/bitgpu/blob/fb2d6c00a9a6800a1d92722b87af03007c59ab10/tools/reference.py#L99-L163) ·
  [poids et popcount](https://github.com/stfurkan/bitgpu/blob/fb2d6c00a9a6800a1d92722b87af03007c59ab10/shaders/matmul_pop.wgsl) ·
  [KV8 en WGSL](https://github.com/stfurkan/bitgpu/blob/fb2d6c00a9a6800a1d92722b87af03007c59ab10/shaders/attention_wg_kv8.wgsl#L1-L14).
  Le shader KV8 étudié garde une échelle F32 pour 32 valeurs. Les calculs de
  volume isolent le coût de passer cette échelle en FP16. Aucun duel WebGPU réalisé.
- **llama.cpp**, [produit Q1_0 × Q8_0 ARM](https://github.com/ggml-org/llama.cpp/blob/fea8bb72b5dce8f371f9278e7bb503263f060889/ggml/src/ggml-cpu/arch/arm/quants.c#L142-L222).
  Quatre blocs d'activations de 32 éléments par bloc Q1_0 et produit scalaire
  vectoriel. C'est un comparateur à chronométrer pour le futur chemin A8.
  Notre sonde A8 emploie des échelles F32, avec une arithmétique distincte.
