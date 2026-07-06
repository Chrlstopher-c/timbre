# Timbre — État

_MAJ : 2026-07-06 — routing EE→Timbre→casque validé à l'oreille, toggles EQ/comp/limiter live sans coupure, persistance profil+device._

## Quoi

Enhancer audio PipeWire pour Arch Linux, remplacement open-source de Razer THX.
EQ AutoEQ par casque, HRTF binaural, traitement micro (RNNoise + gate), profils par use-case.
Stack : Tauri v2 (React/TS/Tailwind + Rust) + daemon `timbred` (tokio) + PipeWire module-filter-chain.

## Où on en est

MVP **fonctionnel, validé au runtime ET à l'oreille sur la vraie machine** (PipeWire 1.6.6 +
EasyEffects en parallèle, chaîne réelle : apps → EasyEffects → Timbre Sink → casque ALC892).

### Validé runtime cette session (2026-07-06)
- **Build cassé résolu** : `rustc` 1.96 self-contained lld ne trouve pas `-lgcc_s` avec le
  `gcc-libs` 16.1.1 (build git/dev) installé sur la machine. Fix : `.cargo/config.toml` du projet
  force `-C link-self-contained=-linker` (retombe sur `cc`/linker système). Sans ce fichier,
  `cargo tauri dev` ne compile plus du tout sur cette machine.
- **Routing réel EasyEffects → Timbre → casque** : `Timbre Sink` est classé **Filter** par
  WirePlumber (pas `Audio/Sink` visible du sélecteur système simplifié) à cause de
  `node.link-group=filter-chain-*` — sélectionner "Timbre Sink" dans le panneau système custom de
  Chris (quickshell) fonctionne quand même (liste tout via le protocole Pulse). Chaîne confirmée
  dans `pw-link -l` : apps → `easyeffects_sink` (EasyEffects `outputDevice` réglé sur `timbre_sink`
  dans son UI) → `timbre_sink` → `timbre_sink.output` → `alsa_output...analog-stereo` (casque).
  Device de sortie Timbre doit pointer sur le device matériel réel (ALC892 ici), jamais sur
  `easyeffects_sink` (bug initial : fallback UI sur `devices[0]` au lieu du device par défaut réel).
- **Architecture EQ/compresseur/limiter refondue — plus de coupure au toggle** : ces trois étaient
  ajoutés/retirés de la topologie du filter-chain à l'activation/désactivation → unload+reload du
  sink → PipeWire fait disparaître `timbre_sink` un instant → Spotify (et consorts) détectent la
  perte du device de sortie et se **mettent en pause automatiquement**. Fix structurel : EQ (bandes
  existantes), compresseur (ZamComp) et limiter (lsp limiter_mono) sont désormais **toujours**
  présents dans la topologie ; le toggle ne fait plus qu'un control à chaud neutralisant l'effet
  (EQ off → `Gain=0` par bande ; compresseur off → `rat=1.0`, ZamComp n'a pas de port bypass propre ;
  limiter off → son port standard LSP `enabled=0`). Zéro rebuild sur toggle = zéro coupure.
  Ajout/suppression d'une bande EQ reste un rebuild (topologie change réellement, inévitable).
- **Race condition control à chaud vs rebuild concurrent** : un `Action::Controls` (édition de
  bande EQ, réglage compresseur) pouvait tomber dans la fenêtre où un rebuild venait de unload
  l'ancien sink et n'avait pas fini de recharger le nouveau → `pw-dump` ne trouvait plus le node
  `timbre_sink` → échec silencieux (juste un `warn!` en log, jamais remonté) → la modif n'était
  audible qu'après un rebuild complet suivant (ex. toggle EQ off/on). Fix : `Action::Controls`
  attend désormais le verrou `shared.loaded` (le même que `rebuild_playback`) avant d'agir.
- **Édition EQ playback en direct sans rebuild** : l'UI envoyait `set_eq_bands` (bulk → rebuild
  systématique) même pour l'édition d'une seule bande existante. Séparé en deux chemins : édition
  d'une bande existante → `set_eq_band` (control à chaud, `index >= 0`) ; ajout/suppression → bulk
  `set_eq_bands` (`index = -1`, rebuild nécessaire, topologie changée).
