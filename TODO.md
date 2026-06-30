# Timbre — TODO

## À éprouver sur la machine (intégration runtime)
- [ ] Apply de bout en bout : UI → `apply_autoeq` sur un vrai casque → vérifier le node + l'écoute.
- [ ] `set_control` à chaud : confirmer la syntaxe `pw-cli set-param … Props` sur le node Timbre,
      ajuster si le param ne porte pas le nom attendu (`eq_band_N:Gain`).
- [ ] Confirmer les URIs + noms de ports LV2 réellement installés (zam-plugins, ladspa-rnnoise,
      mda gate) ; corriger les défauts dans `Lv2Uris` / `.env` si écart.
- [ ] Lancer l'app Tauri native (`./start.sh`) et valider le pont webview ↔ daemon en vrai.
- [ ] Vérifier l'unload propre des modules au `./stop.sh` (le socket n'était pas supprimé au SIGINT
      lors du test — non bloquant, mais à fiabiliser dans le shutdown handler).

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
