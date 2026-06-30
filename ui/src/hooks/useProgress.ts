// Écoute timbre://progress et route chaque ProgressEvent vers son op.
import { useEffect, useState } from "react";
import type { ProgressEvent } from "../types/contract";
import { getClient } from "../services/tauri-client";
import { logger } from "../lib/logger";

export type OpStatus = "running" | "done" | "error";

export interface OpProgress {
  status: OpStatus;
  percent: number;
  step: string | null;
  message: string | null;
}

type ProgressMap = Record<string, OpProgress>;

function reduce(prev: ProgressMap, event: ProgressEvent): ProgressMap {
  const op = event.op;
  if (event.type === "started") {
    return { ...prev, [op]: { status: "running", percent: 0, step: null, message: null } };
  }
  if (event.type === "step") {
    return { ...prev, [op]: { status: "running", percent: event.percent, step: event.step, message: null } };
  }
  if (event.type === "done") {
    return { ...prev, [op]: { status: "done", percent: 100, step: null, message: null } };
  }
  return { ...prev, [op]: { status: "error", percent: 100, step: null, message: event.message } };
}

export interface UseProgress {
  progress: ProgressMap;
  getProgress: (op: string) => OpProgress | null;
}

export function useProgress(): UseProgress {
  const [progress, setProgress] = useState<ProgressMap>({});

  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let active = true;
    getClient()
      .onProgress((event) => setProgress((prev) => reduce(prev, event)))
      .then((fn) => {
        if (active) unlisten = fn;
        else fn();
      })
      .catch((err: unknown) => logger.error("écoute progress échouée", err));
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  return {
    progress,
    getProgress: (op: string): OpProgress | null => progress[op] ?? null,
  };
}
