//! État applicatif et logique de bypass par feature.
//!
//! `state` est pur : il calcule *quoi* appliquer (rebuild de la chaîne, mise à
//! jour de control ports, volume). Le daemon exécute l'I/O PipeWire.

use crate::dsp::{self, BuildOptions, MicOptions, SINK_NODE_NAME};
use crate::profile::default_profile;
use crate::types::{CompressorSettings, EqBand, FeatureKey, Profile};

/// Cible d'une bande EQ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EqTarget {
    Playback,
    Mic,
}

/// Mise à jour d'un control port à chaud.
#[derive(Debug, Clone, PartialEq)]
pub struct ControlUpdate {
    pub node: String,
    pub port: String,
    pub value: f64,
}

/// Action à exécuter par le daemon suite à une mutation d'état.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Régénérer et recharger toute la chaîne playback.
    Rebuild,
    /// Régénérer et recharger la chaîne micro (source virtuelle).
    RebuildMic,
    /// Mettre à jour des control ports sans recharger le graphe.
    Controls(Vec<ControlUpdate>),
    /// Régler le volume du sink (gain linéaire).
    Volume(f64),
}

/// État courant : profil actif + device sélectionné.
#[derive(Debug, Clone)]
pub struct AppState {
    pub profile: Profile,
    pub device: Option<String>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            profile: default_profile("Default"),
            device: None,
        }
    }
}

impl AppState {
    /// Vrai si la feature est activée dans les toggles courants.
    fn on(&self, feature: FeatureKey) -> bool {
        self.profile.toggles.get(&feature).copied().unwrap_or(false)
    }

    /// Options de build playback dérivées du profil et des toggles.
    pub fn build_options(&self) -> BuildOptions {
        // Le toggle est la seule source de vérité d'activation. HRTF requiert en
        // plus un fichier HRIR (sinon rien à convoler).
        let eq_active = self.on(FeatureKey::Eq) || self.on(FeatureKey::Autoeq);
        let pb = &self.profile.playback;
        BuildOptions {
            eq_bands: if eq_active {
                pb.eq_bands.clone()
            } else {
                Vec::new()
            },
            hrtf_file: self.on(FeatureKey::Hrtf).then(|| pb.hrtf_file.clone()).flatten(),
            compressor: self
                .on(FeatureKey::Compressor)
                .then(|| pb.compressor.clone()),
            limiter: self.on(FeatureKey::Limiter),
            output_target: self.device.clone(),
            lv2: Default::default(),
        }
    }

    /// Options de build micro dérivées du profil et des toggles.
    pub fn mic_options(&self) -> MicOptions {
        let mic = &self.profile.mic;
        MicOptions {
            eq_bands: mic.eq_bands.clone(),
            rnnoise: self.on(FeatureKey::MicRnnoise),
            noise_gate_threshold: self
                .on(FeatureKey::MicNoiseGate)
                .then_some(mic.noise_gate_threshold),
            lv2: Default::default(),
        }
    }

    /// Active/désactive une feature. Une feature micro rebuild la source micro,
    /// une feature playback rebuild la chaîne de sortie.
    pub fn set_toggle(&mut self, feature: FeatureKey, enabled: bool) -> Action {
        self.profile.toggles.insert(feature, enabled);
        if is_mic_feature(feature) {
            Action::RebuildMic
        } else {
            Action::Rebuild
        }
    }

    /// Choisit le device matériel de sortie (`node.name`) : rebuild pour relier
    /// la sortie traitée à ce device. `None` rétablit le suivi du sink par défaut.
    pub fn set_device(&mut self, name: Option<String>) -> Action {
        self.device = name;
        Action::Rebuild
    }

    /// Règle le master gain (dB) : appliqué via volume du sink.
    pub fn set_master_gain(&mut self, gain_db: f64) -> Action {
        self.profile.playback.master_gain = gain_db;
        Action::Volume(db_to_linear(gain_db))
    }

    /// Remplace l'ensemble des bandes EQ d'une cible et rebuild. Source de vérité
    /// unique : évite toute désync UI/daemon (l'UI envoie le jeu complet).
    pub fn set_eq_bands(&mut self, target: EqTarget, bands: Vec<EqBand>) -> Action {
        match target {
            EqTarget::Playback => {
                self.profile.playback.eq_bands = bands;
                Action::Rebuild
            }
            EqTarget::Mic => {
                self.profile.mic.eq_bands = bands;
                Action::RebuildMic
            }
        }
    }

