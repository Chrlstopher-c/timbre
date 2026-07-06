# Timbre — TODO

## Fait & validé à l'oreille (session 2026-07-06)
- [x] **Build cassé** : `.cargo/config.toml` désactive le linker lld self-contained (incompatible
      gcc-libs 16.1.1 git/dev de cette machine) — sans ça `cargo tauri dev` ne compile plus.
- [x] **Chaîne audio réelle validée à l'oreille** : apps → EasyEffects (`outputDevice=timbre_sink`
      dans son UI) → `timbre_sink` → device matériel réel (ALC892). Device Timbre ≠ `easyeffects_sink`.
- [x] **Toggle EQ/compresseur/limiter sans coupure** : toujours dans la topologie, neutralisés par
      control (Gain=0 / ratio 1:1 / `enabled=0`) au lieu d'un rebuild qui démontait le sink et
      mettait Spotify en pause.
- [x] **Race control-à-chaud vs rebuild concurrent** corrigée (`Action::Controls` attend le verrou
      `shared.loaded`) — les édits de bandes EQ / réglages compresseur étaient parfois perdus
      silencieusement jusqu'au prochain rebuild complet.
- [x] **Édition EQ existante = control à chaud**, ajout/suppression de bande = rebuild (topologie
      changée, inévitable) — distingués côté UI/daemon (`index >= 0` vs `index = -1`).
- [x] **EQGraph** : double-clic pour créer/supprimer une bande (aucun moyen n'existait avant).
- [x] **Molette Q ne fuit plus vers le scroll de la page** (listener natif non-passif, WebKitGTK
      ignore `preventDefault()` sur les handlers React `onWheel` synthétiques).
- [x] **AutoEQ** : confirmation avant d'écraser des bandes EQ custom existantes.
- [x] **Persistance profil + device** : `~/.config/timbre/app_state.json`, restauré au boot du daemon.

## Fait & validé runtime (P0→P4, session 2026-06-30)
- [x] **Empilage multi-LV2** : EQ + comp + limiter simultanés. Cause racine = symbols LV2 (pas Names)
      + alimentation du port audio sidechain zam. Plus de « Could not load module ».
- [x] **Source micro réelle** : `timbre_mic_source` (RNNoise + ZamGate), `Action::RebuildMic`.
- [x] **Fix `#` SPA-JSON** : URI werman échappée `#` → `#` dans `load_filter_chain`.
- [x] **HRTF binaural** : convolver 2×2 + HRIR KEMAR réel, op `set_hrtf_file` bout en bout.
- [x] **Robustesse** : socket retiré au SIGTERM, `stop.sh` rattrape les orphelins SIGKILL.
- [x] **`get_profile`** : daemon source de vérité au bootstrap (fin de la désync UI).
- [x] EQ builtin, routing device (`pw-link` explicite), master gain, fallback chaîne.

## En cours / à valider par Chris
- [ ] Confirmer que le toggle EQ/compresseur/limiter ne coupe plus le son sur plusieurs allers-retours.
- [ ] Confirmer persistance : sauvegarder un profil + sélectionner un device, relancer l'app, vérifier
      que les deux reviennent automatiquement sans reconfiguration manuelle.
- [ ] Écoute : HRTF (toggle encore avec coupure, cf STATE.md), débruitage micro RNNoise.

## Différé — décision d'infra à prendre
- [ ] **VU-mètre réel** (peak meter live) : nécessite un canal de streaming continu daemon→UI.
      Aujourd'hui mock. Choix : push périodique via le socket vs nouvelle voie événementielle.
- [ ] **Bypass propre HRTF** (toggle sans coupure) : dry/wet ou control dédié sur le convolver,
      même patron que EQ/comp/limiter mais plus complexe (swap de node, pas un simple control).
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
