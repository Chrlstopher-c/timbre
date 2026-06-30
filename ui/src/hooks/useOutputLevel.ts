// Niveau de sortie animé pour le VU-mètre. Placeholder visuel tant que le daemon
// ne pousse pas de peaks réels : marche aléatoire lissée, modulée par le gain.
import { useEffect, useRef, useState } from "react";

export interface StereoLevel {
  left: number;
  right: number;
}

function nextLevel(current: number, bias: number): number {
  const target = Math.random() * 0.7 + bias;
  const blended = current + (target - current) * 0.18;
  return Math.min(1, Math.max(0, blended));
}

export function useOutputLevel(gainDb: number, active: boolean): StereoLevel {
  const [level, setLevel] = useState<StereoLevel>({ left: 0, right: 0 });
  const raf = useRef<number>(0);
  const ref = useRef<StereoLevel>({ left: 0, right: 0 });

  useEffect(() => {
    if (!active) {
      setLevel({ left: 0, right: 0 });
      return;
    }
    const bias = Math.min(0.25, Math.max(0, (gainDb + 12) / 96));
    let last = 0;
    const tick = (now: number): void => {
      if (now - last > 60) {
        last = now;
        ref.current = {
          left: nextLevel(ref.current.left, bias),
          right: nextLevel(ref.current.right, bias),
        };
        setLevel(ref.current);
      }
      raf.current = requestAnimationFrame(tick);
    };
    raf.current = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf.current);
  }, [gainDb, active]);

  return level;
}