    /// Met à jour une bande EQ. Playback non-HRTF, node existant → control ports à
    /// chaud ; sinon rebuild (topologie, nouveau node, ou chaîne micro distincte).
    pub fn set_eq_band(&mut self, target: EqTarget, index: usize, band: EqBand) -> Action {
        let bands = match target {
            EqTarget::Playback => &mut self.profile.playback.eq_bands,
            EqTarget::Mic => &mut self.profile.mic.eq_bands,
        };
        if index < bands.len() {
            bands[index] = band.clone();
        } else {
            bands.push(band.clone());
        }
        match target {
            EqTarget::Playback if self.profile.playback.hrtf_file.is_none() => {
                Action::Controls(eq_controls(index, &band))
            }
            EqTarget::Playback => Action::Rebuild,
            EqTarget::Mic => Action::RebuildMic,
        }
    }

    /// Met à jour les réglages du compresseur : rebuild.
    pub fn set_compressor(&mut self, settings: CompressorSettings) -> Action {
        self.profile.playback.compressor = settings;
        Action::Rebuild
    }

    /// Définit le fichier HRIR `.wav` de spatialisation (`None` = aucun) : rebuild.
    pub fn set_hrtf_file(&mut self, file: Option<String>) -> Action {
        self.profile.playback.hrtf_file = file;
        Action::Rebuild
    }

    /// Remplace le profil actif (load_profile) : rebuild complet.
    pub fn set_profile(&mut self, profile: Profile) -> Action {
        self.profile = profile;
        Action::Rebuild
    }
}

/// Vrai si la feature appartient à la chaîne micro (source virtuelle).
fn is_mic_feature(feature: FeatureKey) -> bool {
    matches!(feature, FeatureKey::MicRnnoise | FeatureKey::MicNoiseGate)
}

/// Control ports d'une bande EQ playback (Freq/Q/Gain) pour un index donné.
fn eq_controls(index: usize, band: &EqBand) -> Vec<ControlUpdate> {
    let node = dsp::eq_band_node(index);
    [("Freq", band.freq), ("Q", band.q), ("Gain", band.gain)]
        .into_iter()
        .map(|(port, value)| ControlUpdate {
            node: node.clone(),
            port: port.into(),
            value,
        })
        .collect()
}

/// Volume linéaire pour le sink (utilisé aussi par le daemon directement).
pub fn sink_node() -> &'static str {
    SINK_NODE_NAME
}

/// Conversion dB → gain linéaire.
pub fn db_to_linear(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::BandType;

    #[test]
    fn toggle_off_drops_eq_bands() {
        let mut s = AppState::default();
        s.profile.playback.eq_bands.push(EqBand {
            freq: 100.0,
            gain: 2.0,
            q: 1.0,
            band_type: BandType::Peak,
        });
        s.set_toggle(FeatureKey::Eq, false);
        s.set_toggle(FeatureKey::Autoeq, false);
        assert!(s.build_options().eq_bands.is_empty());
    }

    #[test]
    fn mic_toggle_rebuilds_mic_chain() {
        let mut s = AppState::default();
        assert_eq!(s.set_toggle(FeatureKey::MicRnnoise, true), Action::RebuildMic);
        assert_eq!(s.set_toggle(FeatureKey::Compressor, true), Action::Rebuild);
        assert_eq!(
            s.set_eq_bands(EqTarget::Mic, Vec::new()),
            Action::RebuildMic
        );
    }

    #[test]
    fn mic_options_gated_by_toggles() {
        let mut s = AppState::default();
        assert!(!s.mic_options().rnnoise);
        s.set_toggle(FeatureKey::MicRnnoise, true);
        s.set_toggle(FeatureKey::MicNoiseGate, true);
        let opts = s.mic_options();
        assert!(opts.rnnoise);
        assert!(opts.noise_gate_threshold.is_some());
    }

    #[test]
    fn eq_band_hot_update_on_playback() {
        let mut s = AppState::default();
        let band = EqBand {
            freq: 1000.0,
            gain: -3.0,
            q: 1.4,
            band_type: BandType::Peak,
        };
        let action = s.set_eq_band(EqTarget::Playback, 0, band);
        match action {
            Action::Controls(c) => assert_eq!(c.len(), 3),
            other => panic!("attendu Controls, eu {other:?}"),
        }
    }

    #[test]
    fn master_gain_returns_linear() {
        let mut s = AppState::default();
        assert_eq!(s.set_master_gain(0.0), Action::Volume(1.0));
    }
}
