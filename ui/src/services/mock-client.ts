// Mock de dev : simule le daemon (commands + ProgressEvent factices) pour que
// `bun run dev` rende l'UI complète SANS runtime Tauri. Activé hors Tauri en DEV.
import type {
  AudioDevice,
  AutoEqHeadphone,
  CommandMap,
  CommandName,
  DaemonStatus,
  Profile,
  ProgressEvent,
} from "../types/contract";
import { logger } from "../lib/logger";
import { createDefaultProfile, defaultPlaybackBands } from "./default-profile";

type ProgressListener = (event: ProgressEvent) => void;

const MOCK_DEVICES: AudioDevice[] = [
  { id: "alsa_out.pci-0000_00_1f.3", name: "built-in", description: "Sortie analogique intégrée", isDefault: true },
  { id: "bluez_output.dt770", name: "dt770", description: "beyerdynamic DT 770 PRO (BT)", isDefault: false },
  { id: "alsa_out.usb-focusrite", name: "scarlett", description: "Focusrite Scarlett 2i2", isDefault: false },
];

const MOCK_CATALOG: AutoEqHeadphone[] = [
  { name: "Sennheiser HD 600", source: "oratory1990", path: "results/oratory1990/hd600.txt" },
  { name: "beyerdynamic DT 770 PRO", source: "oratory1990", path: "results/oratory1990/dt770.txt" },
  { name: "Sony WH-1000XM4", source: "crinacle", path: "results/crinacle/xm4.txt" },
  { name: "AKG K712 PRO", source: "oratory1990", path: "results/oratory1990/k712.txt" },
  { name: "HIFIMAN Sundara", source: "crinacle", path: "results/crinacle/sundara.txt" },
];

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export class MockClient {
  private profile: Profile = createDefaultProfile();
  private device: string | null = "built-in";
  private readonly profiles = new Map<string, Profile>([["Default", createDefaultProfile()]]);
  private readonly listeners = new Set<ProgressListener>();

  public onProgress(cb: ProgressListener): Promise<() => void> {
    this.listeners.add(cb);
    return Promise.resolve(() => this.listeners.delete(cb));
  }

  private push(event: ProgressEvent): void {
    for (const cb of this.listeners) cb(event);
  }

  private async runProgress(op: string, steps: string[], spanMs: number): Promise<void> {
    this.push({ type: "started", op });
    const slice = spanMs / steps.length;
    for (let i = 0; i < steps.length; i += 1) {
      await delay(slice);
      const percent = Math.round(((i + 1) / steps.length) * 100);
      this.push({ type: "step", op, step: steps[i], percent });
    }
    this.push({ type: "done", op });
  }

  public async invoke<K extends CommandName>(
    cmd: K,
    params: CommandMap[K]["params"],
  ): Promise<CommandMap[K]["result"]> {
    logger.debug(`mock invoke ${cmd}`, params);
    const handler = this.dispatch(cmd, params);
    // cast: dispatch retourne Promise<unknown> (union de retours) ; chaque branche
    // produit exactement CommandMap[K]["result"] pour son cmd, garanti par le switch.
    return handler as Promise<CommandMap[K]["result"]>;
  }

  // Routage par command. CommandMap est discriminé par la string `cmd` au runtime ;
  // TS ne peut pas restreindre l'union params depuis K générique dans un switch,
  // d'où les casts de params ci-dessous — sûrs car la clé fixe la forme attendue.
  private dispatch<K extends CommandName>(cmd: K, params: CommandMap[K]["params"]): Promise<unknown> {
    switch (cmd) {
      case "daemon_connect":
        return Promise.resolve({ connected: true });
      case "daemon_status":
        return Promise.resolve(this.status());
      case "get_profile":
        return Promise.resolve(this.profile);
      case "list_devices":
        return Promise.resolve(MOCK_DEVICES);
      case "list_profiles":
        return Promise.resolve([...this.profiles.keys()]);
      case "search_autoeq":
        return Promise.resolve(this.searchCatalog((params as { query: string }).query));
      case "load_profile":
        return this.loadProfile((params as { name: string }).name);
      case "apply_autoeq":
        return this.applyAutoeq((params as { headphone: string }).headphone);
      default:
        return this.mutate(cmd, params);
    }
  }

  private status(): DaemonStatus {
    return { connected: true, activeProfile: this.profile.name, device: this.device };
  }

  private searchCatalog(query: string): AutoEqHeadphone[] {
    const q = query.trim().toLowerCase();
    if (!q) return MOCK_CATALOG;
    return MOCK_CATALOG.filter((h) => h.name.toLowerCase().includes(q));
  }

  // Commands sans retour métier : mutation locale, progress optionnel.
  // Mêmes casts de params que dispatch (clé `cmd` ⇒ forme garantie par CommandMap).
  private mutate<K extends CommandName>(cmd: K, params: CommandMap[K]["params"]): Promise<void> {
    if (cmd === "set_toggle") {
      const p = params as { feature: keyof Profile["toggles"]; enabled: boolean };
      this.profile.toggles[p.feature] = p.enabled;
      void this.runProgress(p.feature, ["préparation", "câblage du graphe", "activation"], 700);
    } else if (cmd === "set_device") {
      this.device = (params as { name: string | null }).name;
    } else if (cmd === "set_eq_bands") {
      const p = params as { target: "playback" | "mic"; bands: Profile["playback"]["eqBands"] };
      if (p.target === "mic") this.profile.mic.eqBands = p.bands;
      else this.profile.playback.eqBands = p.bands;
    } else if (cmd === "set_master_gain") {
      this.profile.playback.masterGain = (params as { gain: number }).gain;
    } else if (cmd === "set_compressor") {
      this.profile.playback.compressor = (params as { settings: Profile["playback"]["compressor"] }).settings;
    } else if (cmd === "save_profile") {
      const p = (params as { profile: Profile }).profile;
      this.profiles.set(p.name, p);
      this.profile = p;
    }
    return Promise.resolve();
  }

  private async loadProfile(name: string): Promise<Profile> {
    await this.runProgress("load_profile", ["lecture", "reconstruction chaîne", "application"], 900);
    const found = this.profiles.get(name) ?? createDefaultProfile(name);
    this.profile = found;
    return found;
  }

  private async applyAutoeq(headphone: string): Promise<void> {
    await this.runProgress(
      "apply_autoeq",
      ["téléchargement courbe", "parsing AutoEQ", "génération biquads", "application filter-chain"],
      1500,
    );
    this.profile.headphone = headphone;
    this.profile.playback.eqBands = defaultPlaybackBands();
    this.profile.toggles.autoeq = true;
  }
}
