# Timbre — État

_MAJ : 2026-06-30 — build autonome initial._

## Quoi

Enhancer audio PipeWire pour Arch Linux, remplacement open-source de Razer THX.
EQ AutoEQ par casque, HRTF binaural, traitement micro (RNNoise + gate), profils par use-case.
Stack : Tauri v2 (React/TS/Tailwind + Rust) + daemon `timbred` (tokio) + PipeWire module-filter-chain.

## Où on en est

MVP scaffoldé et **validé statiquement + runtime de base**. Tout compile, l'UI rend, le daemon
parle réellement à PipeWire.

### Validé (réellement testé cette session)
- `cargo check --workspace` : 0 erreur / 0 warning. `cargo test -p timbre_core` : **15 passed**.
- `bun run build` (ui) : 0 erreur, `dist/` généré (288 kB JS gz 94 kB).
- **Front rendu** via Vite + Playwright : screenshot `logs/screenshots/01-main.png`, **0 erreur console/page**.
  Mock de dev actif → UI complète sans daemon (badge « mode démo »).
- **Daemon runtime** : `timbred` écoute le socket `$XDG_RUNTIME_DIR/timbre.sock`. Ops `status`,
  `list_devices`, `list_profiles` testées via client Python → réponses JSON correctes.
  `list_devices` renvoie les **vrais devices PipeWire** de la machine.
- **Filter-chain PipeWire réel** : `module-filter-chain` builtin `bq_peaking` chargé → node
  `timbre_test_sink` stéréo 48 kHz visible dans `pw-dump`, **sans voler le default sink**,
  cohabitation EasyEffects OK. Mécanisme du cœur DSP prouvé.

### Câblé mais NON éprouvé au runtime (à valider sur ta machine)
- **Apply EQ/HRTF/compresseur via le daemon de bout en bout** (UI → command → socket → pw-cli).
  Le mécanisme filter-chain est prouvé isolément ; le pont complet depuis l'UI reste à exercer.
- **`set_control` à chaud** (modif d'une bande EQ sans reload) : syntaxe `pw-cli set-param … Props`
  à confirmer sur le vrai node.
- **Plugins LV2** (zam-plugins / ladspa-rnnoise / mda gate) : URIs + noms de ports = valeurs par
  défaut. Dégradés sans panic si absent, mais à confirmer selon ce qui est installé.
- **Matrice HRTF** : mapping canal HRIR→IR (LL/LR/RL/RR) = convention à ajuster au set SADIE II réel.
- **Chaîne micro** : core prêt (`build_mic_chain`), mais le daemon ne crée pas encore de source
  micro virtuelle — les toggles micro déclenchent un rebuild playback uniquement.
- **App Tauri packagée** : compile, jamais lancée en fenêtre native ici (pas de webview dans l'env).

## Décisions structurantes
- **Builtin d'abord** : EQ + HRTF via nodes builtin PipeWire (`bq_*`, `convolver`), zéro dépendance,
  zero-copy. LV2 réservé au compresseur/limiter/RNNoise et toujours dégradable.
- **Daemon = owner unique de l'état**. UI et src-tauri ne mutent jamais PipeWire directement.
- **Cohabitation stricte** : sink nommé `Timbre Sink`, jamais de vol du default sink, unload au stop.
- Noms d'op socket (`status`, `set_toggle`…) ≠ noms de commands Tauri (`daemon_status`…) : src-tauri
  fait la traduction. Vérifié concordant.

## Prochaines étapes — voir TODO.md
Brancher l'apply de bout en bout sur un vrai casque, fournir des HRIR SADIE II, confirmer les
URIs LV2 installées, ajouter la source micro virtuelle.
