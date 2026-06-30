// Toggle ON/OFF par feature + barre de progression inline alimentée par l'op.
// Reste interactif pendant le chargement ; erreur = message rouge inline.
import { AnimatePresence, motion } from "framer-motion";
import type { FeatureKey } from "../types/contract";
import type { OpProgress } from "../hooks/useProgress";
import { Switch } from "./ui/Switch";

interface FeatureToggleProps {
  feature: FeatureKey;
  label: string;
  description?: string;
  enabled: boolean;
  progress: OpProgress | null;
  onToggle: (feature: FeatureKey, enabled: boolean) => void;
  accentVar?: string;
}

function isBusy(progress: OpProgress | null): boolean {
  return progress?.status === "running";
}

export function FeatureToggle({
  feature,
  label,
  description,
  enabled,
  progress,
  onToggle,
  accentVar = "--c-accent",
}: FeatureToggleProps): JSX.Element {
  const busy = isBusy(progress);
  const error = progress?.status === "error" ? progress.message : null;
  const accent = `rgb(var(${accentVar}))`;

  return (
    <div className="rounded-xl border border-line bg-elevated/60 px-4 py-3">
      <div className="flex items-center justify-between gap-4">
        <div className="min-w-0">
          <p className="truncate text-sm font-medium text-txt">{label}</p>
          {description && <p className="truncate text-xs text-txt-mute">{description}</p>}
        </div>
        <Switch
          checked={enabled}
          label={label}
          accentVar={accentVar}
          onChange={(next) => onToggle(feature, next)}
        />
      </div>

      <AnimatePresence initial={false}>
        {busy && (
          <motion.div
            initial={{ opacity: 0, height: 0, marginTop: 0 }}
            animate={{ opacity: 1, height: "auto", marginTop: 10 }}
            exit={{ opacity: 0, height: 0, marginTop: 0 }}
            className="overflow-hidden"
          >
            <div className="h-1 w-full overflow-hidden rounded-full bg-inset">
              <motion.div
                className="h-full rounded-full"
                style={{ background: accent }}
                animate={{ width: `${progress?.percent ?? 0}%` }}
                transition={{ ease: "easeOut", duration: 0.3 }}
              />
            </div>
            {progress?.step && <p className="mt-1.5 text-[11px] text-txt-mute">{progress.step}…</p>}
          </motion.div>
        )}
      </AnimatePresence>

      <AnimatePresence>
        {error && (
          <motion.p
            initial={{ opacity: 0, y: -4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0 }}
            className="mt-2 text-[11px] text-danger"
          >
            {error}
          </motion.p>
        )}
      </AnimatePresence>
    </div>
  );
}
