// Échelles du graphe EQ : fréquence (log 20Hz–20kHz) ↔ x, gain (dB) ↔ y.
// Pure, partagée entre rendu de courbe et drag des bandes.

export const FREQ_MIN = 20;
export const FREQ_MAX = 20000;
export const DB_MIN = -15;
export const DB_MAX = 15;

const LOG_SPAN = Math.log10(FREQ_MAX / FREQ_MIN);

export function freqToRatio(freq: number): number {
  return Math.log10(freq / FREQ_MIN) / LOG_SPAN;
}

export function ratioToFreq(ratio: number): number {
  return FREQ_MIN * Math.pow(10, ratio * LOG_SPAN);
}

export function freqToX(freq: number, width: number): number {
  return freqToRatio(freq) * width;
}

export function xToFreq(x: number, width: number): number {
  const ratio = clamp(x / width, 0, 1);
  return ratioToFreq(ratio);
}

export function gainToY(gain: number, height: number): number {
  const ratio = (gain - DB_MIN) / (DB_MAX - DB_MIN);
  return height * (1 - ratio);
}

export function yToGain(y: number, height: number): number {
  const ratio = clamp(1 - y / height, 0, 1);
  return DB_MIN + ratio * (DB_MAX - DB_MIN);
}

export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

// Grille fréquentielle affichée (Hz) + libellés courts.
export const FREQ_GRID: ReadonlyArray<{ freq: number; label: string }> = [
  { freq: 20, label: "20" },
  { freq: 50, label: "50" },
  { freq: 100, label: "100" },
  { freq: 200, label: "200" },
  { freq: 500, label: "500" },
  { freq: 1000, label: "1k" },
  { freq: 2000, label: "2k" },
  { freq: 5000, label: "5k" },
  { freq: 10000, label: "10k" },
  { freq: 20000, label: "20k" },
];

// Lignes dB horizontales.
export const DB_GRID: ReadonlyArray<number> = [12, 6, 0, -6, -12];

// Génère une grille de fréquences log pour échantillonner la courbe.
export function logFreqSamples(count: number): number[] {
  const out: number[] = [];
  for (let i = 0; i < count; i += 1) {
    out.push(ratioToFreq(i / (count - 1)));
  }
  return out;
}
