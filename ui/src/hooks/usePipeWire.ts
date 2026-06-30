// Wrappers typés des commands Tauri du CONTRACT. Aucun état ici : appels purs.
import { useMemo } from "react";
import type {
  AudioDevice,
  AutoEqHeadphone,
  CompressorSettings,
  DaemonStatus,
  EqBand,
  EqTarget,
  FeatureKey,
  Profile,
} from "../types/contract";
import { getClient } from "../services/tauri-client";

export interface PipeWireApi {
  connect: () => Promise<{ connected: boolean }>;
  status: () => Promise<DaemonStatus>;
  getProfile: () => Promise<Profile>;
  listDevices: () => Promise<AudioDevice[]>;
  setDevice: (name: string | null) => Promise<void>;
  setToggle: (feature: FeatureKey, enabled: boolean) => Promise<void>;
  setMasterGain: (gain: number) => Promise<void>;
  setEqBand: (target: EqTarget, index: number, band: EqBand) => Promise<void>;
  setEqBands: (target: EqTarget, bands: EqBand[]) => Promise<void>;
  setCompressor: (settings: CompressorSettings) => Promise<void>;
  setHrtfFile: (file: string | null) => Promise<void>;
  searchAutoeq: (query: string) => Promise<AutoEqHeadphone[]>;
  applyAutoeq: (headphone: string) => Promise<void>;
  listProfiles: () => Promise<string[]>;
  loadProfile: (name: string) => Promise<Profile>;
  saveProfile: (profile: Profile) => Promise<void>;
}

export function usePipeWire(): PipeWireApi {
  return useMemo<PipeWireApi>(() => {
    const client = getClient();
    return {
      connect: () => client.invoke("daemon_connect", undefined),
      status: () => client.invoke("daemon_status", undefined),
      getProfile: () => client.invoke("get_profile", undefined),
      listDevices: () => client.invoke("list_devices", undefined),
      setDevice: (name) => client.invoke("set_device", { name }),
      setToggle: (feature, enabled) => client.invoke("set_toggle", { feature, enabled }),
      setMasterGain: (gain) => client.invoke("set_master_gain", { gain }),
      setEqBand: (target, index, band) => client.invoke("set_eq_band", { target, index, band }),
      setEqBands: (target, bands) => client.invoke("set_eq_bands", { target, bands }),
      setCompressor: (settings) => client.invoke("set_compressor", { settings }),
      setHrtfFile: (file) => client.invoke("set_hrtf_file", { file }),
      searchAutoeq: (query) => client.invoke("search_autoeq", { query }),
      applyAutoeq: (headphone) => client.invoke("apply_autoeq", { headphone }),
      listProfiles: () => client.invoke("list_profiles", undefined),
      loadProfile: (name) => client.invoke("load_profile", { name }),
      saveProfile: (profile) => client.invoke("save_profile", { profile }),
    };
  }, []);
}
