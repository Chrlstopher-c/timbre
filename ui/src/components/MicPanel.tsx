// Chaîne micro : RNNoise + noise gate + EQ micro (accent violet).
import type { EqBand, FeatureKey } from "../types/contract";
import type { OpProgress } from "../hooks/useProgress";
import { FeatureToggle } from "./FeatureToggle";
import { Slider } from "./ui/Slider";
import { EQGraph } from "./EQGraph";

interface MicPanelProps {
  rnnoiseEnabled: boolean;
  noiseGateEnabled: boolean;
  noiseGateThreshold: number;
  eqBands: EqBand[];
  rnnoiseProgress: OpProgress | null;
  gateProgress: OpProgress | null;
  onToggle: (feature: FeatureKey, enabled: boolean) => void;
  onSetBands: (bands: EqBand[]) => void;
  onCommitBand: (index: number) => void;
  onSetNoiseGate: (value: number) => void;
}

export function MicPanel({
  rnnoiseEnabled,
  noiseGateEnabled,
  noiseGateThreshold,
  eqBands,
  rnnoiseProgress,
  gateProgress,
  onToggle,
  onSetBands,
  onCommitBand,
  onSetNoiseGate,
}: MicPanelProps): JSX.Element {
  return (
    <div className="flex flex-col gap-4">
      <div className="grid gap-2">
        <FeatureToggle
          feature="micRnnoise"
          label="RNNoise"
          description="Débruitage neuronal temps réel"
          enabled={rnnoiseEnabled}
          progress={rnnoiseProgress}
          onToggle={onToggle}
          accentVar="--c-accent-2"
        />
        <FeatureToggle
          feature="micNoiseGate"
          label="Noise gate"
          description="Coupe sous le seuil"
          enabled={noiseGateEnabled}
          progress={gateProgress}
          onToggle={onToggle}
          accentVar="--c-accent-2"
        />
      </div>

      <Slider
        label="Seuil du gate"
        unit=" dB"
        min={-80}
        max={-10}
        value={noiseGateThreshold}
        accentVar="--c-accent-2"
        onChange={onSetNoiseGate}
      />

      <div>
        <p className="panel-label mb-2">Égaliseur micro</p>
        <EQGraph bands={eqBands} onChange={onSetBands} onCommit={onCommitBand} accentVar="--c-accent-2" />
      </div>
    </div>
  );
}
