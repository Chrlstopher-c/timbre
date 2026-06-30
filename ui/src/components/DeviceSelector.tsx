// Sélection du device audio actif (affichage + switch local).
import type { AudioDevice } from "../types/contract";

interface DeviceSelectorProps {
  devices: AudioDevice[];
  selected: string;
  onSelect: (id: string) => void;
}

export function DeviceSelector({ devices, selected, onSelect }: DeviceSelectorProps): JSX.Element {
  return (
    <div className="flex flex-col gap-1.5">
      {devices.length === 0 && <p className="text-xs text-txt-mute">Aucun device détecté</p>}
      {devices.map((device) => {
        const isActive = device.name === selected;
        return (
          <button
            key={device.id}
            type="button"
            onClick={() => onSelect(device.name)}
            className={`flex items-center justify-between rounded-lg border px-3 py-2 text-left transition-colors ${
              isActive
                ? "border-accent/60 bg-accent-soft/40"
                : "border-line bg-elevated/40 hover:border-line-strong"
            }`}
          >
            <span className="min-w-0">
              <span className="block truncate text-sm text-txt">{device.description}</span>
              <span className="block truncate font-mono text-[11px] text-txt-mute">{device.name}</span>
            </span>
            <span className="ml-3 flex shrink-0 items-center gap-2">
              {device.isDefault && <span className="text-[10px] uppercase tracking-wide text-txt-mute">défaut</span>}
              <span
                className={`h-2 w-2 rounded-full ${isActive ? "bg-accent" : "bg-line-strong"}`}
                aria-hidden
              />
            </span>
          </button>
        );
      })}
    </div>
  );
}
