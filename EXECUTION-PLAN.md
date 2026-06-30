# Timbre — Plan d'exécution (continuation post-compactage)

> ✅ **P0→P4 TERMINÉES & validées runtime le 2026-06-30.** Voir STATE.md/TODO.md pour l'état courant.
> Reste : lancement natif `./start.sh` (rendu = Chris), + différés documentés (VU streaming,
> persistance device, lien micro brut). Ce qui suit est conservé comme trace de la démarche.

> Source de vérité pour la suite. Exécuter dans l'ordre. Cocher au fur et à mesure.
> Contexte projet : `/mnt/projects/timbre`. Daemon `timbred`, app Tauri, core `timbre_core`.
> Lancer le daemon pour tester via le MCP log-watcher (`process_start name=timbred cwd=/mnt/projects/timbre command=./target/release/timbred`),
> JAMAIS via Bash en background (l'outil tue les process en fin d'appel → exit 144).
> Build daemon : `cargo build -p timbred --release`. Front : `cd ui && bun run build`.
> Socket : `$XDG_RUNTIME_DIR/timbre.sock`. Test socket via client python (voir exemples plus bas).

## Faits techniques durables (NE PAS re-découvrir)

- **PipeWire 1.6.6 actif**, wireplumber. Outils : pw-cli, pw-metadata, pw-dump, wpctl, pactl, pw-link, lv2info, lv2ls.
- **EasyEffects tourne en parallèle** (easyeffects_sink/source) → cohabitation, ne jamais voler le default sink.
- **Casque de Chris** : ALC892 = codec sur contrôleur AMD Family 17h. node.name = `alsa_output.pci-0000_09_00.3.analog-stereo`. node.nick = "ALC892 Analog".
- **Filter-chain : les nodes internes (bq_peaking, lv2) NE sont PAS des nodes PipeWire séparés** — ils vivent dans le filter-chain, exposés comme params de contrôle. Pour vérifier : lire les args du `pw-cli -m load-module` via `ps -eo args | grep '[p]w-cli -m load-module'`, parser le JSON `filter.graph.nodes`.
- **`pw-cli -m load-module` doit garder stdout/stderr = null** (sinon SIGPIPE → mort → module déchargé). L'unload = kill du child. Implémenté.
- **Lancer un process long en background via Bash = exit 144** (l'outil tue l'arbre). Utiliser log-watcher MCP.
- **pgrep -f matche sa propre ligne de commande du shell** → utiliser `ps -eo args | grep '[t]imbred'` (classe de caractères) pour éviter le faux positif.

### URIs + ports LV2 réels (installés)
| Effet | URI | Port in | Port out | Sidechain | Contrôles (par Name) |
|---|---|---|---|---|---|
| Compresseur | `urn:zamaudio:ZamComp` | `Audio Input 1` | `Audio Output 1` | `Sidechain Input` (symbol `lv2_sidechain_in`) | Threshold, Ratio, Attack, Release |
| Gate | `urn:zamaudio:ZamGate` | `Audio Input 1` | `Audio Output 1` | `Sidechain Input` | Threshold |
| Limiteur | `http://lsp-plug.in/plugins/lv2/limiter_mono` | `Input` | `Output` | oui (sidechain) | (defaults) |
| RNNoise | `https://github.com/werman/noise-suppression-for-voice#mono` | `Audio In 1` | `Audio Out 1` | non | (defaults) |

### ✅ RÉSOLU (P0+P1) — deux causes racines découvertes
1. **PipeWire `filter.graph` référence ports ET contrôles LV2 par leur SYMBOL, pas leur Name.**
   `lv2_audio_in_1`/`lv2_audio_out_1`/`lv2_sidechain_in`, contrôles `thr`/`rat`/`att`/`rel`. « Audio Input 1 » / « Threshold » → rejet silencieux (« Could not load module », visible seulement avec `PIPEWIRE_DEBUG=2`). C'était la vraie cause depuis le début (le « 1 LV2 OK » était une inférence fausse — il tombait en fallback).
2. **Sidechain audio des plugins zam (ZamComp/ZamGate)** = port `lv2_sidechain_in` à alimenter (lien depuis la sortie du node précédent), sinon input interne non connecté → rejet. `ChainNode.sidechain_port` + alim dans `link_chain` ; préfixe `copy` `sc_src` si un node à sidechain est en tête.
3. **`#` dans une URI LV2 (werman `...voice#mono`) casse le parser SPA-JSON de pw-cli** (traité comme commentaire, même entre guillemets). Échappé en `#` dans `load_filter_chain`.

Le limiter lsp `limiter_mono` n'a PAS de sidechain audio (2 ports audio only). Validé runtime : EQ+comp+limiter empilés (sink vivant, zéro fallback) ET source micro rnnoise+gate, les deux chaînes coexistent.

