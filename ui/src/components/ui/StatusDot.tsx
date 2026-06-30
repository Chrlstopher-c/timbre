interface StatusDotProps {
  active: boolean;
  label: string;
}

export function StatusDot({ active, label }: StatusDotProps): JSX.Element {
  const color = active ? "bg-success" : "bg-danger";
  return (
    <span className="inline-flex items-center gap-2 text-xs text-txt-dim">
      <span className="relative flex h-2 w-2">
        {active && (
          <span className={`absolute inline-flex h-full w-full animate-ping rounded-full ${color} opacity-60`} />
        )}
        <span className={`relative inline-flex h-2 w-2 rounded-full ${color}`} />
      </span>
      {label}
    </span>
  );
}
