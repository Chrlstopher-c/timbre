# Timbre — TODO

## Fait & validé runtime (P0→P4, session 2026-06-30)
- [x] **Empilage multi-LV2** : EQ + comp + limiter simultanés. Cause racine = symbols LV2 (pas Names)
      + alimentation du port audio sidechain zam. Plus de « Could not load module ».
- [x] **Source micro réelle** : `timbre_mic_source` (RNNoise + ZamGate), `Action::RebuildMic`.
- [x] **Fix `#` SPA-JSON** : URI werman échappée `#` → `#` dans `load_filter_chain`.
- [x] **HRTF binaural** : convolver 2×2 + HRIR KEMAR réel, op `set_hrtf_file` bout en bout.
- [x] **Robustesse** : socket retiré au SIGTERM, `stop.sh` rattrape les orphelins SIGKILL.
- [x] **`get_profile`** : daemon source de vérité au bootstrap (fin de la désync UI).
- [x] EQ builtin, routing device (`pw-link` explicite), master gain, fallback chaîne.

## À éprouver (sur ta machine, rendu = toi)
- [ ] Lancer `./start.sh` et valider le pont webview ↔ daemon en vrai + le rendu natif.
- [ ] Écoute : compresseur/limiteur, débruitage micro RNNoise, externalisation HRTF.

## Différé — décision d'infra à prendre
- [ ] **VU-mètre réel** (peak meter live) : nécessite un canal de streaming continu daemon→UI.
      Aujourd'hui mock. Choix : push périodique via le socket vs nouvelle voie événementielle.
- [ ] **Persistance du device** sélectionné : settings-store ou champ device au contrat profil.
- [ ] **Lien micro → matériel brut** + sélecteur device micro (éviter l'interposition EasyEffects),
      symétrique de `link_output_to_device`.

## Post-MVP (spec)
- [ ] Per-app routing (profil par application).
- [ ] Room correction (mesure micro → EQ de correction).
- [ ] Fine-tuning HRTF (sélection HRIR par morphologie), sets SADIE II additionnels.
- [ ] Export config vers EasyEffects (interop). Presets communautaires (sync repo).

## Dette / qualité
- [ ] Linter standards (`lint_standards.py`) cloué à `/home/trinity` (parents[1]) → ne peut pas
      cibler `/mnt/projects` ; vérif standards faite à la main (0 fichier >500 l, 0 `any`, unwrap = tests).
- [ ] Tests d'intégration daemon (spawn `timbred` + client socket) en CI locale.
