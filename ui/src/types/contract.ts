// Frontière publique Rust ↔ front. Aligné sur /mnt/projects/timbre/CONTRACT.md.
// camelCase sur le wire. Toute évolution ici doit refléter le Rust.

export type ProgressEvent =
  | { type: "started"; op: string }
  | { type: "step"; op: string; step: string; percent: number }
  | { type: "done"; op: string }
  | { type: "error"; op: string; message: string };

export type FeatureKey =
  | "eq"
  | "autoeq"
  | "hrtf"
  | "compressor"
  | "limiter"
  | "micRnnoise"
  | "micNoiseGate";

export type EqBandType = "peak" | "lowshelf" | "highshelf";

export interface EqBand {
  freq: number;
  gain: number;
  q: number;
  type: EqBandType;
}

export interface CompressorSettings {
  threshold: number;
  ratio: number;
  attack: number;
  release: number;
}

export interface PlaybackChain {
  eqBands: EqBand[];
  hrtfEnabled: boolean;
  hrtfFile: string | null;
  compressor: CompressorSettings;
  limiterEnabled: boolean;
  masterGain: number;
}

export interface MicChain {
  rnnoise: boolean;
  noiseGateThreshold: number;
  eqBands: EqBand[];
}

export interface Profile {
  name: string;
  headphone: string | null;
  playback: PlaybackChain;
  mic: MicChain;
  toggles: Record<FeatureKey, boolean>;
}

export interface AudioDevice {
  id: string;
  name: string;
  description: string;
  isDefault: boolean;
}

export interface AutoEqHeadphone {
  name: string;
  source: string;
  path: string;
}

export interface DaemonStatus {
  connected: boolean;
  activeProfile: string | null;
  device: string | null;
}

export type EqTarget = "playback" | "mic";

// Table des commands Tauri : params + type de retour pour chaque invoke.
export interface CommandMap {
  daemon_connect: { params: undefined; result: { connected: boolean } };
  daemon_status: { params: undefined; result: DaemonStatus };
  get_profile: { params: undefined; result: Profile };
  list_devices: { params: undefined; result: AudioDevice[] };
  set_device: { params: { name: string | null }; result: void };
  set_toggle: { params: { feature: FeatureKey; enabled: boolean }; result: void };
  set_master_gain: { params: { gain: number }; result: void };
  set_eq_band: {
    params: { target: EqTarget; index: number; band: EqBand };
    result: void;
  };
  set_eq_bands: { params: { target: EqTarget; bands: EqBand[] }; result: void };
  set_compressor: { params: { settings: CompressorSettings }; result: void };
  set_hrtf_file: { params: { file: string | null }; result: void };
  search_autoeq: { params: { query: string }; result: AutoEqHeadphone[] };
  apply_autoeq: { params: { headphone: string }; result: void };
  list_profiles: { params: undefined; result: string[] };
  load_profile: { params: { name: string }; result: Profile };
  save_profile: { params: { profile: Profile }; result: void };
}

export type CommandName = keyof CommandMap;
