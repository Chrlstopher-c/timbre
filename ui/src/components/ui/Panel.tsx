import type { ReactNode } from "react";
import { motion } from "framer-motion";

interface PanelProps {
  title?: string;
  label?: string;
  accent?: "playback" | "mic" | "neutral";
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
}

const ACCENT_BAR: Record<NonNullable<PanelProps["accent"]>, string> = {
  playback: "bg-accent",
  mic: "bg-accent2",
  neutral: "bg-line-strong",
};

export function Panel({
  title,
  label,
  accent = "neutral",
  actions,
  children,
  className = "",
}: PanelProps): JSX.Element {
  return (
    <motion.section
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.4, ease: [0.22, 1, 0.36, 1] }}
      className={`panel p-5 ${className}`}
    >
      {(title || actions) && (
        <header className="mb-4 flex items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <span className={`h-3.5 w-1 rounded-full ${ACCENT_BAR[accent]}`} aria-hidden />
            <div>
              {label && <p className="panel-label">{label}</p>}
              {title && <h2 className="text-sm font-semibold text-txt">{title}</h2>}
            </div>
          </div>
          {actions && <div className="flex items-center gap-2">{actions}</div>}
        </header>
      )}
      {children}
    </motion.section>
  );
}
