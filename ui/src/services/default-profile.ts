// Profils de référence + factory. Sert au mock de dev et au state initial.
import type { EqBand, FeatureKey, Profile } from "../types/contract";

const ALL_FEATURES: FeatureKey[] = [
  "eq",
  "autoeq",
  "hrtf",
  "compressor",
  "limiter",
  "micRnnoise",
  "micNoiseGate",
];

export function defaultToggles(): Record<FeatureKey, boolean> {
  return {
    eq: true,
    autoeq: false,
    hrtf: false,
    compressor: true,
    limiter: true,
    micRnnoise: true,
    micNoiseGate: false,
  };
}

function band(freq: number, gain: number, q: number, type: EqBand["type"] = "peak"): EqBand {
  return { freq, gain, q, type };
}

export function defaultPlaybackBands(): EqBand[] {
  return [
    band(45, 4, 0.7, "lowshelf"),
    band(120, 2.5, 1.0),
    band(450, -2, 1.2),
    band(1200, 1.5, 1.4),
    band(3500, 3, 1.1),
    band(8000, -1.5, 1.3),
    band(14000, 2, 0.8, "highshelf"),
  ];
}

function defaultMicBands(): EqBand[] {
  return [
    band(90, -4, 0.7, "lowshelf"),
    band(300, -2, 1.2),
    band(2500, 2, 1.0),
    band(6000, 1.5, 1.4, "highshelf"),
  ];
}

export function createDefaultProfile(name = "Default"): Profile {
  return {
    name,
    headphone: null,
    playback: {
      eqBands: defaultPlaybackBands(),
      hrtfEnabled: false,
      hrtfFile: null,
      compressor: { threshold: -18, ratio: 3, attack: 12, release: 120 },
      limiterEnabled: true,
      masterGain: 0,
    },
    mic: {
      rnnoise: true,
      noiseGateThreshold: -45,
      eqBands: defaultMicBands(),
    },
    toggles: defaultToggles(),
  };
}

export { ALL_FEATURES };