- **EQGraph.tsx — créer/supprimer des bandes** : le composant ne savait que dragger des bandes déjà
  existantes, aucun moyen d'en créer. Ajout : double-clic sur une zone vide → nouvelle bande au
  point cliqué ; double-clic sur un point existant → suppression.
- **Molette Q qui fuyait vers le scroll de la page** : React attache `onWheel` en mode passif par
  défaut (constaté sous WebKitGTK) → `preventDefault()` dans un handler JSX est silencieusement
  ignoré. Fix : listener natif `addEventListener("wheel", ..., {passive:false})` sur le SVG,
  adressage des bandes via `data-band-index` + `ev.target.closest(...)`.
- **AutoEQ écrasait les bandes EQ custom sans prévenir** : `apply_autoeq` remplace tout
  `eq_bands` — comportement correct pour une correction de casque, mais silencieux. Ajout d'une
  confirmation (`window.confirm`) côté UI si des bandes custom existent déjà avant d'appliquer.
- **Persistance complète (profil actif + device) manquante** : le daemon repartait toujours du
  profil `Default` en mémoire et d'aucun device au démarrage (`AppState::default()`), même après
  un `save_profile` — rien ne survivait à un redémarrage de `timbred`. Ajout `~/.config/timbre/app_state.json`
  (`profile::AppPersisted { last_profile, device }`), écrit après `set_device`/`load_profile`/
  `save_profile`, relu au boot du daemon (`restore_persisted_state` dans `main.rs`) avant le
  premier `rebuild_playback`/`rebuild_mic`.
- `cargo test -p timbre_core` : **19 passed** (tests réécrits pour la nouvelle architecture
  toujours-chargée : plus de test "chaîne vide = passthrough", compresseur/limiter ne sont plus
  `Option`/gate booléen de présence mais toujours construits + un flag `*_enabled`).

### Session précédente (2026-06-30) — chaînes DSP réelles P0→P4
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
- **Lien micro→matériel brut** : la source capte depuis `easyeffects_source` (défaut système) via
  autoconnect, pas le matériel brut. Lien explicite + sélecteur device micro = symétrique du playback.
- **HRTF toggle rebuild encore** : bypass propre d'un convolver (dry/wet ou control dédié) pas
  encore fait, contrairement à EQ/comp/limiter — swap de node, toggle HRTF coupe encore brièvement.
  Moins prioritaire : activé/désactivé bien plus rarement en session d'écoute que EQ/comp.

## Décisions structurantes
- **Builtin d'abord** : EQ + HRTF via nodes builtin PipeWire (`bq_*`, `convolver`), zéro dépendance.
  LV2 réservé au compresseur/limiter/RNNoise/gate, toujours dégradable (fallback EQ→passthrough).
- **Ports/contrôles LV2 = symbols** (jamais les Names) ; sidechain zam alimenté dans `link_chain`.
- **Daemon = owner unique de l'état**. UI et src-tauri ne mutent jamais PipeWire directement.
- **Cohabitation stricte** : sink `Timbre Sink`/`timbre_sink`, jamais de vol du default sink, unload au stop.
- Routing explicite via `pw-link` (ignore l'autoconnect wireplumber, contourne l'interposition EE).
- Noms d'op socket ≠ noms de commands Tauri : src-tauri traduit (concordance vérifiée).
- **Toggle ≠ rebuild pour EQ/compresseur/limiter** (2026-07-06) : ces nodes sont désormais toujours
  dans la topologie, neutralisés par control quand "off". Corollaire : `BuildOptions.compressor`
  n'est plus `Option<CompressorSettings>` (toujours construit), `limiter: bool` renommé
  `limiter_enabled` (ne gate plus la présence du node, juste sa valeur initiale). Toute nouvelle
  feature DSP togglable devrait suivre ce même patron plutôt que rebuild par défaut.
- **Routing audio réel** : Timbre n'est **jamais** le default sink système lui-même dans ce setup —
  c'est EasyEffects qui l'est, et EasyEffects route explicitement son `outputDevice` vers
  `timbre_sink` (réglage dans l'UI EasyEffects, pas automatisable depuis Timbre). Le device
  sélectionné dans Timbre doit être le device matériel réel, jamais un autre sink virtuel.

## Prochaines étapes — voir TODO.md
Lien micro→matériel brut si le double-traitement EE gêne ; bypass propre HRTF si le toggle
fréquent devient gênant ; VU-mètre réel (canal de streaming daemon→UI) si prioritaire.
