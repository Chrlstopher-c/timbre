// Spatialisation binaurale (convolver HRIR). Toggle + choix du profil SADIE.
import type { FeatureKey } from "../types/contract";
import type { OpProgress } from "../hooks/useProgress";
import { FeatureToggle } from "./FeatureToggle";

interface HrirPreset {
  label: string;
  file: string;
}

// Le daemon résout les chemins relatifs sous son dossier `hrtf/`.
const HRIR_PRESETS: HrirPreset[] = [
  { label: "MIT KEMAR — binaural ±30°", file: "kemar_binaural.wav" },
];

interface HRTFPanelProps {
  enabled: boolean;
  progress: OpProgress | null;
  selectedFile: string | null;
  onToggle: (feature: FeatureKey, enabled: boolean) => void;
  onSelectFile: (file: string) => void;
}

export function HRTFPanel({
  enabled,
  progress,
  selectedFile,
  onToggle,
  onSelectFile,
}: HRTFPanelProps): JSX.Element {
  return (
    <div className="flex flex-col gap-3">
      <FeatureToggle
        feature="hrtf"
        label="Spatialisation binaurale"
        description="Convolver HRIR — scène sonore externalisée"
        enabled={enabled}
        progress={progress}
        onToggle={onToggle}
      />
      <div className="grid gap-1.5">
        {HRIR_PRESETS.map((preset) => {
          const isActive = preset.file === selectedFile;
          return (
            <button
              key={preset.file}
              type="button"
              disabled={!enabled}
              onClick={() => onSelectFile(preset.file)}
              className={`flex items-center justify-between rounded-lg border px-3 py-2 text-left text-sm transition-colors disabled:opacity-40 ${
                isActive ? "border-accent/60 bg-accent-soft/40 text-txt" : "border-line bg-elevated/40 text-txt-dim"
              }`}
            >
              <span>{preset.label}</span>
              <span className={`h-2 w-2 rounded-full ${isActive ? "bg-accent" : "bg-line-strong"}`} aria-hidden />
            </button>
          );
        })}
      </div>
    </div>
  );
}
