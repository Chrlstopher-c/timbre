// Abstraction de @tauri-apps/api : invoke + écoute d'events, avec bascule
// automatique sur le mock de dev quand aucun runtime Tauri n'est présent.
import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { CommandMap, CommandName, ProgressEvent } from "../types/contract";
import { logger } from "../lib/logger";
import { MockClient } from "./mock-client";

const PROGRESS_EVENT = "timbre://progress";

export interface TimbreClient {
  invoke<K extends CommandName>(cmd: K, params: CommandMap[K]["params"]): Promise<CommandMap[K]["result"]>;
  onProgress(cb: (event: ProgressEvent) => void): Promise<() => void>;
}

function hasTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

class RealClient implements TimbreClient {
  public invoke<K extends CommandName>(
    cmd: K,
    params: CommandMap[K]["params"],
  ): Promise<CommandMap[K]["result"]> {
    // cast: l'API Tauri attend InvokeArgs (Record) ; nos params typés en sont
    // un sous-ensemble structurel, sérialisés tels quels vers le Rust.
    return tauriInvoke<CommandMap[K]["result"]>(cmd, params as Record<string, unknown> | undefined);
  }

  public async onProgress(cb: (event: ProgressEvent) => void): Promise<() => void> {
    return listen<ProgressEvent>(PROGRESS_EVENT, (event) => cb(event.payload));
  }
}

let client: TimbreClient | null = null;

export function getClient(): TimbreClient {
  if (client) return client;
  if (hasTauriRuntime()) {
    logger.info("runtime Tauri détecté — client réel");
    client = new RealClient();
  } else {
    logger.warn("aucun runtime Tauri — client mock de dev actif");
    client = new MockClient();
  }
  return client;
}

export const isMockMode: boolean = !hasTauriRuntime();
