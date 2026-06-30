# Timbre

Enhancer audio PipeWire pour Arch Linux — remplacement open-source de Razer THX.

- **Correction EQ par casque** via les profils AutoEQ (import `ParametricEQ.txt` → biquads).
- **Spatialisation HRTF** binaurale (convolver + HRIR SADIE II).
- **Traitement micro** : RNNoise + noise gate.
- **Profils par use-case**, toggles temps réel sans coupure du signal, opérations async à progression.

Local-first, souverain : aucune dépendance cloud, tout tourne sur ta machine.

## Stack

| Couche | Techno |
|---|---|
| UI | React + TypeScript + Tailwind (webview Tauri v2), dark |
| App desktop | Tauri v2 (Rust) — tray icon, client du daemon |
| Daemon | `timbred` — Rust async (tokio), owner de l'état PipeWire |
| Cœur | crate `timbre_core` — AutoEQ, DSP config, wrappers PipeWire |
| Audio | PipeWire `module-filter-chain` (builtin `bq_*` + `convolver`), LV2 pour compresseur/limiter/RNNoise |

## Dépendances système (Arch)

```
pipewire >= 0.3.60   wireplumber   lv2
zam-plugins          calf-plugins (optionnel)
rnnoise              # AUR : rnnoise-git / ladspa-rnnoise
```
Toolchain : `rustup` (cargo), `bun`.

## Lancer

```bash
./start.sh     # build le daemon, le démarre, lance l'UI (vite :1420) + l'app Tauri
./stop.sh      # arrête tout + décharge les modules filter-chain
./restart.sh
```

Front seul (UI sans daemon, mock de dev) : `cd ui && bun run dev` → http://localhost:1420

## Ports

- `1420` : Vite dev server (webview Tauri)
- Socket daemon : `$XDG_RUNTIME_DIR/timbre.sock`

## Statut

MVP en construction. Voir `STATE.md` (état courant) et `TODO.md` (reste à faire).
Contrat inter-modules : `CONTRACT.md`. Architecture : `ARCHITECTURE.md`.
