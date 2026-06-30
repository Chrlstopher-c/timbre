#!/usr/bin/env bash
# Timbre — démarre le daemon timbred, le serveur Vite (UI) puis l'app Tauri.
# PID dans logs/*.pid, logs reset à chaque démarrage (pas d'append).
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

mkdir -p logs
: > logs/timbred.log
: > logs/vite.log
: > logs/tauri.log

echo "[timbre] build daemon (release)…"
cargo build -p timbred --release

echo "[timbre] start timbred…"
./target/release/timbred >> logs/timbred.log 2>&1 &
echo $! > logs/timbred.pid
echo "[timbre] timbred pid $(cat logs/timbred.pid)"

echo "[timbre] start UI (vite :1420)…"
( cd ui && bun install >/dev/null 2>&1 || true )
( cd ui && bun run dev ) >> logs/vite.log 2>&1 &
echo $! > logs/vite.pid

echo "[timbre] start app Tauri…"
( cd src-tauri && cargo tauri dev ) >> logs/tauri.log 2>&1 &
echo $! > logs/tauri.pid

echo "[timbre] up — daemon + UI :1420 + app Tauri. Détail dans logs/."
