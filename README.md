# Timbre

A PipeWire audio enhancer for Linux — an open-source, fully local replacement for Razer THX. Per-headphone EQ correction, binaural HRTF spatialization, and microphone cleanup, all as native PipeWire nodes with real-time toggles that never cut the signal. No cloud dependency: everything runs on the machine.

## What it does

- **Per-headphone EQ** from AutoEQ profiles — import a `ParametricEQ.txt`, get biquad coefficients applied live.
- **Binaural HRTF spatialization** — a convolver fed with SADIE II HRIR impulse responses.
- **Microphone processing** — RNNoise suppression plus a noise gate.
- **Use-case profiles** with real-time toggles and async, progress-reporting operations, so switching never interrupts audio.

## Architecture

Timbre is split into a daemon that owns state and a thin desktop client, so the audio graph survives UI restarts.

| Layer | Tech |
|---|---|
| UI | React + TypeScript + Tailwind (Tauri v2 webview), dark |
| Desktop app | Tauri v2 (Rust) — tray icon, daemon client |
| Daemon | `timbred` — async Rust (tokio), owns the PipeWire state |
| Core | `timbre_core` crate — AutoEQ parsing, DSP config, PipeWire wrappers |
| DSP | PipeWire `module-filter-chain` (built-in `bq_*` + `convolver`), LV2 plugins for compressor/limiter/RNNoise |

The daemon exposes a Unix socket at `$XDG_RUNTIME_DIR/timbre.sock`; the client and UI talk to it over that socket. Inter-module contract in `CONTRACT.md`, domain map in `ARCHITECTURE.md`.

## System dependencies (Arch)

```
pipewire >= 0.3.60   wireplumber   lv2
zam-plugins          calf-plugins (optional)
rnnoise              # AUR: rnnoise-git / ladspa-rnnoise
```
Toolchain: `rustup` (cargo), `bun`.

## Run

```bash
./start.sh     # builds and starts the daemon, then the UI (vite :1420) and Tauri app
./stop.sh      # stops everything and unloads the filter-chain modules
./restart.sh
```

UI only (mocked, no daemon): `cd ui && bun run dev` → http://localhost:1420

## Status

MVP in progress — see `STATE.md` (current state) and `TODO.md` (remaining work).
