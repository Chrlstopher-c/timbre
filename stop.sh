#!/usr/bin/env bash
# Timbre — arrête app Tauri + UI + daemon, décharge les modules filter-chain Timbre.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

# Le daemon décharge ses modules filter-chain sur SIGTERM (unload_all) ; on le
# stoppe en premier et on lui laisse le temps de le faire proprement.
for svc in tauri vite timbred; do
  if [[ -f "logs/$svc.pid" ]]; then
    pid="$(cat "logs/$svc.pid")"
    if kill "$pid" 2>/dev/null; then echo "[timbre] $svc ($pid) stoppé"; fi
    rm -f "logs/$svc.pid"
  fi
done

# Laisse le daemon finir son unload gracieux avant le filet de sécurité.
sleep 1

# Filet de sécurité : si le daemon a été tué brutalement (SIGKILL), ses process
# hôtes `pw-cli -m load-module` survivent en orphelins. On tue ceux qui portent
# nos nodes (timbre_sink / timbre_mic_source), sans toucher aux autres modules.
orphans=0
while read -r opid; do
  [[ -z "$opid" ]] && continue
  kill "$opid" 2>/dev/null && orphans=$((orphans + 1))
done < <(ps -eo pid,args | awk '/[p]w-cli -m load-module/ && /timbre_sink|timbre_mic_source/ {print $1}')
[[ "$orphans" -gt 0 ]] && echo "[timbre] $orphans module(s) filter-chain orphelin(s) déchargé(s)"

# Socket résiduel éventuel.
rm -f "${XDG_RUNTIME_DIR:-/tmp}/timbre.sock"

# Vérification finale.
left="$(ps -eo args | awk '/[p]w-cli -m load-module/ && /timbre_sink|timbre_mic_source/' | wc -l)"
echo "[timbre] down. Modules Timbre résiduels: $left"
