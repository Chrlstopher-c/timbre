// Gain de sortie + VU-mètre stéréo (niveau lissé, remplacé par les peaks réels
// quand le daemon les pousse).
import { useOutputLevel } from "../hooks/useOutputLevel";
import { Slider } from "./ui/Slider";

interface MasterGainProps {
  gain: number;
  active: boolean;
  onChange: (gain: number) => void;
  onCommit: () => void;
}

function meterColor(level: number): string {
  if (level > 0.88) return "rgb(var(--c-danger))";
  if (level > 0.7) return "rgb(var(--c-warning))";
  return "rgb(var(--c-accent))";
}

function MeterBar({ level }: { level: number }): JSX.Element {
  return (
    <div className="h-2 flex-1 overflow-hidden rounded-full bg-inset">
      <div
        className="h-full rounded-full transition-[width] duration-75 ease-out"
        style={{ width: `${level * 100}%`, background: meterColor(level) }}
      />
    </div>
  );
}

export function MasterGain({ gain, active, onChange, onCommit }: MasterGainProps): JSX.Element {
  const level = useOutputLevel(gain, active);

  return (
    <div className="flex flex-col gap-4">
      <Slider
        label="Gain master"
        unit=" dB"
        min={-24}
        max={12}
        step={0.5}
        decimals={1}
        value={gain}
        onChange={onChange}
        onCommit={onCommit}
      />
      <div className="flex flex-col gap-2">
        <div className="flex items-center gap-3">
          <span className="w-3 font-mono text-[11px] text-txt-mute">L</span>
          <MeterBar level={level.left} />
        </div>
        <div className="flex items-center gap-3">
          <span className="w-3 font-mono text-[11px] text-txt-mute">R</span>
          <MeterBar level={level.right} />
        </div>
      </div>
    </div>
  );
}
