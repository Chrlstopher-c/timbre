# Timbre — État

_MAJ : 2026-06-30 — chaînes DSP réelles validées runtime (P0→P4)._

## Quoi

Enhancer audio PipeWire pour Arch Linux, remplacement open-source de Razer THX.
EQ AutoEQ par casque, HRTF binaural, traitement micro (RNNoise + gate), profils par use-case.
Stack : Tauri v2 (React/TS/Tailwind + Rust) + daemon `timbred` (tokio) + PipeWire module-filter-chain.

## Où on en est

MVP **fonctionnel, validé au runtime sur la vraie machine** (PipeWire 1.6.6 + EasyEffects en parallèle).
Toutes les chaînes DSP se chargent réellement, sink/source vivants, cohabitation EE respectée.

### Validé runtime cette session
- **Empilage multi-LV2 (P0)** : EQ builtin + compresseur (ZamComp) + limiteur (lsp) **simultanés**
  dans un seul filter-chain, sink vivant, zéro fallback. Cause racine corrigée : PipeWire référence
  ports ET contrôles LV2 par leur **symbol** (`lv2_audio_in_1`, `thr`…), pas leur Name ; le port
  audio **sidechain** de ZamComp/ZamGate doit être alimenté.
- **Source micro réelle (P1)** : `timbre_mic_source` exposée avec RNNoise + ZamGate, sélectionnable
  comme micro système. Fix : échappement `#` → `#` pour l'URI werman (cassait le parser SPA-JSON).
- **HRTF binaural (P2)** : convolver 2×2 chargé avec HRIR réel `hrtf/kemar_binaural.wav` (extrait du
  SOFA MIT KEMAR, ±30°). Op `set_hrtf_file` de bout en bout, résolution de chemin relatif côté daemon.
- **Robustesse (P3)** : SIGTERM → `unload_all` + socket retiré (0 résiduel) ; `stop.sh` rattrape les
  orphelins `pw-cli` d'un SIGKILL. Crate Tauri compile, UI bundle OK.
- **Daemon source de vérité (P4)** : op `get_profile` ; le bootstrap UI adopte le profil du daemon
  au lieu d'inventer des bandes par défaut (fin de la désync chaîne/affichage).
- `cargo test -p timbre_core` : **19 passed**. EQ, routing device, master gain validés runtime.

### Différé (décision explicite, non bloquant)
- **VU-mètre réel** : encore un mock UI. Un peak meter live exige un canal de streaming continu
  daemon→UI (le protocole socket ne pousse qu'en réponse à une requête). Feature d'infra à part.
- **Persistance du device** : profils save/load OK ; le device sélectionné n'est pas persisté
  (nécessite un settings-store ou un champ device au contrat profil — décision à prendre).
- **Lancement natif `./start.sh`** : prêt, jamais lancé ici (rendu visuel = validation de Chris).
- **Lien micro→matériel brut** : la source capte depuis `easyeffects_source` (défaut système) via
  autoconnect, pas le matériel brut. Lien explicite + sélecteur device micro = symétrique du playback.

## Décisions structurantes
- **Builtin d'abord** : EQ + HRTF via nodes builtin PipeWire (`bq_*`, `convolver`), zéro dépendance.
  LV2 réservé au compresseur/limiter/RNNoise/gate, toujours dégradable (fallback EQ→passthrough).
- **Ports/contrôles LV2 = symbols** (jamais les Names) ; sidechain zam alimenté dans `link_chain`.
- **Daemon = owner unique de l'état**. UI et src-tauri ne mutent jamais PipeWire directement.
- **Cohabitation stricte** : sink `Timbre Sink`/`timbre_sink`, jamais de vol du default sink, unload au stop.
- Routing explicite via `pw-link` (ignore l'autoconnect wireplumber, contourne l'interposition EE).
- Noms d'op socket ≠ noms de commands Tauri : src-tauri traduit (concordance vérifiée).

## Prochaines étapes — voir TODO.md
Lancer `./start.sh` et valider le rendu natif ; décider VU streaming vs persistance device ;
lien micro matériel brut si le double-traitement EE gêne.
