import { useTimbre } from "./hooks/useTimbre";
import { useProgress } from "./hooks/useProgress";
import { isMockMode } from "./services/tauri-client";
import { Panel } from "./components/ui/Panel";
import { Switch } from "./components/ui/Switch";
import { StatusDot } from "./components/ui/StatusDot";
import { EQGraph } from "./components/EQGraph";
import { AutoEqPanel } from "./components/AutoEqPanel";
import { CompressorPanel } from "./components/CompressorPanel";
import { MasterGain } from "./components/MasterGain";
import { HRTFPanel } from "./components/HRTFPanel";
import { DeviceSelector } from "./components/DeviceSelector";
import { ProfileSelector } from "./components/ProfileSelector";
import { MicPanel } from "./components/MicPanel";

function Header({ connected, deviceCount }: { connected: boolean; deviceCount: number }): JSX.Element {
  return (
    <header className="mb-6 flex items-center justify-between">
      <div className="flex items-baseline gap-3">
        <h1 className="text-xl font-semibold tracking-tight text-txt">Timbre</h1>
        <span className="text-xs text-txt-mute">enhancer audio PipeWire</span>
      </div>
      <div className="flex items-center gap-4">
        {isMockMode && (
          <span className="rounded-full border border-warning/40 bg-warning/10 px-2.5 py-1 text-[11px] text-warning">
            mode démo
          </span>
        )}
        <StatusDot active={connected} label={connected ? "daemon connecté" : "hors ligne"} />
        <span className="text-xs text-txt-mute">{deviceCount} devices</span>
      </div>
    </header>
  );
}

export default function App(): JSX.Element {
  const t = useTimbre();
  const { getProgress } = useProgress();
  const { profile } = t;

  return (
    <div className="min-h-full bg-base">
      <div className="mx-auto max-w-[1440px] px-6 py-6">
        <Header connected={t.status.connected} deviceCount={t.devices.length} />

        <div className="grid grid-cols-1 gap-5 xl:grid-cols-12">
          <main className="flex flex-col gap-5 xl:col-span-8">
            <Panel
              label="Playback"
              title="Égaliseur"
              accent="playback"
              actions={
                <Switch
                  checked={profile.toggles.eq}
                  label="Activer l'EQ"
                  onChange={(v) => t.toggleFeature("eq", v)}
                />
              }
            >
              <EQGraph
                bands={profile.playback.eqBands}
                onChange={t.setPlaybackBands}
                onCommit={t.commitPlaybackBand}
              />
              <p className="mt-3 text-[11px] text-txt-mute">
                Double-clic pour ajouter/supprimer une bande · glisse (x = fréquence, y = gain) · molette = facteur Q.
              </p>
            </Panel>

            <Panel label="Playback" title="Correction AutoEQ" accent="playback">
              <AutoEqPanel
                results={t.autoeqResults}
                activeHeadphone={profile.headphone}
                progress={getProgress("apply_autoeq")}
                onSearch={t.searchAutoeq}
                onApply={t.applyAutoeq}
              />
            </Panel>

            <Panel label="Playback" title="Dynamique" accent="playback">
              <CompressorPanel
                settings={profile.playback.compressor}
                compressorEnabled={profile.toggles.compressor}
                limiterEnabled={profile.toggles.limiter}
                compressorProgress={getProgress("compressor")}
                limiterProgress={getProgress("limiter")}
                onChange={t.setCompressor}
                onCommit={t.commitCompressor}
                onToggle={t.toggleFeature}
              />
            </Panel>
          </main>

          <aside className="flex flex-col gap-5 xl:col-span-4">
            <Panel label="Playback" title="Sortie" accent="playback">
              <MasterGain
                gain={profile.playback.masterGain}
                active={profile.toggles.eq || profile.toggles.compressor}
                onChange={t.setMasterGain}
                onCommit={t.commitMasterGain}
              />
            </Panel>

            <Panel label="Playback" title="Spatialisation" accent="playback">
              <HRTFPanel
                enabled={profile.toggles.hrtf}
                progress={getProgress("hrtf")}
                selectedFile={profile.playback.hrtfFile}
                onToggle={t.toggleFeature}
                onSelectFile={t.selectHrtfFile}
              />
            </Panel>

            <Panel label="Système" title="Device de sortie" accent="neutral">
              <DeviceSelector devices={t.devices} selected={t.selectedDevice} onSelect={t.selectDevice} />
            </Panel>

            <Panel label="Système" title="Profils" accent="neutral">
              <ProfileSelector
                profileNames={t.profileNames}
                activeName={profile.name}
                onLoad={t.loadProfile}
                onSave={t.saveProfile}
              />
            </Panel>
          </aside>

          <section className="xl:col-span-12">
            <Panel label="Capture" title="Micro" accent="mic">
              <MicPanel
                rnnoiseEnabled={profile.toggles.micRnnoise}
                noiseGateEnabled={profile.toggles.micNoiseGate}
                noiseGateThreshold={profile.mic.noiseGateThreshold}
                eqBands={profile.mic.eqBands}
                rnnoiseProgress={getProgress("micRnnoise")}
                gateProgress={getProgress("micNoiseGate")}
                onToggle={t.toggleFeature}
                onSetBands={t.setMicBands}
                onCommitBand={t.commitMicBand}
                onSetNoiseGate={t.setNoiseGate}
              />
            </Panel>
          </section>
        </div>
      </div>
    </div>
  );
}
