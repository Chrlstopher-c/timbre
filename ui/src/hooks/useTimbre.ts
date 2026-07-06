// Orchestrateur d'état applicatif : profil courant, devices, profils, AutoEQ.
// Mises à jour optimistes + rollback sur erreur. Logique métier hors composants.
import { useCallback, useEffect, useRef, useState } from "react";
import type {
  AudioDevice,
  AutoEqHeadphone,
  CompressorSettings,
  DaemonStatus,
  EqBand,
  FeatureKey,
  Profile,
} from "../types/contract";
import { usePipeWire } from "./usePipeWire";
import { createDefaultProfile } from "../services/default-profile";
import { logger } from "../lib/logger";

export interface TimbreController {
  ready: boolean;
  status: DaemonStatus;
  devices: AudioDevice[];
  selectedDevice: string;
  profile: Profile;
  profileNames: string[];
  autoeqResults: AutoEqHeadphone[];
  selectDevice: (id: string) => void;
  toggleFeature: (feature: FeatureKey, enabled: boolean) => void;
  setMasterGain: (gain: number) => void;
  commitMasterGain: () => void;
  setPlaybackBands: (bands: EqBand[]) => void;
  commitPlaybackBand: (index: number) => void;
  setMicBands: (bands: EqBand[]) => void;
  commitMicBand: (index: number) => void;
  setCompressor: (settings: CompressorSettings) => void;
  commitCompressor: () => void;
  setNoiseGate: (threshold: number) => void;
  selectHrtfFile: (file: string) => void;
  searchAutoeq: (query: string) => Promise<void>;
  applyAutoeq: (headphone: string) => Promise<void>;
  loadProfile: (name: string) => Promise<void>;
  saveProfile: (name: string) => Promise<void>;
}

const INITIAL_STATUS: DaemonStatus = { connected: false, activeProfile: null, device: null };

