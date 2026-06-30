// Compresseur + limiteur : toggles + réglages (commit sur relâche du slider).
import type { CompressorSettings, FeatureKey } from "../types/contract";
import type { OpProgress } from "../hooks/useProgress";
import { FeatureToggle } from "./FeatureToggle";
import { Slider } from "./ui/Slider";

interface CompressorPanelProps {
  settings: CompressorSettings;
  compressorEnabled: boolean;
  limiterEnabled: boolean;
  compressorProgress: OpProgress | null;
  limiterProgress: OpProgress | null;
  onChange: (settings: CompressorSettings) => void;
  onCommit: () => void;
  onToggle: (feature: FeatureKey, enabled: boolean) => void;
}

export function CompressorPanel({
  settings,
  compressorEnabled,
  limiterEnabled,
  compressorProgress,
  limiterProgress,
  onChange,
  onCommit,
  onToggle,
}: CompressorPanelProps): JSX.Element {
  function patch(key: keyof CompressorSettings, value: number): void {
    onChange({ ...settings, [key]: value });
  }

  return (
    <div className="flex flex-col gap-4">
      <div className="grid gap-2">
        <FeatureToggle
          feature="compressor"
          label="Compresseur"
          description="Dynamique maîtrisée"
          enabled={compressorEnabled}
          progress={compressorProgress}
          onToggle={onToggle}
        />
        <FeatureToggle
          feature="limiter"
          label="Limiteur"
          description="Protection des crêtes"
          enabled={limiterEnabled}
          progress={limiterProgress}
          onToggle={onToggle}
        />
      </div>

      <div className="grid grid-cols-2 gap-x-5 gap-y-4">
        <Slider
          label="Seuil"
          unit=" dB"
          min={-60}
          max={0}
          value={settings.threshold}
          onChange={(v) => patch("threshold", v)}
          onCommit={onCommit}
        />
        <Slider
          label="Ratio"
          unit=":1"
          min={1}
          max={20}
          step={0.5}
          decimals={1}
          value={settings.ratio}
          onChange={(v) => patch("ratio", v)}
          onCommit={onCommit}
        />
        <Slider
          label="Attaque"
          unit=" ms"
          min={0.1}
          max={100}
          step={0.1}
          decimals={1}
          value={settings.attack}
          onChange={(v) => patch("attack", v)}
          onCommit={onCommit}
        />
        <Slider
          label="Release"
          unit=" ms"
          min={10}
          max={1000}
          step={5}
          value={settings.release}
          onChange={(v) => patch("release", v)}
          onCommit={onCommit}
        />
      </div>
    </div>
  );
}
