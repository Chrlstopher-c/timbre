// Visualisation courbe EQ temps réel : réponse cumulée des biquads (échelle log),
// bandes draggables (x=fréquence, y=gain), molette = Q. Rendu SVG direct.
import { useEffect, useMemo, useRef, useState } from "react";
import type { EqBand } from "../types/contract";
import { sampleResponse } from "../services/eq-response";
import {
  DB_GRID,
  FREQ_GRID,
  clamp,
  freqToX,
  gainToY,
  logFreqSamples,
  xToFreq,
  yToGain,
  FREQ_MIN,
  FREQ_MAX,
} from "../services/eq-scales";

const VIEW_W = 1000;
const VIEW_H = 360;
const SAMPLE_COUNT = 260;
const Q_MIN = 0.2;
const Q_MAX = 8;

interface EQGraphProps {
  bands: EqBand[];
  onChange: (bands: EqBand[]) => void;
  onCommit: (index: number) => void;
  accentVar?: string;
}

const NEW_BAND_Q = 1.0;

interface Paths {
  curve: string;
  area: string;
  points: Array<{ x: number; y: number }>;
}

function buildPaths(bands: EqBand[]): Paths {
  const freqs = logFreqSamples(SAMPLE_COUNT);
  const dbs = sampleResponse(bands, freqs);
  const points = freqs.map((f, i) => ({ x: freqToX(f, VIEW_W), y: gainToY(dbs[i], VIEW_H) }));
  const curve = points.map((p, i) => `${i === 0 ? "M" : "L"}${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join(" ");
  const zeroY = gainToY(0, VIEW_H).toFixed(1);
  const area = `${curve} L${VIEW_W} ${zeroY} L0 ${zeroY} Z`;
  return { curve, area, points };
}

export function EQGraph({ bands, onChange, onCommit, accentVar = "--c-accent" }: EQGraphProps): JSX.Element {
  const svgRef = useRef<SVGSVGElement>(null);
  const [active, setActive] = useState<number | null>(null);
  const paths = useMemo(() => buildPaths(bands), [bands]);
  const stroke = `rgb(var(${accentVar}))`;

  // "Latest ref" pour le listener natif ci-dessous : évite les closures figées
  // sans réattacher le listener (et sa passivité) à chaque rendu.
  const latest = useRef({ bands, onChange, onCommit });
  latest.current = { bands, onChange, onCommit };

  // React attache onWheel en mode passif par défaut : preventDefault() y est
  // silencieusement ignoré (constaté sous WebKitGTK), d'où le scroll de la
  // molette de Q qui fuyait vers la page. Listener natif { passive: false }.
  useEffect(() => {
    const svg = svgRef.current;
    if (!svg) return;
    const onNativeWheel = (ev: WheelEvent): void => {
      const target = ev.target as Element | null;
      const bandEl = target?.closest("[data-band-index]");
      if (!bandEl) return;
      ev.preventDefault();
      const index = Number(bandEl.getAttribute("data-band-index"));
      const { bands: b, onChange: change, onCommit: commit } = latest.current;
      const dir = ev.deltaY > 0 ? -1 : 1;
      const q = clamp(b[index].q * (1 + dir * 0.12), Q_MIN, Q_MAX);
      change(b.map((band, i) => (i === index ? { ...band, q } : band)));
      commit(index);
    };
    svg.addEventListener("wheel", onNativeWheel, { passive: false });
    return () => svg.removeEventListener("wheel", onNativeWheel);
  }, []);

  function pointerToBand(clientX: number, clientY: number): { freq: number; gain: number } | null {
    const rect = svgRef.current?.getBoundingClientRect();
    if (!rect) return null;
    const x = ((clientX - rect.left) / rect.width) * VIEW_W;
    const y = ((clientY - rect.top) / rect.height) * VIEW_H;
    return { freq: clamp(xToFreq(x, VIEW_W), FREQ_MIN, FREQ_MAX), gain: yToGain(y, VIEW_H) };
  }

  function handleMove(index: number, ev: React.PointerEvent): void {
    if (active !== index) return;
    const next = pointerToBand(ev.clientX, ev.clientY);
    if (!next) return;
    onChange(bands.map((b, i) => (i === index ? { ...b, freq: next.freq, gain: next.gain } : b)));
  }

  function startDrag(index: number, ev: React.PointerEvent): void {
    ev.currentTarget.setPointerCapture(ev.pointerId);
    setActive(index);
  }

  function endDrag(index: number): void {
    if (active === index) {
      setActive(null);
      onCommit(index);
    }
  }

  // index=-1 signale au parent un changement de topologie (ajout/suppression) :
  // le nombre de bandes change, la chaîne doit être rebuild, pas juste un control
  // à chaud (cf. onCommit(index >= 0) pour l'édition d'une bande existante).
  function addBand(ev: React.MouseEvent): void {
    const point = pointerToBand(ev.clientX, ev.clientY);
    if (!point) return;
    onChange([...bands, { freq: point.freq, gain: point.gain, q: NEW_BAND_Q, type: "peak" as const }]);
    onCommit(-1);
  }

  function removeBand(index: number, ev: React.MouseEvent): void {
    ev.stopPropagation();
    onChange(bands.filter((_, i) => i !== index));
    onCommit(-1);
  }

  return (
    <div className="relative w-full overflow-hidden rounded-xl border border-line bg-inset">
      <svg
        ref={svgRef}
        viewBox={`0 0 ${VIEW_W} ${VIEW_H}`}
        preserveAspectRatio="none"
        className="block h-[300px] w-full touch-none"
      >
        <defs>
          <linearGradient id="eqFill" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor={stroke} stopOpacity={0.28} />
            <stop offset="100%" stopColor={stroke} stopOpacity={0.02} />
          </linearGradient>
        </defs>

        {DB_GRID.map((db) => {
          const y = gainToY(db, VIEW_H);
          const zero = db === 0;
          return (
            <g key={`db-${db}`}>
              <line
                x1={0}
                x2={VIEW_W}
                y1={y}
                y2={y}
                stroke="rgb(var(--c-grid))"
                strokeWidth={zero ? 1.4 : 0.8}
                strokeDasharray={zero ? "none" : "3 6"}
                opacity={zero ? 0.9 : 0.55}
              />
              <text x={8} y={y - 5} fontSize={12} fill="rgb(var(--c-text-muted))" className="font-mono">
                {db > 0 ? `+${db}` : db}
              </text>
            </g>
          );
        })}

        {FREQ_GRID.map(({ freq, label }) => {
          const x = freqToX(freq, VIEW_W);
          return (
            <g key={`f-${freq}`}>
              <line x1={x} x2={x} y1={0} y2={VIEW_H} stroke="rgb(var(--c-grid))" strokeWidth={0.8} opacity={0.4} />
              <text x={x + 4} y={VIEW_H - 8} fontSize={12} fill="rgb(var(--c-text-muted))" className="font-mono">
                {label}
              </text>
            </g>
          );
        })}

        <rect x={0} y={0} width={VIEW_W} height={VIEW_H} fill="transparent" onDoubleClick={addBand} />

        <path d={paths.area} fill="url(#eqFill)" pointerEvents="none" />
        <path d={paths.curve} fill="none" stroke={stroke} strokeWidth={2.4} strokeLinejoin="round" pointerEvents="none" />

        {bands.map((band, index) => {
          const cx = freqToX(band.freq, VIEW_W);
          const cy = gainToY(band.gain, VIEW_H);
          const isActive = active === index;
          return (
            <g key={`h-${index}`} className="cursor-grab active:cursor-grabbing">
              <circle
                cx={cx}
                cy={cy}
                r={isActive ? 16 : 11}
                fill={stroke}
                fillOpacity={isActive ? 0.18 : 0.1}
                stroke={stroke}
                strokeWidth={1.5}
                data-band-index={index}
                onPointerDown={(e) => startDrag(index, e)}
                onPointerMove={(e) => handleMove(index, e)}
                onPointerUp={() => endDrag(index)}
                onDoubleClick={(e) => removeBand(index, e)}
              />
              <circle cx={cx} cy={cy} r={3.2} fill={stroke} pointerEvents="none" />
              {isActive && (
                <text
                  x={clamp(cx, 40, VIEW_W - 70)}
                  y={clamp(cy - 24, 16, VIEW_H - 8)}
                  fontSize={13}
                  fill="rgb(var(--c-text-primary))"
                  className="font-mono"
                  pointerEvents="none"
                >
                  {Math.round(band.freq)}Hz {band.gain >= 0 ? "+" : ""}
                  {band.gain.toFixed(1)}dB Q{band.q.toFixed(1)}
                </text>
              )}
            </g>
          );
        })}
      </svg>
    </div>
  );
}