export function useTimbre(): TimbreController {
  const api = usePipeWire();
  const [ready, setReady] = useState(false);
  const [status, setStatus] = useState<DaemonStatus>(INITIAL_STATUS);
  const [devices, setDevices] = useState<AudioDevice[]>([]);
  const [selectedDevice, setSelectedDevice] = useState("");
  const [profile, setProfile] = useState<Profile>(() => createDefaultProfile());
  const [profileNames, setProfileNames] = useState<string[]>([]);
  const [autoeqResults, setAutoeqResults] = useState<AutoEqHeadphone[]>([]);

  const profileRef = useRef(profile);
  profileRef.current = profile;

  useEffect(() => {
    void bootstrap(api, {
      setReady,
      setStatus,
      setDevices,
      setSelectedDevice,
      setProfileNames,
      setProfile,
    });
  }, [api]);

  const withRollback = useCallback(
    (next: Profile, call: () => Promise<void>): void => {
      const prev = profileRef.current;
      setProfile(next);
      call().catch((err: unknown) => {
        logger.error("commande échouée — rollback", err);
        setProfile(prev);
      });
    },
    [],
  );

  const toggleFeature = useCallback(
    (feature: FeatureKey, enabled: boolean): void => {
      const next = patchToggles(profileRef.current, feature, enabled);
      withRollback(next, async () => {
        await api.setToggle(feature, enabled);
        // Activer l'EQ : pousser le jeu de bandes courant pour que la chaîne les
        // matérialise (le daemon ne les a pas tant qu'on ne les envoie pas).
        if (enabled && (feature === "eq" || feature === "autoeq")) {
          await api.setEqBands("playback", profileRef.current.playback.eqBands);
        }
      });
    },
    [api, withRollback],
  );

  const setMasterGain = useCallback((gain: number): void => {
    setProfile((prev) => patchPlayback(prev, { masterGain: gain }));
  }, []);

  const commitMasterGain = useCallback((): void => {
    api.setMasterGain(profileRef.current.playback.masterGain).catch((e: unknown) =>
      logger.error("master gain", e),
    );
  }, [api]);

  const setCompressor = useCallback((settings: CompressorSettings): void => {
    setProfile((prev) => patchPlayback(prev, { compressor: settings }));
  }, []);

  const commitCompressor = useCallback((): void => {
    api.setCompressor(profileRef.current.playback.compressor).catch((e: unknown) =>
      logger.error("compresseur", e),
    );
  }, [api]);

  const setNoiseGate = useCallback((threshold: number): void => {
    setProfile((prev) => ({ ...prev, mic: { ...prev.mic, noiseGateThreshold: threshold } }));
  }, []);

  const selectHrtfFile = useCallback(
    (file: string): void => {
      const next = patchPlayback(profileRef.current, { hrtfFile: file });
      withRollback(next, async () => {
        await api.setHrtfFile(file);
        // Si HRTF est déjà actif, le daemon recharge la chaîne avec le nouveau HRIR.
      });
    },
    [api, withRollback],
  );

  const setPlaybackBands = useCallback((bands: EqBand[]): void => {
    setProfile((prev) => patchPlayback(prev, { eqBands: bands }));
  }, []);

  const setMicBands = useCallback((bands: EqBand[]): void => {
    setProfile((prev) => ({ ...prev, mic: { ...prev.mic, eqBands: bands } }));
  }, []);

  // index=-1 = ajout/suppression (topologie changée) -> jeu complet, rebuild.
  // index>=0 = édition d'une bande existante -> control à chaud, sans rebuild
  // (évite de faire disparaître brièvement le sink, ce qui met en pause les
  // lecteurs comme Spotify à chaque glisser de bande).
  const commitPlaybackBand = useCallback(
    (index: number): void => {
      if (index < 0) {
        api
          .setEqBands("playback", profileRef.current.playback.eqBands)
          .catch((e: unknown) => logger.error("eq bands", e));
        return;
      }
      api
        .setEqBand("playback", index, profileRef.current.playback.eqBands[index])
        .catch((e: unknown) => logger.error("eq band", e));
    },
    [api],
  );

  const commitMicBand = useCallback(
    (_index: number): void => {
      api
        .setEqBands("mic", profileRef.current.mic.eqBands)
        .catch((e: unknown) => logger.error("mic bands", e));
    },
    [api],
  );

  const searchAutoeq = useCallback(
    async (query: string): Promise<void> => {
      try {
        setAutoeqResults(await api.searchAutoeq(query));
      } catch (err: unknown) {
        logger.error("recherche AutoEQ", err);
      }
    },
    [api],
  );

  const applyAutoeq = useCallback(
    async (headphone: string): Promise<void> => {
      const hasCustomBands = profileRef.current.playback.eqBands.length > 0;
      if (hasCustomBands && !window.confirm("Remplacer les bandes EQ actuelles par la correction AutoEQ ?")) {
        return;
      }
      try {
        await api.applyAutoeq(headphone);
        setProfile((prev) => ({
          ...prev,
          headphone,
          toggles: { ...prev.toggles, autoeq: true },
        }));
      } catch (err: unknown) {
        logger.error("application AutoEQ", err);
      }
    },
    [api],
  );

  const loadProfile = useCallback(
    async (name: string): Promise<void> => {
      try {
        setProfile(await api.loadProfile(name));
      } catch (err: unknown) {
        logger.error("chargement profil", err);
      }
    },
    [api],
  );

  const saveProfile = useCallback(
    async (name: string): Promise<void> => {
      const toSave: Profile = { ...profileRef.current, name };
      try {
        await api.saveProfile(toSave);
        setProfileNames(await api.listProfiles());
        setProfile(toSave);
      } catch (err: unknown) {
        logger.error("sauvegarde profil", err);
      }
    },
    [api],
  );

  // La sélection route réellement la sortie de Timbre vers ce device (node.name).
  const selectDevice = useCallback(
    (name: string): void => {
      const prev = selectedDevice;
      setSelectedDevice(name);
      api.setDevice(name).catch((err: unknown) => {
        logger.error("sélection device — rollback", err);
        setSelectedDevice(prev);
      });
    },
    [api, selectedDevice],
  );

  return {
    ready,
    status,
    devices,
    selectedDevice,
    profile,
    profileNames,
    autoeqResults,
    selectDevice,
    toggleFeature,
    setMasterGain,
    commitMasterGain,
    setPlaybackBands,
    commitPlaybackBand,
    setMicBands,
    commitMicBand,
    setCompressor,
    commitCompressor,
    setNoiseGate,
    selectHrtfFile,
    searchAutoeq,
    applyAutoeq,
    loadProfile,
    saveProfile,
  };
}

interface BootstrapSetters {
  setReady: (v: boolean) => void;
  setStatus: (v: DaemonStatus) => void;
  setDevices: (v: AudioDevice[]) => void;
  setSelectedDevice: (v: string) => void;
  setProfileNames: (v: string[]) => void;
  setProfile: (v: Profile) => void;
}

async function bootstrap(
  api: ReturnType<typeof usePipeWire>,
  set: BootstrapSetters,
): Promise<void> {
  try {
    await api.connect();
    // Le daemon est la source de vérité : on adopte son profil plutôt que d'inventer
    // des bandes EQ par défaut côté UI (évite toute désync chaîne/affichage).
    const [status, profile, devices, names] = await Promise.all([
      api.status(),
      api.getProfile(),
      api.listDevices(),
      api.listProfiles(),
    ]);
    set.setStatus(status);
    set.setProfile(profile);
    set.setDevices(devices);
    set.setProfileNames(names);
    const def = devices.find((d) => d.isDefault) ?? devices[0];
    if (def) set.setSelectedDevice(def.name);
  } catch (err: unknown) {
    logger.error("bootstrap daemon", err);
  } finally {
    set.setReady(true);
  }
}

function patchToggles(profile: Profile, feature: FeatureKey, enabled: boolean): Profile {
  return { ...profile, toggles: { ...profile.toggles, [feature]: enabled } };
}

function patchPlayback(profile: Profile, patch: Partial<Profile["playback"]>): Profile {
  return { ...profile, playback: { ...profile.playback, ...patch } };
}
