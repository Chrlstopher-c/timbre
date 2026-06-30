# Timbre — TODO

## Limitation connue majeure — chaînage multi-LV2
- [ ] **Chaîner ≥2 effets LV2 dans un seul filter-chain échoue** : les plugins zam/lsp ont un port
      Sidechain qui, en milieu de chaîne, reste un input interne non connecté → PipeWire refuse tout
      le graphe (« Could not load module »). Vérifié : 1 effet LV2 OK, 2 cassent (même en stéréo X2).
      Un effet LV2 seul fonctionne ; le combo retombe en EQ-seul via le fallback (audio préservé).
      **Vraie correction** : un module filter-chain séparé par effet (sidechain auto-exposé/ignoré),
      chaînés via `pw-link`. Réécriture de l'architecture de chaîne — à faire proprement.

## Fait cette session (validé runtime)
- [x] EQ builtin fonctionnel (bq_peaking dans le graph, gains appliqués) — op `set_eq_bands` (jeu complet).
- [x] Routing device : `set_device` lie la sortie au matériel choisi (pw-link explicite).
- [x] URIs + ports LV2 corrigés (ZamComp/ZamGate « Audio Input 1 », rnnoise « Audio In 1 », lsp limiter_mono).
- [x] Toggle = seule source de vérité (suppression du double-gate limiter_enabled/hrtf_enabled/mic.rnnoise).
- [x] Fallback chaîne : si le combo demandé échoue → EQ-seul puis passthrough, le sink ne disparaît jamais.

## À éprouver / finir
- [ ] Lancer l'app Tauri native (`./start.sh`) et valider le pont webview ↔ daemon en vrai (UI complète).
- [ ] HRTF : fournir un sous-ensemble HRIR SADIE II dans `hrtf/` (dossier vide) + mapping canal.

## MVP — reste fonctionnel
- [ ] Source micro virtuelle dans le daemon (RNNoise + gate réellement insérés sur la capture).
- [ ] Fournir un sous-ensemble HRIR SADIE II dans `hrtf/` + ajuster le mapping canal de la matrice.
- [ ] Indicateur de niveau (VU) alimenté par de vraies valeurs PipeWire (peak meter), pas le mock.
- [ ] Persistance du device sélectionné dans le profil actif.

## Post-MVP (spec)
- [ ] Per-app routing (profil par application).
- [ ] Room correction (mesure micro → EQ de correction).
- [ ] Fine-tuning HRTF (sélection HRIR par morphologie).
- [ ] Export config vers EasyEffects (interop).
- [ ] Presets communautaires (sync repo).

## Dette / qualité
- [ ] `/lint` sur le workspace + ui une fois l'intégration runtime stabilisée.
- [ ] Tests d'intégration daemon (spawn timbred + client socket) en CI locale.
