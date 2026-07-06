# Timbre — Arborescence

Une ligne par fichier. Exclus : `target/`, `node_modules/`, `dist/`, `.git/`, `src-tauri/gen/`.

```
timbre/
├── Cargo.toml                      Workspace cargo (core, daemon, src-tauri)
├── .cargo/config.toml              Désactive le linker lld self-contained (incompatible gcc-libs git/dev)
├── CONTRACT.md                     Contrat inter-modules (types wire, protocole socket, commands)
├── ARCHITECTURE.md                 Carte des domaines + définition de chaque dossier
├── ARBORESCENCE.md                 Ce fichier
├── STATE.md                        État courant cross-session
├── TODO.md                         Tâches + backlog
├── README.md                       Lancement, stack, ports
├── build-state.json                Métadonnées du build autonome
├── .echoforge.yml                  Descripteur EchoForge (type desktop, stack rust)
├── .env.example                    Variables d'env (overrides URIs LV2, etc.)
├── start.sh / stop.sh / restart.sh Scripts de cycle de vie (PID + reset logs)
│
├── crates/core/                    timbre_core — logique pure, zéro I/O socket
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs                  Interface publique du module
│       ├── types.rs                Types partagés serde (ProgressEvent, Profile, FeatureKey…)
│       ├── error.rs                Erreurs typées (thiserror)
│       ├── ipc.rs                  Enveloppes Request / DaemonMessage
│       ├── autoeq.rs               Parsing ParametricEQ.txt → biquads
│       ├── autoeq_index.rs         Fetch + cache + recherche fuzzy du catalogue AutoEQ
│       ├── pipewire.rs             Wrappers process pw-cli/pw-metadata/pw-dump/pactl
│       ├── profile.rs              Load/save profils JSON (user + built-in)
│       ├── state.rs                AppState + logique de bypass par feature
│       └── dsp/
│           ├── mod.rs              Façade DSP
│           ├── builtin.rs          Génération nodes builtin (bq_*, convolver, copy)
│           ├── eq.rs               EqBand → node biquad
│           ├── hrtf.rs             HRIR → matrice convolver stéréo 2×2
│           ├── lv2.rs              Nodes LV2 (compresseur/limiter/RNNoise) dégradés
│           └── playback.rs         Assemblage de la filter.graph complète
│
├── daemon/                         timbred — owner unique de l'état, serveur socket
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs                 Bootstrap, tracing, signaux
│       ├── server.rs              Listener Unix socket + accept loop async
│       ├── dispatch.rs            Routage des ops vers core + streaming ProgressEvent
│       ├── exec.rs                Exécution des ops longues (apply_autoeq, load_profile)
│       └── shared.rs              État partagé (Arc) entre connexions
│
├── src-tauri/                      App Tauri (Rust) — client du daemon
│   ├── Cargo.toml / build.rs / tauri.conf.json
│   ├── icons/                      Icônes app
│   └── src/
│       ├── main.rs                 Entrée Tauri, setup tray + state
│       ├── commands.rs             12 commands invocables depuis la webview
│       ├── ipc_client.rs           Client socket + ré-émission timbre://progress
│       └── tray.rs                 Tray icon (toggle / ouvrir / quit)
│
├── ui/                             Frontend React + TS + Tailwind (webview)
│   ├── package.json / vite.config.ts / tsconfig.json / tailwind.config.ts / postcss.config.js
│   ├── index.html
│   └── src/
│       ├── main.tsx / App.tsx / index.css / vite-env.d.ts
│       ├── theme/tokens.css        Design system — tokens CSS variables
│       ├── types/contract.ts       Miroir TS des types du CONTRACT
│       ├── components/
│       │   ├── EQGraph.tsx         Courbe EQ temps réel + bandes draggables (pièce maîtresse)
│       │   ├── FeatureToggle.tsx   Toggle + barre de progression inline
│       │   ├── AutoEqPanel.tsx · CompressorPanel.tsx · HRTFPanel.tsx
│       │   ├── MicPanel.tsx · MasterGain.tsx · DeviceSelector.tsx · ProfileSelector.tsx
│       │   └── ui/                 Primitives (Panel, Slider, Switch, StatusDot)
│       ├── hooks/
│       │   ├── usePipeWire.ts      Wrappers typés des commands Tauri
│       │   ├── useProgress.ts      Écoute timbre://progress, route par op
│       │   ├── useTimbre.ts        Orchestrateur d'état (optimiste + rollback)
│       │   └── useOutputLevel.ts   VU-mètre
│       ├── services/
│       │   ├── eq-response.ts      Math biquads (réponse en fréquence) hors composant
│       │   ├── eq-scales.ts        Échelles log fréquence/dB
│       │   ├── tauri-client.ts     Abstraction invoke/listen + bascule mock
│       │   ├── mock-client.ts      Mock de dev (UI complète sans daemon)
│       │   └── default-profile.ts
│       └── lib/logger.ts           Logger webview central
│
├── profiles/                       Profils JSON built-in (Default, Gaming Focus, Music)
├── hrtf/                           Fichiers HRIR .wav (4 canaux LL/LR/RL/RR)
│   ├── kemar_binaural.wav          HRIR MIT KEMAR ±30° extrait du SOFA libmysofa
│   └── README.md                   Provenance + mapping canaux + ajout d'un set
└── logs/                           Créé/reset par start.sh ; screenshots/ pour les captures
```
