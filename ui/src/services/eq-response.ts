// Réponse en fréquence des biquads (RBJ Audio EQ Cookbook).
// Logique métier pure, hors composant. Sample rate fixe pour l'affichage.
import type { EqBand } from "../types/contract";

const SAMPLE_RATE = 48000;

interface BiquadCoeffs {
  b0: number;
  b1: number;
  b2: number;
  a0: number;
  a1: number;
  a2: number;
}

function peakingCoeffs(w0: number, alpha: number, a: number): BiquadCoeffs {
  const cosW = Math.cos(w0);
  return {
    b0: 1 + alpha * a,
    b1: -2 * cosW,
    b2: 1 - alpha * a,
    a0: 1 + alpha / a,
    a1: -2 * cosW,
    a2: 1 - alpha / a,
  };
}

function shelfCoeffs(w0: number, alpha: number, a: number, low: boolean): BiquadCoeffs {
  const cosW = Math.cos(w0);
  const sqrtA = Math.sqrt(a);
  const twoSqrtAlpha = 2 * sqrtA * alpha;
  const sign = low ? 1 : -1;
  const ap1 = a + 1;
  const am1 = a - 1;
  return {
    b0: a * (ap1 - sign * am1 * cosW + twoSqrtAlpha),
    b1: 2 * a * (am1 - sign * ap1 * cosW),
    b2: a * (ap1 - sign * am1 * cosW - twoSqrtAlpha),
    a0: ap1 + sign * am1 * cosW + twoSqrtAlpha,
    a1: -2 * (am1 + sign * ap1 * cosW),
    a2: ap1 + sign * am1 * cosW - twoSqrtAlpha,
  };
}

function bandCoeffs(band: EqBand): BiquadCoeffs {
  const a = Math.pow(10, band.gain / 40);
  const w0 = (2 * Math.PI * band.freq) / SAMPLE_RATE;
  const alpha = Math.sin(w0) / (2 * Math.max(band.q, 0.01));
  if (band.type === "lowshelf") return shelfCoeffs(w0, alpha, a, true);
  if (band.type === "highshelf") return shelfCoeffs(w0, alpha, a, false);
  return peakingCoeffs(w0, alpha, a);
}

// Magnitude (dB) d'un biquad à la fréquence f via évaluation de H(e^jw).
function bandDbAt(coeffs: BiquadCoeffs, freq: number): number {
  const w = (2 * Math.PI * freq) / SAMPLE_RATE;
  const cosW = Math.cos(w);
  const cos2W = Math.cos(2 * w);
  const sinW = Math.sin(w);
  const sin2W = Math.sin(2 * w);
  const { b0, b1, b2, a0, a1, a2 } = coeffs;
  const numRe = b0 + b1 * cosW + b2 * cos2W;
  const numIm = -(b1 * sinW + b2 * sin2W);
  const denRe = a0 + a1 * cosW + a2 * cos2W;
  const denIm = -(a1 * sinW + a2 * sin2W);
  const numMag2 = numRe * numRe + numIm * numIm;
  const denMag2 = denRe * denRe + denIm * denIm;
  if (denMag2 === 0) return 0;
  return 10 * Math.log10(numMag2 / denMag2);
}

// Réponse cumulée (somme des biquads) à une fréquence donnée.
export function totalResponseDb(bands: EqBand[], freq: number): number {
  let sum = 0;
  for (const band of bands) {
    sum += bandDbAt(bandCoeffs(band), freq);
  }
  return sum;
}

// Échantillonne la courbe cumulée sur une grille de fréquences (log).
export function sampleResponse(bands: EqBand[], freqs: number[]): number[] {
  const coeffs = bands.map(bandCoeffs);
  return freqs.map((freq) => {
    let sum = 0;
    for (const c of coeffs) sum += bandDbAt(c, freq);
    return sum;
  });
}
