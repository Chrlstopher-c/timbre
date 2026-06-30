# Timbre — Contrat partagé (source de vérité inter-agents)

Ce fichier est la **frontière publique** entre le Rust (workspace) et le front (Tauri/React).
Tout changement de type ici doit être reflété des deux côtés. Ne pas dévier.

## Vue d'ensemble architecture

```
React UI ──(Tauri commands + events)──► src-tauri (client socket)
                                              │  newline-delimited JSON
                                              ▼
                                         timbred (daemon, owner unique du state PipeWire)
                                              │  pw-cli / pw-metadata / module-filter-chain
                                              ▼
                                         PipeWire graph
```

- **`timbre_core`** (crate lib `crates/core`) : logique pure, zéro I/O socket.
  Types partagés, parsing AutoEQ→biquads, génération de la conf filter-chain, wrappers PipeWire.
- **`timbred`** (bin `daemon`) : owner unique de l'état. Serveur Unix socket async (tokio).
  Socket : `$XDG_RUNTIME_DIR/timbre.sock` (fallback `/tmp/timbre.sock`).
- **`src-tauri`** : client tokio du socket. Expose des commands Tauri à la webview,
  relaie les `ProgressEvent` du daemon vers le front via l'event Tauri `timbre://progress`.

## Protocole socket (newline-delimited JSON)

Requête front→daemon :
```json
{ "id": "uuid", "op": "load_profile", "params": { ... } }
```
Réponses daemon→front (plusieurs lignes possibles par requête) :
- 0..N `ProgressEvent` (champ `kind` = "progress")
- 1 réponse finale `{ "id": "uuid", "kind": "result", "ok": true, "data": { ... } }`
  ou `{ "id": "uuid", "kind": "result", "ok": false, "error": "..." }`

## Types partagés (Rust serde ↔ TS) — camelCase sur le wire

### ProgressEvent
```rust
// serde(tag = "type"), renommé camelCase sur le wire
enum ProgressEvent {
  Started { op: String },
  Step    { op: String, step: String, percent: u8 },
  Done    { op: String },
  Error   { op: String, message: String },
}
```
TS :
```ts
type ProgressEvent =
  | { type: "started"; op: string }
  | { type: "step"; op: string; step: string; percent: number }
  | { type: "done"; op: string }
  | { type: "error"; op: string; message: string };
```

### FeatureKey (clés de toggle, identiques des deux côtés)
`"eq" | "autoeq" | "hrtf" | "compressor" | "limiter" | "micRnnoise" | "micNoiseGate"`

### Profile
```ts
interface EqBand { freq: number; gain: number; q: number; type: "peak" | "lowshelf" | "highshelf"; }
interface CompressorSettings { threshold: number; ratio: number; attack: number; release: number; }
interface Profile {
  name: string;
  headphone: string | null;
  playback: {
    eqBands: EqBand[];
    hrtfEnabled: boolean;
    hrtfFile: string | null;
    compressor: CompressorSettings;
    limiterEnabled: boolean;
    masterGain: number;       // dB
  };
  mic: {
    rnnoise: boolean;
    noiseGateThreshold: number; // dB
    eqBands: EqBand[];
  };
  toggles: Record<FeatureKey, boolean>;
}
```

### Commands Tauri (côté front via `invoke`)
| Command | Params | Retour |
|---|---|---|
| `daemon_connect` | — | `{ connected: bool }` |
| `daemon_status` | — | `{ connected, activeProfile, device }` |
| `list_devices` | — | `AudioDevice[]` |
| `set_toggle` | `{ feature: FeatureKey, enabled: bool }` | `void` (progress async possible) |
| `set_master_gain` | `{ gain: number }` | `void` |
| `set_eq_band` | `{ target: "playback"\|"mic", index, band }` | `void` |
| `set_compressor` | `{ settings }` | `void` |
| `search_autoeq` | `{ query: string }` | `AutoEqHeadphone[]` |
| `apply_autoeq` | `{ headphone: string }` | progress async → `void` |
| `list_profiles` | — | `string[]` |
| `load_profile` | `{ name }` | progress async → `Profile` |
| `save_profile` | `{ profile }` | `void` |

Event Tauri reçu par le front : `timbre://progress` → payload `ProgressEvent`.

### AudioDevice / AutoEqHeadphone
```ts
interface AudioDevice { id: string; name: string; description: string; isDefault: boolean; }
interface AutoEqHeadphone { name: string; source: string; path: string; } // path = chemin repo AutoEq
```

## Contraintes de réalisation (les deux agents)

- Normes Echo Agency : fichiers ≤ 500 lignes, fonctions ≤ 35 lignes, zéro `any`/`unwrap()` non justifié.
- Rust : `Result` + log `tracing` sur tout I/O (socket, fs, process pw-cli). Pas de `.unwrap()` en chemin runtime.
- TS : types de retour explicites, logique métier hors composants (hooks/services), dark theme.
- **PipeWire est ACTIF sur la machine** (1.6.6, wireplumber, `pw-cli`/`pw-metadata`/`pw-dump`/`wpctl`/`pactl`).
  L'apply réel est donc validable. MAIS :
  - **EasyEffects tourne déjà** et de l'audio est en lecture. Cohabitation obligatoire :
    sink virtuel nommé **`Timbre Sink`** (jamais "Easy Effects Sink"), node name `timbre_sink`.
  - **Interdit de forcer le default sink** ou de couper l'audio existant. Le filter-chain se charge
    comme node additionnel ; le routing vers lui est explicite et réversible (unload propre au stop).
  - Le code shell vers `pw-cli`/`pw-metadata`/`pactl` doit tolérer une erreur runtime
    (log warn + `Result::Err`, jamais de panic).

## Implémentation DSP retenue (validable maintenant)

- **EQ + correction AutoEQ** : nodes **builtin** `bq_peaking`/`bq_lowshelf`/`bq_highshelf` du
  `module-filter-chain` (zéro dépendance, zero-copy). Les biquads AutoEQ deviennent ces nodes.
- **HRTF** : node builtin **`convolver`** chargé avec un HRIR `.wav` (SADIE II). Validable maintenant.
- **Compresseur / Limiter / RNNoise / Noise gate** : via plugins **LV2/LADSPA** (`zam-plugins`,
  `ladspa-rnnoise`, `mda-lv2`). Câblés proprement, **dégradés sans panic** si le plugin est absent
  (log warn, feature reportée désactivable). Ne pas bloquer le build dessus.
- **Bypass d'une feature** = régénérer/recharger la portion de chaîne concernée OU mettre ses
  control ports à neutre (EQ plat, convolver bypass) via `pw-cli set-param`/`pw-metadata`, sans
  recharger tout le graph.
