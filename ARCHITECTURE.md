# Timbre — Architecture

Enhancer audio PipeWire pour Arch Linux. Remplacement open-source de Razer THX.
Correction EQ par casque (AutoEQ), spatialisation HRTF binaurale, traitement micro (RNNoise),
profils par use-case. Local-first, souverain.

## Carte des domaines

```
React UI (webview)
   │  invoke(command) + listen("timbre://progress")
   ▼
src-tauri/          ← app Tauri (Rust). Client du socket daemon. Tray icon.
   │  Unix socket, newline-delimited JSON
   ▼
daemon/  (timbred)  ← owner UNIQUE de l'état PipeWire. Serveur async tokio.
   │  appelle
   ▼
crates/core/ (timbre_core)  ← logique pure : types, AutoEQ→biquads, génération
   │                          conf filter-chain, wrappers PipeWire, profils, state.
   │  pw-cli / pw-metadata / pw-dump / pactl
   ▼
PipeWire graph   [Timbre Sink] → builtin bq_* (EQ) → convolver (HRTF)
                                → LV2 (compresseur/limiter) → sortie réelle
                 micro → LV2 RNNoise / noise gate → apps
```

## Définition non ambiguë de chaque dossier (contrat anti-pourrissement)

| Dossier | Responsabilité unique | Ne contient jamais |
|---|---|---|
| `crates/core/` | Logique métier pure, sans I/O de socket : types partagés, parsing AutoEQ, génération de la config filter-chain, wrappers process PipeWire, sérialisation profils, machine d'état. | Serveur socket, code Tauri, UI |
| `daemon/` | Le binaire `timbred` : owner unique de l'état runtime, serveur Unix socket, streaming des ProgressEvent, lifecycle des modules PipeWire. | Logique DSP/AutoEQ (déléguée à core), UI |
| `src-tauri/` | L'app Tauri : client du socket, commands exposées à la webview, relais des events, tray icon. | Logique métier (déléguée à core via le daemon) |
| `ui/` | Frontend React/TS/Tailwind : composants, hooks, design system, calcul de la courbe EQ pour l'affichage. | Appels système, logique PipeWire |
| `profiles/` | Profils JSON built-in livrés avec l'app. | Code |
| `hrtf/` | Fichiers HRIR `.wav` (sous-ensemble SADIE II) pour le convolver. | Code |
| `scripts/` | start/stop/restart (PID + reset logs). | — |

## Règles de frontière entre modules

- L'UI ne parle JAMAIS à PipeWire directement : tout passe par les commands Tauri → daemon.
- `src-tauri` et `daemon` ne réimplémentent pas la logique de `core` : ils l'orchestrent.
- Le daemon est le **seul** à muter l'état PipeWire (source de vérité unique).
- Les types sur le wire (socket + events Tauri) sont définis dans `CONTRACT.md` et reflétés à l'identique
  côté Rust (serde) et TS. Tout changement de type traverse le contrat d'abord.

## Cohabitation système (non négociable)

PipeWire et EasyEffects tournent déjà sur la machine. Timbre s'insère comme node additionnel
(`Timbre Sink` / `timbre_sink`), **ne vole jamais le default sink**, et décharge proprement ses
modules au stop. Aucune coupure du signal audio existant.
