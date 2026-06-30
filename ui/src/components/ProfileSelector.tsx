// Liste / switch / save / load des profils.
import { useState } from "react";

interface ProfileSelectorProps {
  profileNames: string[];
  activeName: string;
  onLoad: (name: string) => void;
  onSave: (name: string) => void;
}

export function ProfileSelector({
  profileNames,
  activeName,
  onLoad,
  onSave,
}: ProfileSelectorProps): JSX.Element {
  const [draft, setDraft] = useState(activeName);

  function submitSave(): void {
    const name = draft.trim();
    if (name) onSave(name);
  }

  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap gap-1.5">
        {profileNames.length === 0 && <p className="text-xs text-txt-mute">Aucun profil enregistré</p>}
        {profileNames.map((name) => {
          const isActive = name === activeName;
          return (
            <button
              key={name}
              type="button"
              onClick={() => onLoad(name)}
              className={`rounded-lg border px-3 py-1.5 text-xs transition-colors ${
                isActive
                  ? "border-accent/60 bg-accent-soft/40 text-txt"
                  : "border-line bg-elevated/40 text-txt-dim hover:border-line-strong"
              }`}
            >
              {name}
            </button>
          );
        })}
      </div>

      <div className="flex gap-2">
        <input
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && submitSave()}
          placeholder="Nom du profil"
          className="min-w-0 flex-1 rounded-lg border border-line bg-inset px-3 py-2 text-sm text-txt outline-none placeholder:text-txt-mute focus:border-accent/60"
        />
        <button
          type="button"
          onClick={submitSave}
          className="rounded-lg bg-accent px-4 py-2 text-sm font-medium text-base transition-opacity hover:opacity-90"
        >
          Save
        </button>
      </div>
    </div>
  );
}
