import { motion } from "framer-motion";

interface SwitchProps {
  checked: boolean;
  label: string;
  accentVar?: string;
  onChange: (checked: boolean) => void;
}

export function Switch({ checked, label, accentVar = "--c-accent", onChange }: SwitchProps): JSX.Element {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className="relative h-6 w-11 shrink-0 rounded-full border border-line outline-none transition-colors duration-200 focus-visible:ring-2 focus-visible:ring-white/30"
      style={{ background: checked ? `rgb(var(${accentVar}))` : "rgb(var(--c-bg-inset))" }}
    >
      <motion.span
        aria-hidden
        animate={{ x: checked ? "1.35rem" : 0 }}
        transition={{ type: "spring", stiffness: 600, damping: 34 }}
        className="absolute left-[0.2rem] top-1 h-4 w-4 rounded-full bg-white shadow"
      />
    </button>
  );
}
