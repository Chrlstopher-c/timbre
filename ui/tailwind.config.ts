import type { Config } from "tailwindcss";

// Couleurs sémantiques uniquement : chaque token = triplet RGB en CSS var,
// consommable avec opacité Tailwind via rgb(var(--x) / <alpha-value>).
function token(name: string): string {
  return `rgb(var(${name}) / <alpha-value>)`;
}

const config: Config = {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        base: token("--c-bg-base"),
        surface: token("--c-bg-surface"),
        elevated: token("--c-bg-elevated"),
        inset: token("--c-bg-inset"),
        line: token("--c-border-subtle"),
        "line-strong": token("--c-border-strong"),
        txt: token("--c-text-primary"),
        "txt-dim": token("--c-text-secondary"),
        "txt-mute": token("--c-text-muted"),
        accent: token("--c-accent"),
        "accent-strong": token("--c-accent-strong"),
        "accent-soft": token("--c-accent-soft"),
        accent2: token("--c-accent-2"),
        "accent2-soft": token("--c-accent-2-soft"),
        success: token("--c-success"),
        warning: token("--c-warning"),
        danger: token("--c-danger"),
        grid: token("--c-grid"),
      },
      fontFamily: {
        sans: ["Space Grotesk Variable", "system-ui", "sans-serif"],
        mono: ["Geist Mono Variable", "ui-monospace", "monospace"],
      },
      borderRadius: {
        xl: "0.875rem",
        "2xl": "1.25rem",
      },
      boxShadow: {
        panel: "0 1px 0 0 rgb(255 255 255 / 0.02) inset, 0 8px 24px -12px rgb(0 0 0 / 0.6)",
        glow: "0 0 24px -4px rgb(var(--c-accent) / 0.35)",
      },
      transitionTimingFunction: {
        smooth: "cubic-bezier(0.22, 1, 0.36, 1)",
      },
    },
  },
  plugins: [],
};

export default config;
