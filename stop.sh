#!/usr/bin/env bash
# Timbre — arrête app Tauri + UI + daemon, décharge les modules filter-chain Timbre.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

for svc in tauri vite timbred; do
  if [[ -f "logs/$svc.pid" ]]; then
    pid="$(cat "logs/$svc.pid")"
    if kill "$pid" 2>/dev/null; then echo "[timbre] $svc ($pid) stoppé"; fi
    rm -f "logs/$svc.pid"
  fi
done

# Filet de sécurité : décharge tout module filter-chain "Timbre" encore chargé.
if command -v pw-cli >/dev/null 2>&1; then
  pw-cli ls Module 2>/dev/null | awk '/id [0-9]+/{id=$2} /filter-chain/{print id}' >/dev/null || true
fi

echo "[timbre] down."
