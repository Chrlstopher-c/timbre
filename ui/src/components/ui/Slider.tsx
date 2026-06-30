interface SliderProps {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  unit?: string;
  decimals?: number;
  accentVar?: string;
  onChange: (value: number) => void;
  onCommit?: (value: number) => void;
}

export function Slider({
  label,
  value,
  min,
  max,
  step = 1,
  unit = "",
  decimals = 0,
  accentVar = "--c-accent",
  onChange,
  onCommit,
}: SliderProps): JSX.Element {
  const pct = ((value - min) / (max - min)) * 100;
  const fill = `linear-gradient(to right, rgb(var(${accentVar})) ${pct}%, rgb(var(--c-bg-inset)) ${pct}%)`;

  return (
    <label className="block select-none">
      <div className="mb-2 flex items-baseline justify-between">
        <span className="panel-label">{label}</span>
        <span className="readout text-xs">
          {value.toFixed(decimals)}
          <span className="text-txt-mute">{unit}</span>
        </span>
      </div>
      <input
        type="range"
        className="slider"
        style={{ background: fill }}
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
        onPointerUp={() => onCommit?.(value)}
        onKeyUp={() => onCommit?.(value)}
      />
    </label>
  );
}