### Raffinement micro noté (non bloquant)
La source micro capte depuis `easyeffects_source` (défaut système) via autoconnect, pas le matériel brut — même interposition EE qu'au playback. Lien explicite vers le micro ALC892 + sélecteur de device micro = à câbler si double-traitement EE gênant (symétrique de `link_output_to_device`).

---

## P0 — Empilage multi-LV2 (compresseur + limiteur + RNNoise simultanés)

**Tenter B d'abord (petit), sinon A (gros).**

### Approche B (à tester en premier, ~30 min) — connecter les sidechains
Hypothèse : si le port Sidechain de chaque node LV2 est alimenté (lien depuis la même source que son entrée principale), le graphe se charge.
- [ ] Dans `crates/core/src/dsp/lv2.rs` : ajouter un champ optionnel `sidechain_port: Option<&str>` aux nodes (ZamComp/ZamGate = `"Sidechain Input"`; lsp limiter = vérifier via `lv2info` le nom exact du sidechain).
- [ ] Dans `crates/core/src/dsp/mod.rs` `link_chain` (ou un nouveau builder) : pour chaque node ayant un sidechain, ajouter un lien `{output: <source out>, input: "<node>:<sidechain_port>"}` où `<source out>` = la sortie du node précédent (ou l'entrée du graphe pour le 1er).
- [ ] Rebuild + test manuel : config comp+limiter avec sidechains liés, via `pw-cli -m load-module ... 2>&1`. Si le sink apparaît → B fonctionne, généraliser et c'est réglé.
- [ ] Test runtime via daemon : activer comp+limiter+(eq) → vérifier les 2 nodes LV2 dans le graph ET le sink présent (plus de fallback EQ).

### Approche A (si B échoue, ~2-3 h) — un module filter-chain par effet, chaînés via pw-link
- [ ] Repenser `exec.rs` : la chaîne devient une LISTE ordonnée de modules :
  1. Module sink builtin : `Timbre Sink` (Audio/Sink) + EQ builtin + convolver HRTF. Sortie `timbre_sink.output`.
  2. 0..N modules mono-LV2, chacun un seul plugin (capture node + playback node, PAS Audio/Sink — des nodes intermédiaires `node.passive`).
  3. Lien final → hardware (device choisi).
- [ ] `pipewire.rs` : généraliser `link_output_to_device` en `link_nodes(out_node, in_node)` (ports FL/FR ou mono selon le node) ; ajouter `unload` de tous les modules.
- [ ] `shared.rs` : stocker `Vec<LoadedModule>` (sink + effets) au lieu d'un seul `playback`.
- [ ] `exec::rebuild_playback` : reconstruire la liste, charger chaque module, créer les pw-link dans l'ordre (sink.output → fx1.in → fx2.in → … → hardware), vérifier chaque sink/node via `node_exists`, fallback si échec.
- [ ] Tester : EQ + comp + limiter + (rnnoise micro à part) tous actifs simultanément, son préservé, chaîne complète dans pw-link.
- [ ] Garder le fallback `load_with_fallback` adapté à la nouvelle structure.

**Critère d'acceptation P0** : activer compresseur ET limiteur en même temps → les deux dans la chaîne, sink vivant, pas de fallback EQ.

---

## P1 — Chaîne micro (RNNoise + noise gate réellement actifs)
Aujourd'hui le daemon ne crée AUCUNE source micro ; les toggles micRnnoise/micNoiseGate ne déclenchent qu'un rebuild playback. `build_mic_chain` existe dans le core mais n'est pas câblé.
- [ ] `exec.rs` : ajouter `rebuild_mic(shared)` qui construit la source via `dsp::build_mic_chain(&mic_options)` et la charge comme module source (`media.class=Audio/Source`, node.name `timbre_mic_source`). Même garde stdout-null + fallback.
- [ ] `shared.rs` : stocker le module micro séparément.
- [ ] `dispatch.rs` : les toggles `micRnnoise`/`micNoiseGate` et `set_eq_bands target=mic` → `rebuild_mic` (pas rebuild playback).
- [ ] `main.rs` : créer la source micro au démarrage seulement si un toggle micro est ON (sinon ne pas exposer de source inutile).
- [ ] Tester : activer RNNoise micro → source `timbre_mic_source` visible dans `pactl list sources`, sélectionnable comme micro système. (RNNoise = mono 1-in/1-out, pas de souci de chaînage.)
- [ ] Vérifier le combo rnnoise+gate (gate = ZamGate, a un sidechain → même problème P0 si chaînés ; appliquer la même solution).

**Critère** : `timbre_mic_source` apparaît, RNNoise débruite (test à l'oreille = Chris).

---

## P2 — HRTF (spatialisation binaurale)
`hrtf/` est VIDE. Le convolver builtin est codé (`dsp/hrtf.rs`, matrice 2×2) mais sans fichier HRIR il ne fait rien.
- [ ] Récupérer un sous-ensemble HRIR SADIE II en `.wav` (ou un set binaural libre type MIT KEMAR si SADIE indisponible en .wav direct). Les déposer dans `hrtf/`. Vérifier le format (sample rate, nb canaux — la matrice attend 4 canaux IR : LL/LR/RL/RR, mapping à ajuster selon le set réel).
- [ ] Câbler la sélection de fichier HRTF dans l'UI (`HRTFPanel` → `selectHrtfFile` envoie déjà au profil ; vérifier que `set_toggle hrtf` + le fichier déclenchent un rebuild avec le bon chemin).
- [ ] Tester : activer HRTF avec un HRIR → convolver chargé (vérifier `convolver` + `conv_rr` dans le graph), sink vivant. Rendu spatial = Chris écoute.
- [ ] Ajuster le mapping canal de la matrice (`dsp/hrtf.rs` convention 0=LL,1=LR,2=RL,3=RR) selon le set.

---

## P3 — Validation E2E native + robustesse
- [ ] Lancer l'app Tauri native via `./start.sh` (avec WEBKIT_DISABLE_DMABUF_RENDERER=1 déjà dans start.sh). Vérifier le pont webview↔daemon réel : sélection device, toggles, EQ drag → effets audibles. (Rendu/écoute = Chris.)
- [ ] `stop.sh` : vérifier qu'il décharge réellement les modules filter-chain (le bouclier filet awk actuel est incomplet) ; au besoin demander au daemon de tout unload via une op `shutdown` ou compter sur le SIGTERM (graceful unload_all). Confirmer 0 module résiduel après stop.
- [ ] Shutdown : confirmer la suppression du socket au SIGINT/SIGTERM (lors d'un test, le socket restait — non bloquant mais à fiabiliser dans `main.rs`/`server.rs`).
- [ ] Anti-fuite : garantir qu'aucun `pw-cli -m load-module` n'est orphelin après stop (les enfants doivent mourir avec le daemon ; sur SIGKILL ils survivent — acceptable, mais documenter).

## P4 — Finitions
- [ ] VU-mètre alimenté par de vraies valeurs PipeWire (peak meter sur timbre_sink) au lieu du mock UI.
- [ ] Persistance : device sélectionné + profil complet (toggles, bandes, device) sauvés/rechargés.
- [ ] `status`/un nouveau `get_profile` renvoie le profil complet au front pour supprimer les bandes inventées par `createDefaultProfile` (le daemon doit être la source de vérité au bootstrap).
- [ ] `/lint` sur workspace + ui ; corriger les dépassements éventuels.
- [ ] Mettre à jour STATE.md / ARBORESCENCE.md ; checkpoint git.

---

## Snippet de test socket (réutilisable)
```python
import socket,os,json,time
s=socket.socket(socket.AF_UNIX,socket.SOCK_STREAM);s.settimeout(8)
s.connect(os.environ["XDG_RUNTIME_DIR"]+"/timbre.sock")
def send(op,p):
    s.sendall((json.dumps({"id":op,"op":op,"params":p})+"\n").encode());time.sleep(0.7)
    return s.recv(4096).decode().strip()
# ops: status, list_devices, list_profiles, set_toggle{feature,enabled},
# set_device{name}, set_master_gain{gain}, set_eq_band{target,index,band},
# set_eq_bands{target,bands}, set_compressor{settings}, search_autoeq{query},
# apply_autoeq{headphone}, load_profile{name}, save_profile{profile}
```
Vérif graph chargé :
```bash
ps -eo args | grep '[p]w-cli -m load-module' | tail -1   # puis parser filter.graph.nodes
pactl list short sinks | grep timbre_sink                 # sink présent ?
pw-link -lo | grep -iA2 timbre_sink.output                # routage sortie
```

## État actuel (déjà fait, validé runtime)
- EQ builtin fonctionnel (op set_eq_bands, jeu complet, source de vérité unique).
- Routing device (set_device → pw-link explicite output→hardware, ignore l'autoconnect/EE).
- URIs+ports LV2 corrigés ; toggle = seule source de vérité (double-gate supprimé).
- Fallback chaîne (load_with_fallback) : sink jamais perdu.
- Fenêtre Tauri OK (WEBKIT_DISABLE_DMABUF_RENDERER=1), toggles UI corrigés, user-select none.
- Sink "Timbre Sink" créé au boot, nom device convivial (node.nick), timbre_sink exclu de la liste sorties.
