// Recherche AutoEQ par casque + application de la correction (génère les biquads).
import { useState } from "react";
import type { AutoEqHeadphone } from "../types/contract";
import type { OpProgress } from "../hooks/useProgress";
import { motion } from "framer-motion";

interface AutoEqPanelProps {
  results: AutoEqHeadphone[];
  activeHeadphone: string | null;
  progress: OpProgress | null;
  onSearch: (query: string) => void;
  onApply: (headphone: string) => void;
}

export function AutoEqPanel({
  results,
  activeHeadphone,
  progress,
  onSearch,
  onApply,
}: AutoEqPanelProps): JSX.Element {
  const [query, setQuery] = useState("");
  const busy = progress?.status === "running";

  return (
    <div className="flex flex-col gap-3">
      <div className="flex gap-2">
        <input
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && onSearch(query)}
          placeholder="Rechercher un casque (HD 600, DT 770…)"
          className="min-w-0 flex-1 rounded-lg border border-line bg-inset px-3 py-2 text-sm text-txt outline-none placeholder:text-txt-mute focus:border-accent/60"
        />
        <button
          type="button"
          onClick={() => onSearch(query)}
          className="rounded-lg border border-line bg-elevated px-3 py-2 text-sm text-txt-dim transition-colors hover:border-line-strong"
        >
          Chercher
        </button>
      </div>

      <div className="flex max-h-44 flex-col gap-1.5 overflow-y-auto pr-1">
        {results.length === 0 && <p className="text-xs text-txt-mute">Lance une recherche pour voir les casques.</p>}
        {results.map((hp) => {
          const isActive = hp.name === activeHeadphone;
          return (
            <button
              key={hp.path}
              type="button"
              onClick={() => onApply(hp.name)}
              className={`flex items-center justify-between rounded-lg border px-3 py-2 text-left transition-colors ${
                isActive ? "border-accent/60 bg-accent-soft/40" : "border-line bg-elevated/40 hover:border-line-strong"
              }`}
            >
              <span className="min-w-0">
                <span className="block truncate text-sm text-txt">{hp.name}</span>
                <span className="block truncate text-[11px] text-txt-mute">{hp.source}</span>
              </span>
              {isActive && <span className="text-[10px] uppercase tracking-wide text-accent">actif</span>}
            </button>
          );
        })}
      </div>

      {busy && (
        <div>
          <div className="h-1 w-full overflow-hidden rounded-full bg-inset">
            <motion.div
              className="h-full rounded-full bg-accent"
              animate={{ width: `${progress?.percent ?? 0}%` }}
              transition={{ ease: "easeOut", duration: 0.3 }}
            />
          </div>
          {progress?.step && <p className="mt-1.5 text-[11px] text-txt-mute">{progress.step}…</p>}
        </div>
      )}
    </div>
  );
}
